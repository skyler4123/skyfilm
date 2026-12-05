use std::path::Path;

use loco_rs::model::ModelError;
use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::models::{files, shot_versions};
use skyfilm::render;

use crate::factories::prelude::*;

#[tokio::test]
#[serial]
async fn mock_render_stores_files_in_the_version_folder_and_links_outputs() {
    let boot = boot_test::<App>().await.expect("test app");
    let ctx = &boot.app_context;
    let organization = skyfilm::models::organizations::Model::find_by_slug(
        &ctx.db,
        skyfilm::models::organizations::DEFAULT_SLUG,
    )
    .await
    .expect("default organization");

    let project = project()
        .for_organization(&organization)
        .name("Render Apollo")
        .create(&ctx.db)
        .await
        .expect("project");
    let shot = shot()
        .for_project(&project)
        .code("SH-001")
        .title("Hero enters the capsule")
        .create(&ctx.db)
        .await
        .expect("shot");
    let version = shot_version()
        .for_shot(&shot)
        .version_number(1)
        .adapter_key("mock")
        .create(&ctx.db)
        .await
        .expect("shot version");

    let version = render::enqueue(ctx, version)
        .await
        .expect("render should complete in foreground mode");

    assert_eq!(version.status, shot_versions::STATUS_COMPLETED);
    assert_eq!(version.progress, 100);
    assert!(version.error_message.is_none());
    assert!(version.started_at.is_some());
    assert!(version.completed_at.is_some());
    assert!(version
        .external_job_id
        .as_deref()
        .is_some_and(|id| id.starts_with("mock-")));

    let folder = version.folder(&ctx.db).await.expect("version folder");
    assert_eq!(folder.name, "v1");
    assert_eq!(folder.shot_version_id, Some(version.id));
    let shot_folder = folder
        .parent(&ctx.db)
        .await
        .expect("parent query")
        .expect("shot folder");
    assert_eq!(shot_folder.name, "SH-001");
    assert_eq!(shot_folder.shot_id, Some(shot.id));
    let shots_folder = shot_folder
        .parent(&ctx.db)
        .await
        .expect("parent query")
        .expect("Shots folder");
    assert_eq!(shots_folder.name, "Shots");

    let stored = folder.files(&ctx.db).await.expect("folder files");
    assert_eq!(stored.len(), 3);
    for kind in ["image", "audio", "video"] {
        assert!(
            stored.iter().any(|file| file.kind == kind),
            "mock should return a {kind} asset"
        );
    }
    for file in &stored {
        assert!(
            ctx.storage
                .exists(Path::new(&file.storage_key))
                .await
                .expect("storage lookup"),
            "rendered blob should be stored"
        );
    }

    let outputs = version.outputs(&ctx.db).await.expect("outputs");
    assert_eq!(outputs.len(), 3);
    for output in &outputs {
        assert!(output.file_id.is_some(), "outputs link to a stored file");
        let file = output
            .file(&ctx.db)
            .await
            .expect("output file")
            .expect("file");
        assert_eq!(file.folder_id, folder.id);
        assert_eq!(output.byte_size, Some(file.byte_size));
        assert_eq!(
            output.mime_type.as_deref(),
            Some(file.content_type.as_str())
        );
    }

    // A duplicate run must not append more files or outputs.
    render::process(ctx, version.id)
        .await
        .expect("idempotent rerun");
    assert_eq!(folder.files(&ctx.db).await.expect("files").len(), 3);
    assert_eq!(version.outputs(&ctx.db).await.expect("outputs").len(), 3);

    let user = skyfilm::models::users::Model::find_by_email(
        &ctx.db,
        skyfilm::models::users::DEFAULT_EMAIL,
    )
    .await
    .expect("default user");
    skyfilm::models::projects::Model::delete_for_user(&ctx.db, &ctx.storage, project.uid, &user)
        .await
        .expect("project delete");

    for file in &stored {
        assert!(
            !ctx.storage
                .exists(Path::new(&file.storage_key))
                .await
                .expect("storage lookup"),
            "deleting the project removes rendered blobs"
        );
    }
    assert!(files::Model::find_by_uid(&ctx.db, stored[0].uid)
        .await
        .is_err());
}

#[tokio::test]
#[serial]
async fn failed_mock_render_is_recorded_on_the_version() {
    let boot = boot_test::<App>().await.expect("test app");
    let ctx = &boot.app_context;

    let project = project().create(&ctx.db).await.expect("project");
    render_adapter_config()
        .for_project(&project)
        .adapter_key("mock")
        .config_json(serde_json::json!({ "fail": true }))
        .create(&ctx.db)
        .await
        .expect("mock adapter config");
    let shot = shot()
        .for_project(&project)
        .create(&ctx.db)
        .await
        .expect("shot");
    let version = shot_version()
        .for_shot(&shot)
        .adapter_key("mock")
        .create(&ctx.db)
        .await
        .expect("shot version");

    let version = render::enqueue(ctx, version)
        .await
        .expect("failed render is recorded, not raised");

    assert_eq!(version.status, shot_versions::STATUS_FAILED);
    assert_eq!(version.progress, 0);
    assert_eq!(version.error_message.as_deref(), Some("mock render failed"));
    assert!(version.completed_at.is_some());

    let folder = version.folder(&ctx.db).await.expect("version folder");
    assert!(folder.files(&ctx.db).await.expect("files").is_empty());
    assert!(version.outputs(&ctx.db).await.expect("outputs").is_empty());
}

#[tokio::test]
#[serial]
async fn completed_versions_are_final() {
    let boot = boot_test::<App>().await.expect("test app");
    let ctx = &boot.app_context;

    let project = project().create(&ctx.db).await.expect("project");
    let shot = shot()
        .for_project(&project)
        .create(&ctx.db)
        .await
        .expect("shot");
    let version = shot_version()
        .for_shot(&shot)
        .adapter_key("mock")
        .create(&ctx.db)
        .await
        .expect("shot version");

    let version = render::enqueue(ctx, version).await.expect("first render");
    let error = render::enqueue(ctx, version)
        .await
        .expect_err("completed versions cannot render again");

    match error {
        ModelError::Validation(errors) => assert!(errors.errors.iter().any(|(field, values)| {
            field == "render" && values.iter().any(|error| error.code == "completed")
        })),
        other => panic!("expected a validation error, got {other:?}"),
    }
}
