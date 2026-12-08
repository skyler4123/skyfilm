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
async fn comfyui_render_uploads_submits_polls_and_stores_the_video() {
    let boot = boot_test::<App>().await.expect("test app");
    let ctx = &boot.app_context;
    let organization = organizations::Model::find_by_slug(&ctx.db, organizations::DEFAULT_SLUG)
        .await
        .expect("default organization");

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/upload/image"))
        .and(header("X-API-Key", "test-api-key-1234"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "name": "uploaded-subject.jpg",
            "subfolder": "",
            "type": "input"
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/prompt"))
        .and(header("X-API-Key", "test-api-key-1234"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "prompt_id": "job-1",
            "number": 1,
            "node_errors": {}
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/job/job-1/status"))
        .and(header("X-API-Key", "test-api-key-1234"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "job-1",
            "status": "completed"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/jobs/job-1"))
        .and(header("X-API-Key", "test-api-key-1234"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "job-1",
            "status": "completed",
            "outputs": {
                "37": {
                    "images": [
                        {
                            "filename": "result.mp4",
                            "subfolder": "video",
                            "type": "output"
                        }
                    ]
                }
            }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/view"))
        .and(header("X-API-Key", "test-api-key-1234"))
        .respond_with(
            ResponseTemplate::new(302)
                .insert_header("Location", format!("{}/files/result.mp4", server.uri())),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/files/result.mp4"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(SAMPLE_VIDEO.to_vec()))
        .mount(&server)
        .await;

    integration()
        .for_organization(&organization)
        .endpoint_url(server.uri())
        .api_key("test-api-key-1234")
        .create(&ctx.db)
        .await
        .expect("integration");

    let project = project()
        .for_organization(&organization)
        .name("Cloud Render")
        .create(&ctx.db)
        .await
        .expect("project");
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
        .adapter_key("comfyui")
        .workflow_profile_key("vidu_q2_r2v")
        .director_prompt("The robot meets the woman in the forest.")
        .create(&ctx.db)
        .await
        .expect("shot version");

    let version = render::enqueue(ctx, version)
        .await
        .expect("cloud render should complete");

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
