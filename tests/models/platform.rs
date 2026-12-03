use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;

use crate::factories::prelude::*;

#[tokio::test]
#[serial]
async fn can_create_platform_records() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let organization = organization().create(db).await.expect("organization");
    let project = project()
        .for_organization(&organization)
        .create(db)
        .await
        .expect("project");
    let user = user().create(db).await.expect("user");

    let adapter = render_adapter_config()
        .for_organization(&organization)
        .for_project(&project)
        .name("Local ComfyUI")
        .adapter_key("comfyui")
        .create(db)
        .await
        .expect("adapter config");
    assert!(!adapter.uid.is_nil());
    assert!(adapter.enabled);
    assert_eq!(
        adapter
            .organization(db)
            .await
            .expect("adapter organization")
            .expect("adapter is organization scoped")
            .id,
        organization.id
    );
    assert_eq!(
        adapter
            .project(db)
            .await
            .expect("adapter project")
            .expect("adapter is project scoped")
            .id,
        project.id
    );
    assert_eq!(
        organization
            .render_adapter_configs(db)
            .await
            .expect("organization adapters")
            .len(),
        1
    );
    assert_eq!(
        project
            .render_adapter_configs(db)
            .await
            .expect("project adapters")
            .len(),
        1
    );

    let event = production_event()
        .for_organization(&organization)
        .for_project(&project)
        .for_user(&user)
        .event_name("shot.created")
        .target("shots", 42)
        .create(db)
        .await
        .expect("production event");
    assert!(!event.uid.is_nil());
    assert_eq!(event.project_id, project.id);
    assert_eq!(event.user_id, Some(user.id));
    assert_eq!(event.target_table.as_deref(), Some("shots"));
    assert_eq!(event.target_record_id, Some(42));
    assert_eq!(
        event.project(db).await.expect("event project").id,
        project.id
    );
    assert_eq!(
        event
            .user(db)
            .await
            .expect("event user")
            .expect("event has a user")
            .id,
        user.id
    );
    assert_eq!(
        event
            .organization(db)
            .await
            .expect("event organization")
            .expect("event is organization scoped")
            .id,
        organization.id
    );
    assert_eq!(
        project
            .production_events(db)
            .await
            .expect("project events")
            .len(),
        1
    );
    assert_eq!(
        user.production_events(db).await.expect("user events").len(),
        1
    );

    let snapshot = storage_usage_snapshot()
        .for_organization(&organization)
        .for_project(&project)
        .total_bytes(4096)
        .create(db)
        .await
        .expect("storage snapshot");
    assert_eq!(snapshot.total_bytes, 4096);
    assert_eq!(snapshot.asset_versions_bytes, 0);
    assert_eq!(snapshot.shot_version_outputs_bytes, 0);
    assert_eq!(
        snapshot
            .project(db)
            .await
            .expect("snapshot project")
            .expect("snapshot is project scoped")
            .id,
        project.id
    );
    assert_eq!(
        snapshot
            .organization(db)
            .await
            .expect("snapshot organization")
            .expect("snapshot is organization scoped")
            .id,
        organization.id
    );
    assert_eq!(
        project
            .storage_usage_snapshots(db)
            .await
            .expect("project snapshots")
            .len(),
        1
    );

    let usage = action_usage_event()
        .for_organization(&organization)
        .for_project(&project)
        .for_user(&user)
        .action_key("render.shot")
        .billable(true)
        .charge_cents(250)
        .create(db)
        .await
        .expect("action usage event");
    assert!(!usage.uid.is_nil());
    assert_eq!(usage.action_key, "render.shot");
    assert_eq!(usage.quantity, 1);
    assert!(usage.billable);
    assert_eq!(usage.charge_cents, 250);
    assert_eq!(
        usage
            .project(db)
            .await
            .expect("usage project")
            .expect("usage is project scoped")
            .id,
        project.id
    );
    assert_eq!(
        usage
            .user(db)
            .await
            .expect("usage user")
            .expect("usage has a user")
            .id,
        user.id
    );
    assert_eq!(
        usage
            .organization(db)
            .await
            .expect("usage organization")
            .expect("usage is organization scoped")
            .id,
        organization.id
    );
    assert_eq!(
        skyfilm::models::action_usage_events::Model::find_by_uid(db, usage.uid)
            .await
            .expect("usage should be found by uid")
            .id,
        usage.id
    );
    assert_eq!(
        project
            .action_usage_events(db)
            .await
            .expect("project usage")
            .len(),
        1
    );
    assert_eq!(
        organization
            .action_usage_events(db)
            .await
            .expect("organization usage")
            .len(),
        1
    );
    assert_eq!(
        user.action_usage_events(db)
            .await
            .expect("user usage")
            .len(),
        1
    );
}
