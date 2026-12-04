use loco_rs::prelude::*;
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::models::folders;

use crate::factories::prelude::*;

#[tokio::test]
#[serial]
async fn every_project_gets_a_root_folder() {
    let boot = boot_test::<App>().await.expect("test app");
    let db = &boot.app_context.db;

    let project = project().name("Apollo").create(db).await.expect("project");
    let folder = project
        .folder(db)
        .await
        .expect("folder query")
        .expect("every project should have a folder");

    assert_eq!(folder.project_id, project.id);
    assert_eq!(folder.name, folders::DEFAULT_NAME);
    assert!(!folder.uid.is_nil());
    assert_eq!(
        folders::Model::find_by_uid(db, folder.uid)
            .await
            .expect("folder should be found by uid")
            .id,
        folder.id
    );
    assert_eq!(
        folders::Model::find_for_project(db, project.id)
            .await
            .expect("folder should be found for project")
            .id,
        folder.id
    );
    assert_eq!(
        folder.project(db).await.expect("folder project").id,
        project.id
    );
    assert!(folder.files(db).await.expect("folder files").is_empty());
}

#[tokio::test]
#[serial]
async fn a_project_cannot_have_two_root_folders() {
    let boot = boot_test::<App>().await.expect("test app");
    let db = &boot.app_context.db;

    let project = project().create(db).await.expect("project");
    let duplicate = folders::ActiveModel {
        project_id: ActiveValue::Set(project.id),
        name: ActiveValue::Set("Second root".to_string()),
        ..Default::default()
    }
    .insert(db)
    .await;

    assert!(
        duplicate.is_err(),
        "the one-root-folder-per-project invariant is a unique index"
    );
}

#[tokio::test]
#[serial]
async fn child_folders_form_a_breadcrumb_and_do_not_replace_the_root() {
    let boot = boot_test::<App>().await.expect("test app");
    let db = &boot.app_context.db;

    let project = project().create(db).await.expect("project");
    let root = project
        .folder(db)
        .await
        .expect("folder query")
        .expect("project folder");
    let shots = folders::Model::create_child(
        db,
        &project,
        &root,
        &folders::FolderParams {
            name: "Shots".to_string(),
        },
    )
    .await
    .expect("child folder");
    let day = folders::Model::create_child(
        db,
        &project,
        &shots,
        &folders::FolderParams {
            name: "Day 1".to_string(),
        },
    )
    .await
    .expect("nested folder");

    assert_eq!(
        day.parent(db)
            .await
            .expect("parent")
            .expect("parent folder")
            .id,
        shots.id
    );
    assert_eq!(
        root.children(db)
            .await
            .expect("root children")
            .iter()
            .map(|folder| folder.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Shots"]
    );
    assert_eq!(
        project
            .folder(db)
            .await
            .expect("folder query")
            .expect("root folder")
            .id,
        root.id,
        "the project lookup still returns the root folder"
    );
    assert_eq!(
        day.breadcrumb(db)
            .await
            .expect("breadcrumb")
            .iter()
            .map(|folder| folder.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Files", "Shots", "Day 1"]
    );

    let duplicate = folders::Model::create_child(
        db,
        &project,
        &shots,
        &folders::FolderParams {
            name: "Day 1".to_string(),
        },
    )
    .await;
    assert!(duplicate.is_err(), "sibling names should be unique");
}
