use std::path::Path;

use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::models::{organizations, shot_versions};
use skyfilm::render;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::factories::prelude::*;

const SAMPLE_VIDEO: &[u8] = include_bytes!("../../sample/video/sample.mp4");

#[tokio::test]
#[serial]
async fn comfy_router_render_polls_and_stores_the_video() {
    let boot = boot_test::<App>().await.expect("test app");
    let ctx = &boot.app_context;
    let organization = organizations::Model::find_by_slug(&ctx.db, organizations::DEFAULT_SLUG)
        .await
        .expect("default organization");

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v2/models/wan/wan2.7-r2v/requests"))
        .and(header("X-API-Key", "test-api-key-1234"))
        .respond_with(ResponseTemplate::new(201).set_body_json(serde_json::json!({
            "request_id": "job-1",
            "status": "IN_QUEUE",
            "queue_position": 0
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v2/models/wan/wan2.7-r2v/requests/job-1/status"))
        .and(header("X-API-Key", "test-api-key-1234"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "job-1",
            "status": "COMPLETED"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v2/models/wan/wan2.7-r2v/requests/job-1"))
        .and(header("X-API-Key", "test-api-key-1234"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "job-1",
            "output": {
                "task_status": "SUCCEEDED",
                "video_url": format!("{}/files/wan.mp4", server.uri())
            }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/files/wan.mp4"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(SAMPLE_VIDEO.to_vec()))
        .mount(&server)
        .await;

    integration()
        .for_organization(&organization)
        .api_key("test-api-key-1234")
        .create(&ctx.db)
        .await
        .expect("integration");

    let project = project()
        .for_organization(&organization)
        .name("Router Render")
        .create(&ctx.db)
        .await
        .expect("project");
    render_adapter_config()
        .for_project(&project)
        .adapter_key("comfy_router")
        .endpoint_url(server.uri())
        .create(&ctx.db)
        .await
        .expect("render adapter config");
    let shot = shot()
        .for_project(&project)
        .code("SH-001")
        .title("Two references")
        .create(&ctx.db)
        .await
        .expect("shot");
    let version = shot_version()
        .for_shot(&shot)
        .version_number(1)
        .adapter_key("comfy_router")
        .workflow_profile_key("wan2_7_r2v")
        .director_prompt("The woman from reference image 1 meets the robot from reference image 2.")
        .create(&ctx.db)
        .await
        .expect("shot version");

    let version = render::enqueue(ctx, version)
        .await
        .expect("router render should complete");

    assert_eq!(version.status, shot_versions::STATUS_COMPLETED);
    assert_eq!(version.progress, 100);
    assert!(version.error_message.is_none());
    assert_eq!(version.external_job_id.as_deref(), Some("job-1"));

    let outputs = version.outputs(&ctx.db).await.expect("outputs");
    assert_eq!(outputs.len(), 1);
    let output = &outputs[0];
    assert_eq!(output.media_type, "video");
    assert_eq!(output.output_role, "primary_video");
    assert_eq!(output.mime_type.as_deref(), Some("video/mp4"));
    assert!(!output.has_audio);

    let file = output
        .file(&ctx.db)
        .await
        .expect("output file")
        .expect("stored file");
    let folder = version.folder(&ctx.db).await.expect("version folder");
    assert_eq!(file.folder_id, folder.id);
    let bytes = ctx
        .storage
        .download::<Vec<u8>>(Path::new(&file.storage_key))
        .await
        .expect("stored bytes");
    assert_eq!(bytes, SAMPLE_VIDEO);
}
