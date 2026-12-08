use loco_rs::testing::prelude::*;
use sea_orm::{ActiveModelTrait, ActiveValue, IntoActiveModel};
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::dtos::workflows::{WorkflowEnvelope, WorkflowMutationResponse};

use crate::factories::prelude::*;

#[tokio::test]
#[serial]
async fn workflow_shell_json_seed_export_and_sync() {
    request::<App, _, _>(|request, ctx| async move {
        let project = project().create(&ctx.db).await.expect("project");
        let scene = scene()
            .for_project(&project)
            .create(&ctx.db)
            .await
            .expect("scene");
        let scene_version = scene_version()
            .for_scene(&scene)
            .create(&ctx.db)
            .await
            .expect("scene version");
        let character = character()
            .for_project(&project)
            .name("Red-Haired Woman")
            .prompt("red-haired woman")
            .create(&ctx.db)
            .await
            .expect("character");
        skyfilm::models::scene_version_characters::Model::add(
            &ctx.db,
            &scene_version,
            &character,
            Some("a"),
            None,
            None,
        )
        .await
        .expect("pool character");
        let second_character = crate::factories::library::character()
            .for_project(&project)
            .name("Aged Robot")
            .prompt("aged robot")
            .create(&ctx.db)
            .await
            .expect("second character");
        skyfilm::models::scene_version_characters::Model::add(
            &ctx.db,
            &scene_version,
            &second_character,
            Some("b"),
            None,
            None,
        )
        .await
        .expect("second pool character");
        let shot = shot()
            .for_scene(&scene)
            .code("SH-WF")
            .create(&ctx.db)
            .await
            .expect("shot");
        let version = shot_version()
            .for_shot(&shot)
            .with_scene_version(&scene_version)
            .adapter_key("comfyui")
            .create(&ctx.db)
            .await
            .expect("version");
        let base = format!(
            "/projects/{}/shots/{}/versions/{}/workflow",
            project.uid, shot.uid, version.uid
        );

        let res = request.get(&base).content_type("text/html").await;
        assert_eq!(res.status_code(), 200);
        let text = res.text();
        assert!(text.contains(r#"data-controller="workflows--show""#));
        assert!(text.contains(r#"data-testid="workflow-page""#));

        let res = request.get(&base).await;
        assert_eq!(res.status_code(), 200);
        let body: WorkflowEnvelope = serde_json::from_str(&res.text()).expect("workflow JSON");
        assert!(body.workflow.is_none());

        let res = request
            .post(&format!("{base}/seed"))
            .json(&serde_json::json!({ "source": "bundled" }))
            .await;
        assert_eq!(res.status_code(), 200);
        let body: WorkflowMutationResponse =
            serde_json::from_str(&res.text()).expect("seed response");
        assert!(body.workflow.api_available);
        assert!(!body.workflow.api_stale);
        assert_eq!(body.workflow.origin, "bundled");
        assert!(body.workflow.bindings["slots"].get("char.a").is_some());
        assert!(body.workflow.bindings["slots"].get("char.b").is_some());

        let res = request.get(&format!("{base}/export?format=api")).await;
        assert_eq!(res.status_code(), 200);
        assert!(res
            .headers()
            .get("content-disposition")
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.contains("SH-WF_v1_workflow_api.json")));
        let api: serde_json::Value = serde_json::from_str(&res.text()).expect("exported API");
        assert!(api.get("41").is_some());

        let custom_api = serde_json::json!({
            "10": { "class_type": "LoadImage", "inputs": { "image": "placeholder.png" } },
            "11": { "class_type": "CLIPTextEncode", "inputs": { "text": "old", "seed": 1 } },
            "12": { "class_type": "SaveVideo", "inputs": { "video": ["11", 0] } }
        });
        let bindings = serde_json::json!({
            "version": 1,
            "slots": {
                "prompt": { "node": "11", "input": "text", "kind": "prompt", "managed": true },
                "seed": { "node": "11", "input": "seed", "kind": "seed", "managed": true }
            }
        });
        let res = request
            .post(&format!("{base}/sync"))
            .json(&serde_json::json!({
                "api_workflow_json": custom_api,
                "bindings_json": bindings,
            }))
            .await;
        assert_eq!(res.status_code(), 200);
        let body: WorkflowMutationResponse =
            serde_json::from_str(&res.text()).expect("sync response");
        assert_eq!(body.workflow.origin, "synced");
        assert!(!body.workflow.api_stale);

        let res = request
            .post(&format!("{base}/promote"))
            .json(&serde_json::json!({}))
            .await;
        assert_eq!(res.status_code(), 200);
        let promoted =
            skyfilm::models::scene_versions::Model::find_by_uid(&ctx.db, scene_version.uid)
                .await
                .expect("scene version");
        assert!(promoted.default_api_workflow_json.is_some());
        assert!(promoted.default_bindings_json.is_some());

        let second = shot_version()
            .for_shot(&shot)
            .with_scene_version(&scene_version)
            .version_number(2)
            .adapter_key("comfyui")
            .create(&ctx.db)
            .await
            .expect("second version");
        let second_base = format!(
            "/projects/{}/shots/{}/versions/{}/workflow",
            project.uid, shot.uid, second.uid
        );
        let res = request
            .post(&format!("{second_base}/seed"))
            .json(&serde_json::json!({ "source": "scene" }))
            .await;
        assert_eq!(res.status_code(), 200);
        let body: WorkflowMutationResponse =
            serde_json::from_str(&res.text()).expect("scene seed response");
        assert!(body.workflow.api_available);
        assert_eq!(body.workflow.origin, "scene");

        let res = request
            .post(&format!("{base}/sync"))
            .json(&serde_json::json!({
                "ui_workflow_json": { "nodes": [], "links": [] },
            }))
            .await;
        assert_eq!(res.status_code(), 200);
        let body: WorkflowMutationResponse =
            serde_json::from_str(&res.text()).expect("ui sync response");
        assert!(body.workflow.api_stale);
        assert!(body.workflow.ui_available);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn workflow_sync_rejects_broken_bindings_and_completed_versions() {
    request::<App, _, _>(|request, ctx| async move {
        let project = project().create(&ctx.db).await.expect("project");
        let shot = shot().for_project(&project).create(&ctx.db).await.expect("shot");
        let version = shot_version()
            .for_shot(&shot)
            .adapter_key("comfyui")
            .create(&ctx.db)
            .await
            .expect("version");
        let base = format!(
            "/projects/{}/shots/{}/versions/{}/workflow",
            project.uid, shot.uid, version.uid
        );

        let res = request
            .post(&format!("{base}/sync"))
            .json(&serde_json::json!({
                "api_workflow_json": {
                    "10": { "class_type": "CLIPTextEncode", "inputs": { "text": "hello" } }
                },
                "bindings_json": {
                    "version": 1,
                    "slots": {
                        "prompt": { "node": "99", "input": "text", "kind": "prompt", "managed": true }
                    }
                }
            }))
            .await;
        assert_eq!(res.status_code(), 422);

        let mut active = version.clone().into_active_model();
        active.status = ActiveValue::Set("completed".to_string());
        active.update(&ctx.db).await.expect("complete version");

        let res = request
            .post(&format!("{base}/sync"))
            .json(&serde_json::json!({
                "api_workflow_json": {
                    "10": { "class_type": "CLIPTextEncode", "inputs": { "text": "hello" } }
                }
            }))
            .await;
        assert_eq!(res.status_code(), 422);
    })
    .await;
}
