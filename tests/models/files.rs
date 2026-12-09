use std::path::Path;

use bytes::Bytes;
use loco_rs::prelude::*;
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::models::files::{self, FileUpload};

use crate::factories::prelude::*;

const SAMPLE_PNG: &[u8] = include_bytes!("../../sample/image/sample.png");

#[tokio::test]
#[serial]
async fn upload_records_metadata_and_stores_the_blob() {
    let boot = boot_test::<App>().await.expect("test app");
    let ctx = &boot.app_context;
    let project = project().create(&ctx.db).await.expect("project");
    let folder = project
        .folder(&ctx.db)
        .await
        .expect("folder query")
        .expect("project folder");

    let file = files::Model::create_from_upload(
        &ctx.db,
        &ctx.storage,
        &project,
        &folder,
        FileUpload {
            original_name: "sample.png".to_string(),
            content_type: Some("image/png".to_string()),
            bytes: Bytes::from_static(SAMPLE_PNG),
        },
    )
    .await
    .expect("upload should be recorded");

    assert_eq!(file.folder_id, folder.id);
    assert_eq!(file.original_name, "sample.png");
    assert_eq!(file.content_type, "image/png");
    assert_eq!(file.kind, "image");
    assert_eq!(file.byte_size, i64::try_from(SAMPLE_PNG.len()).unwrap());
    assert_eq!(file.checksum.len(), 64);
    assert_eq!(file.width, Some(380));
    assert_eq!(file.height, Some(320));
    assert!(file
        .storage_key
        .starts_with(&format!("projects/{}/", project.uid)));
    assert!(
        ctx.storage
            .exists(Path::new(&file.storage_key))
            .await
            .expect("storage lookup"),
        "the upload should exist in storage"
    );

    let listed = files::Model::list_for_folder(
        &ctx.db,
        folder.id,
        None,
        &query::PaginationQuery {
            page: 1,
            page_size: 20,
        },
    )
    .await
    .expect("folder files");
    assert_eq!(listed.page.len(), 1);

    let (found, bytes) = files::Model::content(&ctx.db, &ctx.storage, file.uid)
        .await
        .expect("content should load");
    assert_eq!(found.id, file.id);
    assert_eq!(bytes, SAMPLE_PNG);

    files::Model::delete(&ctx.db, &ctx.storage, file.uid)
        .await
        .expect("file should delete");
    assert!(
        !ctx.storage
            .exists(Path::new(&file.storage_key))
            .await
            .expect("storage lookup"),
        "deleting a file should remove its blob"
    );
}

#[tokio::test]
#[serial]
async fn folder_listing_filters_by_media_kind() {
    let boot = boot_test::<App>().await.expect("test app");
    let ctx = &boot.app_context;
    let project = project().create(&ctx.db).await.expect("project");
    let folder = project
        .folder(&ctx.db)
        .await
        .expect("folder query")
        .expect("project folder");

    for kind in ["image", "audio", "video"] {
        file()
            .for_folder(&folder)
            .kind(kind)
            .create(&ctx.db)
            .await
            .expect("file metadata");
    }

    let pagination = query::PaginationQuery {
        page: 1,
        page_size: 20,
    };
    let all = files::Model::list_for_folder(&ctx.db, folder.id, None, &pagination)
        .await
        .expect("all files");
    assert_eq!(all.page.len(), 3);

    let audio = files::Model::list_for_folder(&ctx.db, folder.id, Some("audio"), &pagination)
        .await
        .expect("audio files");
    assert_eq!(audio.page.len(), 1);
    assert_eq!(audio.page[0].kind, "audio");

    let invalid =
        files::Model::list_for_folder(&ctx.db, folder.id, Some("text"), &pagination).await;
    assert!(invalid.is_err(), "unknown media kinds are rejected");
}

#[tokio::test]
#[serial]
async fn deleting_a_project_removes_folder_files_and_blobs() {
    let boot = boot_test::<App>().await.expect("test app");
    let ctx = &boot.app_context;
    let project = project().create(&ctx.db).await.expect("project");
    let folder = project
        .folder(&ctx.db)
        .await
        .expect("folder query")
        .expect("project folder");
    let file = files::Model::create_from_upload(
        &ctx.db,
        &ctx.storage,
        &project,
        &folder,
        FileUpload {
            original_name: "sample.png".to_string(),
            content_type: Some("image/png".to_string()),
            bytes: Bytes::from_static(SAMPLE_PNG),
        },
    )
    .await
    .expect("upload should be recorded");

    skyfilm::models::projects::Model::delete(&ctx.db, &ctx.storage, project.uid)
        .await
        .expect("project should delete");

    assert!(
        !ctx.storage
            .exists(Path::new(&file.storage_key))
            .await
            .expect("storage lookup"),
        "deleting a project should remove its blobs"
    );
    assert!(
        skyfilm::models::folders::Model::find_for_project(&ctx.db, folder.project_id)
            .await
            .is_err(),
        "deleting a project should remove its folder row"
    );
    assert!(
        files::Model::find_by_uid(&ctx.db, file.uid).await.is_err(),
        "deleting a project should remove its file rows"
    );
}
