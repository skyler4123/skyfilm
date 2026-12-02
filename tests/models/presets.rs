use loco_rs::testing::prelude::*;
use sea_orm::IntoActiveModel;
use serial_test::serial;
use skyfilm::app::App;

use crate::factories::prelude::*;

#[tokio::test]
#[serial]
async fn presets_can_activate_versions() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let project = project().create(db).await.expect("project");

    let camera = camera_preset()
        .for_project(&project)
        .name("Apollo coverage")
        .create(db)
        .await
        .expect("camera preset should be created");
    assert_eq!(camera.project_id, Some(project.id));
    assert!(camera.active_version_id.is_none());

    let camera_v1 = camera_preset_version()
        .for_camera_preset(&camera)
        .version_number(1)
        .framing("wide")
        .create(db)
        .await
        .expect("camera version 1");
    let camera_v2 = camera_preset_version()
        .for_camera_preset(&camera)
        .version_number(2)
        .framing("close-up")
        .create(db)
        .await
        .expect("camera version 2");

    assert_eq!(
        skyfilm::models::camera_preset_versions::Model::find_by_number(db, camera.id, 2)
            .await
            .expect("camera version should be found")
            .id,
        camera_v2.id
    );

    let camera = camera
        .into_active_model()
        .activate_version(db, &camera_v2)
        .await
        .expect("camera preset should activate version 2");
    assert_eq!(camera.active_version_id, Some(camera_v2.id));
    assert_eq!(
        camera
            .active_version(db)
            .await
            .expect("active camera version should load")
            .expect("camera preset has an active version")
            .id,
        camera_v2.id
    );
    assert_eq!(camera.versions(db).await.expect("camera versions").len(), 2);

    assert_eq!(
        camera
            .project(db)
            .await
            .expect("camera project should load")
            .expect("camera preset is project scoped")
            .id,
        project.id
    );
    assert_eq!(
        camera_v2
            .camera_preset(db)
            .await
            .expect("camera version preset should load")
            .id,
        camera.id
    );
    assert_eq!(camera_v1.camera_preset_id, camera.id);

    let prompt = prompt_preset()
        .name("Cinematic style")
        .category("style")
        .create(db)
        .await
        .expect("prompt preset should be created");
    assert!(prompt.project_id.is_none(), "prompt preset is global");

    let prompt_v1 = prompt_preset_version()
        .for_prompt_preset(&prompt)
        .positive_fragment("volumetric light, 35mm film")
        .create(db)
        .await
        .expect("prompt version");

    let prompt = prompt
        .into_active_model()
        .activate_version(db, &prompt_v1)
        .await
        .expect("prompt preset should activate version 1");
    assert_eq!(prompt.active_version_id, Some(prompt_v1.id));
    assert_eq!(
        prompt
            .active_version(db)
            .await
            .expect("active prompt version should load")
            .expect("prompt preset has an active version")
            .id,
        prompt_v1.id
    );
    assert_eq!(prompt.versions(db).await.expect("prompt versions").len(), 1);
    assert_eq!(
        prompt_v1
            .prompt_preset(db)
            .await
            .expect("prompt version preset should load")
            .id,
        prompt.id
    );

    assert_eq!(
        skyfilm::models::camera_presets::Model::find_by_uid(db, camera.uid)
            .await
            .expect("camera preset should be found by uid")
            .id,
        camera.id
    );
}

#[tokio::test]
#[serial]
async fn active_version_must_belong_to_preset() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let first = camera_preset().create(db).await.expect("camera preset");
    let second = camera_preset().create(db).await.expect("camera preset");
    let other_version = camera_preset_version()
        .for_camera_preset(&second)
        .create(db)
        .await
        .expect("camera version");

    let wrong_parent = first
        .clone()
        .into_active_model()
        .activate_version(db, &other_version)
        .await;
    assert!(
        wrong_parent.is_err(),
        "a camera preset cannot activate another preset's version"
    );

    let first_prompt = prompt_preset().create(db).await.expect("prompt preset");
    let second_prompt = prompt_preset().create(db).await.expect("prompt preset");
    let other_prompt_version = prompt_preset_version()
        .for_prompt_preset(&second_prompt)
        .create(db)
        .await
        .expect("prompt version");

    let wrong_prompt_parent = first_prompt
        .into_active_model()
        .activate_version(db, &other_prompt_version)
        .await;
    assert!(
        wrong_prompt_parent.is_err(),
        "a prompt preset cannot activate another preset's version"
    );
}
