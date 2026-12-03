use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;

use crate::factories::prelude::*;

#[tokio::test]
#[serial]
async fn link_tables_traverse_both_directions() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let project = project().create(db).await.expect("project");
    let first_shot = shot().for_project(&project).create(db).await.expect("shot");
    let element = script_element()
        .for_project(&project)
        .content("We choose to go to the moon.")
        .create(db)
        .await
        .expect("script element");

    let shot_element_link = shots_script_elements_link()
        .for_shot(&first_shot)
        .for_script_element(&element)
        .link_role("dialogue")
        .position(1)
        .create(db)
        .await
        .expect("shot/script element link");
    assert_eq!(shot_element_link.shot_id, first_shot.id);
    assert_eq!(shot_element_link.script_element_id, element.id);
    assert_eq!(
        shot_element_link
            .shot(db)
            .await
            .expect("link shot should load")
            .id,
        first_shot.id
    );
    assert_eq!(
        shot_element_link
            .script_element(db)
            .await
            .expect("link element should load")
            .id,
        element.id
    );

    let linked_elements = first_shot
        .script_elements(db)
        .await
        .expect("shot elements should load");
    assert_eq!(linked_elements.len(), 1);
    assert_eq!(linked_elements[0].id, element.id);

    let linked_shots = element.shots(db).await.expect("element shots");
    assert_eq!(linked_shots.len(), 1);
    assert_eq!(linked_shots[0].id, first_shot.id);

    let asset = asset()
        .for_project(&project)
        .name("Mission patch")
        .asset_type("prop")
        .create(db)
        .await
        .expect("asset");
    let second_shot = shot()
        .for_project(&project)
        .create(db)
        .await
        .expect("second shot");
    assets_shots_link()
        .for_asset(&asset)
        .for_shot(&second_shot)
        .cast_role("hero")
        .notes("Worn on the flight suit")
        .create(db)
        .await
        .expect("asset/shot link");

    let shot_assets = second_shot.assets(db).await.expect("shot assets");
    assert_eq!(shot_assets.len(), 1);
    assert_eq!(shot_assets[0].id, asset.id);
    let asset_shots = asset.shots(db).await.expect("asset shots");
    assert_eq!(asset_shots.len(), 1);
    assert_eq!(asset_shots[0].id, second_shot.id);

    let asset_version = asset_version()
        .for_asset(&asset)
        .create(db)
        .await
        .expect("asset version");
    let first_version = shot_version()
        .for_shot(&first_shot)
        .create(db)
        .await
        .expect("shot version");
    asset_versions_shot_versions_link()
        .for_asset_version(&asset_version)
        .for_shot_version(&first_version)
        .slot_name("reference")
        .create(db)
        .await
        .expect("asset version/shot version link");

    let referenced_assets = first_version
        .asset_versions(db)
        .await
        .expect("shot version assets");
    assert_eq!(referenced_assets.len(), 1);
    assert_eq!(referenced_assets[0].id, asset_version.id);
    let linked_shot_versions = asset_version
        .shot_versions(db)
        .await
        .expect("asset version shot versions");
    assert_eq!(linked_shot_versions.len(), 1);
    assert_eq!(linked_shot_versions[0].id, first_version.id);

    let output = shot_version_output()
        .for_shot_version(&first_version)
        .output_role("last_frame")
        .create(db)
        .await
        .expect("output");
    let downstream_shot = shot()
        .for_project(&project)
        .create(db)
        .await
        .expect("downstream shot");
    let downstream_version = shot_version()
        .for_shot(&downstream_shot)
        .create(db)
        .await
        .expect("downstream version");
    shot_version_outputs_shot_versions_link()
        .for_shot_version_output(&output)
        .for_shot_version(&downstream_version)
        .slot_name("continuity")
        .create(db)
        .await
        .expect("output/shot version link");

    let reference_outputs = downstream_version
        .reference_outputs(db)
        .await
        .expect("reference outputs");
    assert_eq!(reference_outputs.len(), 1);
    assert_eq!(reference_outputs[0].id, output.id);
    let linked_versions = output
        .linked_shot_versions(db)
        .await
        .expect("output linked versions");
    assert_eq!(linked_versions.len(), 1);
    assert_eq!(linked_versions[0].id, downstream_version.id);
}

#[tokio::test]
#[serial]
async fn duplicate_links_are_rejected() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let shot = shot().create(db).await.expect("shot");
    let element = script_element().create(db).await.expect("script element");

    shots_script_elements_link()
        .for_shot(&shot)
        .for_script_element(&element)
        .create(db)
        .await
        .expect("first link");

    let duplicate = shots_script_elements_link()
        .for_shot(&shot)
        .for_script_element(&element)
        .create(db)
        .await;
    assert!(
        duplicate.is_err(),
        "a shot/script element pair may only be linked once"
    );
}
