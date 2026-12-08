use std::path::Path;

use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::models::shot_versions;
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
        .endpoint_url(server.uri())
        .api_key("test-api-key-1234")
        .create(&ctx.db)
        .await
        .expect("integration");

    let project = project()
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

#[tokio::test]
#[serial]
async fn comfyui_render_uses_a_stored_workflow_and_bound_library_assets() {
    let boot = boot_test::<App>().await.expect("test app");
    let ctx = &boot.app_context;

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/upload/image"))
        .and(header("X-API-Key", "test-api-key-1234"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "name": "uploaded-character.png",
            "subfolder": "",
            "type": "input"
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/prompt"))
        .and(header("X-API-Key", "test-api-key-1234"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "prompt_id": "stored-job",
            "node_errors": {}
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/job/stored-job/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "status": "completed"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/jobs/stored-job"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "status": "completed",
            "outputs": {
                "12": {
                    "images": [
                        { "filename": "stored.mp4", "subfolder": "", "type": "output" }
                    ]
                }
            }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/view"))
        .respond_with(
            ResponseTemplate::new(302)
                .insert_header("Location", format!("{}/files/stored.mp4", server.uri())),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/files/stored.mp4"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(SAMPLE_VIDEO.to_vec()))
        .mount(&server)
        .await;

    integration()
        .endpoint_url(server.uri())
        .api_key("test-api-key-1234")
        .create(&ctx.db)
        .await
        .expect("integration");

    let project = project().create(&ctx.db).await.expect("project");
    let scene = scene()
        .for_project(&project)
        .create(&ctx.db)
        .await
        .expect("scene");
    let scene_version = skyfilm::models::scene_versions::Model::create_next(
        &ctx.db,
        &scene,
        &skyfilm::models::scene_versions::SceneVersionParams {
            shared_prompt: Some("cinematic lighting".to_string()),
            ..Default::default()
        },
    )
    .await
    .expect("scene version");

    let folder = skyfilm::models::folders::Model::ensure_library_child(
        &ctx.db,
        project.id,
        skyfilm::models::folders::CHARACTERS_NAME,
    )
    .await
    .expect("characters folder");
    let image = skyfilm::models::files::Model::create_from_upload(
        &ctx.db,
        &ctx.storage,
        &project,
        &folder,
        skyfilm::models::files::FileUpload {
            original_name: "character.png".to_string(),
            content_type: Some("image/png".to_string()),
            bytes: bytes::Bytes::from_static(include_bytes!("../../sample/image/sample.png")),
        },
    )
    .await
    .expect("character image");

    let character = character()
        .for_project(&project)
        .name("Red-Haired Woman")
        .prompt("red-haired woman in elegant attire")
        .ref_file_id(image.id)
        .create(&ctx.db)
        .await
        .expect("character");
    let pool = skyfilm::models::scene_version_characters::Model::add(
        &ctx.db,
        &scene_version,
        &character,
        Some("a"),
        None,
        None,
    )
    .await
    .expect("pool character");

    let shot = shot()
        .for_project(&project)
        .for_scene(&scene)
        .code("SH-STORED")
        .create(&ctx.db)
        .await
        .expect("shot");
    let version = shot_version()
        .for_shot(&shot)
        .with_scene_version(&scene_version)
        .version_number(1)
        .adapter_key("comfyui")
        .director_prompt("she walks forward")
        .create(&ctx.db)
        .await
        .expect("shot version");
    skyfilm::models::shot_version_characters::Model::add(
        &ctx.db,
        &version,
        &pool,
        Some("char.a".to_string()),
        None,
        None,
    )
    .await
    .expect("shot character binding");

    shot_version_workflow()
        .for_shot_version(&version)
        .api_workflow_json(serde_json::json!({
            "10": { "class_type": "LoadImage", "inputs": { "image": "placeholder.png" } },
            "11": { "class_type": "CLIPTextEncode", "inputs": { "text": "old prompt", "seed": 1 } },
            "12": { "class_type": "SaveVideo", "inputs": { "video": ["11", 0] } }
        }))
        .bindings_json(serde_json::json!({
            "version": 1,
            "slots": {
                "char.a": { "node": "10", "class_type": "LoadImage", "input": "image", "kind": "image", "managed": true },
                "prompt": { "node": "11", "class_type": "CLIPTextEncode", "input": "text", "kind": "prompt", "managed": true },
                "seed": { "node": "11", "input": "seed", "kind": "seed", "managed": true }
            }
        }))
        .create(&ctx.db)
        .await
        .expect("workflow");

    let version = render::enqueue(ctx, version)
        .await
        .expect("stored workflow render should complete");
    assert_eq!(version.status, shot_versions::STATUS_COMPLETED);
    assert_eq!(
        version.compiled_prompt.as_deref(),
        Some("cinematic lighting @a(red-haired woman in elegant attire) she walks forward")
    );
}
