use loco_rs::testing::prelude::*;
use sea_orm::IntoActiveModel;
use serial_test::serial;
use skyfilm::app::App;

use crate::factories::prelude::*;

#[tokio::test]
#[serial]
async fn can_create_shot_with_versions_and_outputs() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let project = project().create(db).await.expect("project");
    let scene = scene()
        .for_project(&project)
        .slugline("INT. CAPSULE - DAY")
        .create(db)
        .await
        .expect("scene");

    let camera = camera_preset()
        .for_project(&project)
        .create(db)
        .await
        .expect("camera preset");
    let camera_version = camera_preset_version()
        .for_camera_preset(&camera)
        .create(db)
        .await
        .expect("camera version");
    let prompt = prompt_preset()
        .for_project(&project)
        .create(db)
        .await
        .expect("prompt preset");
    let prompt_version = prompt_preset_version()
        .for_prompt_preset(&prompt)
        .create(db)
        .await
        .expect("prompt version");

    let shot = shot()
        .for_scene(&scene)
        .code("SH-001")
        .title("Hero enters the capsule")
        .create(db)
        .await
        .expect("shot should be created");

    assert_eq!(shot.project_id, project.id);
    assert_eq!(shot.scene_id, Some(scene.id));
    assert!(shot.active_version_id.is_none());

    let first = shot_version()
        .for_shot(&shot)
        .version_number(1)
        .with_camera_preset_version(&camera_version)
        .with_prompt_preset_version(&prompt_version)
        .director_prompt("Slow push in as the hero enters.")
        .create(db)
        .await
        .expect("first shot version");
    let second = shot_version()
        .for_shot(&shot)
        .version_number(2)
        .status("completed")
        .progress(100)
        .create(db)
        .await
        .expect("second shot version");

    assert_eq!(
        skyfilm::models::shot_versions::Model::find_by_number(db, shot.id, 2)
            .await
            .expect("shot version should be found")
            .id,
        second.id
    );

    let versions = shot.versions(db).await.expect("shot versions should load");
    assert_eq!(versions.len(), 2);

    let shot = shot
        .into_active_model()
        .activate_version(db, &second)
        .await
        .expect("shot should activate version 2");
    assert_eq!(shot.active_version_id, Some(second.id));
    assert_eq!(
        shot.active_version(db)
            .await
            .expect("active version should load")
            .expect("shot has an active version")
            .id,
        second.id
    );

    assert_eq!(
        shot.project(db).await.expect("shot project should load").id,
        project.id
    );
    assert_eq!(
        shot.scene(db)
            .await
            .expect("shot scene should load")
            .expect("shot has a scene")
            .id,
        scene.id
    );

    assert_eq!(
        first
            .camera_preset_version(db)
            .await
            .expect("camera preset version should load")
            .expect("version has a camera preset")
            .id,
        camera_version.id
    );
    assert_eq!(
        first
            .prompt_preset_version(db)
            .await
            .expect("prompt preset version should load")
            .expect("version has a prompt preset")
            .id,
        prompt_version.id
    );

    let output = shot_version_output()
        .for_shot_version(&second)
        .media_type("video")
        .output_role("primary_video")
        .has_audio(true)
        .create(db)
        .await
        .expect("output should be created");
    assert!(!output.uid.is_nil());
    assert_eq!(output.shot_version_id, second.id);
    assert_eq!(output.media_type, "video");
    assert!(output.has_audio);

    let outputs = second.outputs(db).await.expect("outputs should load");
    assert_eq!(outputs.len(), 1);
    assert_eq!(outputs[0].id, output.id);
    assert_eq!(
        output
            .shot_version(db)
            .await
            .expect("output version should load")
            .id,
        second.id
    );

    assert_eq!(
        skyfilm::models::shots::Model::find_by_uid(db, shot.uid)
            .await
            .expect("shot should be found by uid")
            .id,
        shot.id
    );
    assert_eq!(
        skyfilm::models::shots::Model::find_by_code(db, project.id, "SH-001")
            .await
            .expect("shot should be found by code")
            .id,
        shot.id
    );
}

#[tokio::test]
#[serial]
async fn switching_renderers_uses_the_new_defaults_not_the_old_prompt() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let project = project().create(db).await.expect("project");
    let shot = shot()
        .for_project(&project)
        .code("SH-CLOUD")
        .create(db)
        .await
        .expect("shot");
    shot_version()
        .for_shot(&shot)
        .version_number(1)
        .adapter_key("mock")
        .director_prompt("pikachu running")
        .create(db)
        .await
        .expect("mock version");

    let defaults = skyfilm::render::NewVersionDefaults {
        adapter_key: "comfyui".to_string(),
        workflow_profile_key: Some("vidu_q2_r2v".to_string()),
        director_prompt: Some("sample cloud prompt".to_string()),
    };
    let second = shot
        .create_next_version_with_defaults(db, &defaults)
        .await
        .expect("cloud version");
    assert_eq!(second.adapter_key.as_deref(), Some("comfyui"));
    assert_eq!(second.workflow_profile_key.as_deref(), Some("vidu_q2_r2v"));
    assert_eq!(
        second.director_prompt.as_deref(),
        Some("sample cloud prompt"),
        "a prompt written for the mock renderer must not carry over"
    );

    let third = shot
        .create_next_version_with_defaults(db, &defaults)
        .await
        .expect("next cloud version");
    assert_eq!(
        third.director_prompt.as_deref(),
        Some("sample cloud prompt"),
        "the prompt is copied when the renderer stays the same"
    );
}

#[tokio::test]
#[serial]
async fn shot_guards_are_enforced() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let project = project().create(db).await.expect("project");
    let first = shot()
        .for_project(&project)
        .code("SH-A")
        .create(db)
        .await
        .expect("first shot");
    let second = shot()
        .for_project(&project)
        .code("SH-B")
        .create(db)
        .await
        .expect("second shot");

    let duplicate_code = shot().for_project(&project).code("SH-A").create(db).await;
    assert!(
        duplicate_code.is_err(),
        "shot codes must be unique within a project"
    );

    shot_version()
        .for_shot(&first)
        .version_number(1)
        .create(db)
        .await
        .expect("first version");

    let duplicate_version = shot_version()
        .for_shot(&first)
        .version_number(1)
        .create(db)
        .await;
    assert!(
        duplicate_version.is_err(),
        "version numbers must be unique within a shot"
    );

    let other_version = shot_version()
        .for_shot(&second)
        .version_number(1)
        .create(db)
        .await
        .expect("second shot version");

    let wrong_parent = first
        .into_active_model()
        .activate_version(db, &other_version)
        .await;
    assert!(
        wrong_parent.is_err(),
        "a shot cannot activate another shot's version"
    );
}
