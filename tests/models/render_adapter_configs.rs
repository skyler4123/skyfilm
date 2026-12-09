use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;

use crate::factories::prelude::*;

#[tokio::test]
#[serial]
async fn can_create_project_and_global_adapter_configs() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;

    let project = project().create(db).await.expect("project");

    let adapter = render_adapter_config()
        .for_project(&project)
        .name("Local ComfyUI")
        .adapter_key("comfyui")
        .create(db)
        .await
        .expect("adapter config");
    assert!(!adapter.uid.is_nil());
    assert!(adapter.enabled);
    assert_eq!(adapter.project_id, Some(project.id));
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
        project
            .render_adapter_configs(db)
            .await
            .expect("project adapters")
            .len(),
        1
    );

    let global = render_adapter_config()
        .name("Global ComfyUI")
        .adapter_key("mock")
        .create(db)
        .await
        .expect("global adapter config");
    assert_eq!(global.project_id, None);
    assert!(
        global
            .project(db)
            .await
            .expect("global project query")
            .is_none(),
        "a global config is not scoped to a project"
    );

    assert_eq!(
        skyfilm::models::render_adapter_configs::Model::find_by_uid(db, global.uid)
            .await
            .expect("config should be found by uid")
            .id,
        global.id
    );
}
