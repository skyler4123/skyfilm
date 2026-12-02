use loco_rs::testing::prelude::*;
use sea_orm::IntoActiveModel;
use serial_test::serial;
use skyfilm::app::App;

use crate::factories::prelude::*;

#[tokio::test]
#[serial]
async fn can_create_asset_with_versions_and_script_element() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let project = project().create(db).await.expect("project");
    let asset = asset()
        .for_project(&project)
        .name("Hero")
        .asset_type("character")
        .create(db)
        .await
        .expect("asset should be created");

    assert!(!asset.uid.is_nil());
    assert_eq!(asset.name, "Hero");
    assert_eq!(asset.asset_type, "character");
    assert!(asset.locked_version_id.is_none());

    let first = asset_version()
        .for_asset(&asset)
        .version_number(1)
        .notes("first pass")
        .create(db)
        .await
        .expect("first version should be created");
    let second = asset_version()
        .for_asset(&asset)
        .version_number(2)
        .notes("locked pass")
        .create(db)
        .await
        .expect("second version should be created");

    assert_eq!(
        skyfilm::models::asset_versions::Model::find_by_number(db, asset.id, 2)
            .await
            .expect("version should be found by number")
            .id,
        second.id
    );

    let versions = asset.versions(db).await.expect("versions should load");
    assert_eq!(versions.len(), 2);

    let locked = asset
        .clone()
        .into_active_model()
        .lock_version(db, &second)
        .await
        .expect("asset should lock to its version");
    assert_eq!(locked.locked_version_id, Some(second.id));

    assert_eq!(
        locked
            .locked_version(db)
            .await
            .expect("locked version should load")
            .expect("a version should be locked")
            .id,
        second.id
    );

    let element = script_element()
        .for_project(&project)
        .with_character_asset(&asset)
        .content("I am the hero of this scene.")
        .create(db)
        .await
        .expect("script element should be created");

    assert_eq!(element.character_asset_id, Some(asset.id));
    assert_eq!(
        element
            .character_asset(db)
            .await
            .expect("character asset should load")
            .expect("element has a character asset")
            .id,
        asset.id
    );

    let elements = asset
        .script_elements(db)
        .await
        .expect("script elements should load");
    assert_eq!(elements.len(), 1);
    assert_eq!(elements[0].id, element.id);

    assert_eq!(
        asset
            .project(db)
            .await
            .expect("asset project should load")
            .id,
        project.id
    );

    assert_eq!(
        skyfilm::models::assets::Model::find_by_uid(db, asset.uid)
            .await
            .expect("asset should be found by uid")
            .id,
        asset.id
    );

    assert_eq!(first.asset_id, asset.id);
    assert_eq!(
        second
            .asset(db)
            .await
            .expect("version asset should load")
            .id,
        asset.id
    );
}

#[tokio::test]
#[serial]
async fn asset_version_guards_are_enforced() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let project = project().create(db).await.expect("project");
    let first_asset = asset()
        .for_project(&project)
        .create(db)
        .await
        .expect("asset");
    let second_asset = asset()
        .for_project(&project)
        .create(db)
        .await
        .expect("asset");

    asset_version()
        .for_asset(&first_asset)
        .version_number(1)
        .create(db)
        .await
        .expect("first version");

    let duplicate = asset_version()
        .for_asset(&first_asset)
        .version_number(1)
        .create(db)
        .await;
    assert!(
        duplicate.is_err(),
        "version numbers must be unique within an asset"
    );

    let other_version = asset_version()
        .for_asset(&second_asset)
        .version_number(1)
        .create(db)
        .await
        .expect("version for second asset");

    let wrong_parent = first_asset
        .clone()
        .into_active_model()
        .lock_version(db, &other_version)
        .await;
    assert!(
        wrong_parent.is_err(),
        "an asset cannot lock a version from another asset"
    );
}
