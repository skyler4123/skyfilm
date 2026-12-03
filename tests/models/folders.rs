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
async fn a_project_cannot_have_two_folders() {
    let boot = boot_test::<App>().await.expect("test app");
    let db = &boot.app_context.db;

    let project = project().create(db).await.expect("project");
    let duplicate = folders::ActiveModel {
        project_id: ActiveValue::Set(project.id),
        name: ActiveValue::Set("Second folder".to_string()),
        ..Default::default()
    }
    .insert(db)
    .await;

    assert!(
        duplicate.is_err(),
        "the one-folder-per-project invariant is a unique index"
    );
}
