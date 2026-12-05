use loco_rs::testing::prelude::*;
use sea_orm::{ActiveModelTrait, ActiveValue, IntoActiveModel};
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::models::{scenes, shot_versions};

use crate::factories::prelude::*;

#[tokio::test]
#[serial]
async fn can_create_project_and_scenes() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let organization = organization().create(db).await.expect("organization");
    let project = project()
        .for_organization(&organization)
        .name("Apollo")
        .status("active")
        .create(db)
        .await
        .expect("project should be created");

    assert!(!project.uid.is_nil());
    assert_eq!(project.name, "Apollo");
    assert_eq!(project.organization_id, Some(organization.id));
    assert_eq!(project.status, "active");
    assert_eq!(project.default_fps, 24);
    assert_eq!(project.default_width, 1920);
    assert_eq!(project.default_height, 1080);

    assert_eq!(
        project
            .organization(db)
            .await
            .expect("organization should load")
            .expect("project is scoped to an organization")
            .id,
        organization.id
    );
    assert_eq!(
        organization
            .projects(db)
            .await
            .expect("projects should load")
            .len(),
        1
    );

    let created_scenes = create_list(
        scene()
            .for_project(&project)
            .slugline("INT. MISSION CONTROL - NIGHT"),
        2,
        db,
    )
    .await
    .expect("scenes should be created");
    let first = &created_scenes[0];
    let second = &created_scenes[1];

    assert_eq!(first.scene_number, 1);
    assert_eq!(second.scene_number, 2);
    assert_eq!(first.project_id, project.id);

    let scenes = project.scenes(db).await.expect("scenes should load");
    assert_eq!(scenes.len(), 2);

    assert_eq!(
        first
            .project(db)
            .await
            .expect("scene project should load")
            .id,
        project.id
    );
    assert_eq!(
        skyfilm::models::scenes::Model::find_by_number(db, project.id, 2)
            .await
            .expect("scene should be found by number")
            .id,
        second.id
    );

    let found = skyfilm::models::projects::Model::find_by_uid(db, project.uid)
        .await
        .expect("project should be found by uid");
    assert_eq!(found.id, project.id);
}

#[tokio::test]
#[serial]
async fn duplicate_scene_number_is_rejected() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let project = project().create(db).await.expect("project");
    scene()
        .for_project(&project)
        .number(1)
        .create(db)
        .await
        .expect("first scene");

    let duplicate = scene().for_project(&project).number(1).create(db).await;
    assert!(
        duplicate.is_err(),
        "scene numbers must be unique within a project"
    );
}

#[tokio::test]
#[serial]
async fn scene_creation_builds_shot_version_folders_and_dashboard() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let project = project().create(db).await.expect("project");
    let (scene, shot, version) = scenes::Model::create_with_shot_and_version(
        db,
        &project,
        &scenes::SceneParams {
            slugline: "INT. ARCHIVE - NIGHT".to_string(),
            summary: Some("The record room is dark.".to_string()),
        },
    )
    .await
    .expect("scene with shot and version");

    assert_eq!(scene.scene_number, 1);
    assert_eq!(scene.position, 1);
    assert_eq!(shot.scene_id, Some(scene.id));
    assert_eq!(shot.code, "SH-001");
    assert_eq!(version.version_number, 1);
    assert_eq!(version.adapter_key.as_deref(), Some("mock"));
    assert_eq!(version.status, shot_versions::STATUS_PENDING);

    assert!(
        shot.folder(db).await.is_ok(),
        "the shot folder should be created in the same transaction"
    );
    assert_eq!(
        version
            .folder(db)
            .await
            .expect("version folder should exist")
            .name,
        "v1"
    );

    let first = version
        .update_prompt_config(
            db,
            &shot_versions::ShotVersionParams {
                director_prompt: Some("Slow pan across the shelves.".to_string()),
                adapter_key: "mock".to_string(),
            },
        )
        .await
        .expect("prompt should save");
    assert_eq!(
        first.director_prompt.as_deref(),
        Some("Slow pan across the shelves.")
    );

    let next = shot
        .create_next_version(db)
        .await
        .expect("next version should be created");
    assert_eq!(next.version_number, 2);
    assert_eq!(
        next.director_prompt.as_deref(),
        Some("Slow pan across the shelves."),
        "the next version should copy the previous prompt"
    );

    let dashboard = project.dashboard(db).await.expect("dashboard");
    assert_eq!(dashboard.project.id, project.id);
    assert_eq!(dashboard.scenes.len(), 1);
    assert_eq!(dashboard.scenes[0].scene.id, scene.id);
    assert_eq!(dashboard.scenes[0].shots.len(), 1);
    assert_eq!(dashboard.scenes[0].shots[0].shot.id, shot.id);
    assert_eq!(dashboard.scenes[0].shots[0].versions.len(), 2);
    assert!(!dashboard.has_active_render);

    let mut active = next.into_active_model();
    active.status = ActiveValue::Set(shot_versions::STATUS_RENDERING.to_string());
    active.update(db).await.expect("rendering status");

    let dashboard = project.dashboard(db).await.expect("refreshed dashboard");
    assert!(dashboard.has_active_render);
}
