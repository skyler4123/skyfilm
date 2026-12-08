use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::models::{characters, scene_versions, shot_version_workflows};

use crate::factories::prelude::*;

#[tokio::test]
#[serial]
async fn library_records_are_project_scoped_and_slugged() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let project = project().create(db).await.expect("project");
    let character = characters::Model::create(
        db,
        &project,
        &characters::CharacterParams {
            name: "Red-Haired Woman".to_string(),
            slug: None,
            prompt: Some("red-haired woman in elegant attire".to_string()),
            voice_notes: Some("soft, contemplative".to_string()),
            ref_file_uid: None,
        },
    )
    .await
    .expect("character");

    assert_eq!(character.slug, "red_haired_woman");
    assert_eq!(character.name, "Red-Haired Woman");
    assert_eq!(
        characters::Model::find_in_project(db, project.id, character.uid)
            .await
            .expect("character by uid")
            .id,
        character.id
    );

    let duplicate = characters::Model::create(
        db,
        &project,
        &characters::CharacterParams {
            name: "Another Name".to_string(),
            slug: Some("red_haired_woman".to_string()),
            prompt: None,
            voice_notes: None,
            ref_file_uid: None,
        },
    )
    .await;
    assert!(duplicate.is_err(), "slug must be unique per project");
}

#[tokio::test]
#[serial]
async fn scene_version_creation_increments_and_pins_shot_versions() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let project = project().create(db).await.expect("project");
    let scene = scene()
        .for_project(&project)
        .create(db)
        .await
        .expect("scene");
    let first = scene_versions::Model::create_next(
        db,
        &scene,
        &scene_versions::SceneVersionParams::default(),
    )
    .await
    .expect("first scene version");
    let character = character()
        .for_project(&project)
        .name("Pooled Character")
        .create(db)
        .await
        .expect("character");
    skyfilm::models::scene_version_characters::Model::add(
        db,
        &first,
        &character,
        Some("a"),
        None,
        None,
    )
    .await
    .expect("pool character");
    let second = scene_versions::Model::create_next(
        db,
        &scene,
        &scene_versions::SceneVersionParams {
            title: Some("Second pass".to_string()),
            shared_prompt: Some("muted green forest".to_string()),
            ..Default::default()
        },
    )
    .await
    .expect("second scene version");

    assert_eq!(first.version_number, 1);
    assert_eq!(second.version_number, 2);
    assert_eq!(second.shared_prompt, "muted green forest");
    assert_eq!(
        second.character_pool(db).await.expect("second pool").len(),
        1
    );
    assert_eq!(
        scene_versions::Model::latest_for_scene(db, scene.id)
            .await
            .expect("latest")
            .id,
        second.id
    );
}

#[tokio::test]
#[serial]
async fn workflows_are_one_per_shot_version_and_track_api_staleness() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let version = shot_version().create(db).await.expect("shot version");
    let workflow = shot_version_workflows::Model::ensure_for_shot_version(db, &version)
        .await
        .expect("workflow");

    let ui_only = workflow
        .save_ui(db, serde_json::json!({ "nodes": [], "links": [] }))
        .await
        .expect("ui sync");
    assert!(ui_only.api_stale);

    let api = serde_json::json!({
        "41": { "class_type": "CLIPTextEncode", "inputs": { "text": "hello" } }
    });
    let executable = ui_only.save_api(db, api).await.expect("api sync");
    assert!(!executable.api_stale);
    assert!(executable.api_workflow_json.is_some());
    assert!(executable.workflow_hash.is_some());
}
