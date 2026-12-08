use axum::http::{header, HeaderValue};
use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::dtos::projects::ProjectEnvelope;
use skyfilm::models::{organizations, projects, scenes, shot_versions};

use crate::factories::prelude::*;

async fn default_organization(ctx: &loco_rs::app::AppContext) -> organizations::Model {
    organizations::Model::find_by_slug(&ctx.db, organizations::DEFAULT_SLUG)
        .await
        .expect("Init should create the default organization")
}

fn redirect_location(res: &axum_test::TestResponse) -> String {
    res.headers()
        .get("location")
        .expect("redirect should have a location")
        .to_str()
        .expect("location should be text")
        .to_string()
}

fn html_render_request(request: &axum_test::TestServer, url: &str) -> axum_test::TestRequest {
    request
        .post(url)
        .add_header(header::ACCEPT, HeaderValue::from_static("text/html"))
}

#[tokio::test]
#[serial]
async fn project_dashboard_shell_has_no_records_and_json_is_scoped() {
    request::<App, _, _>(|request, ctx| async move {
        let default_org = default_organization(&ctx).await;
        let apollo = project()
            .for_organization(&default_org)
            .name("Hidden Apollo")
            .logline("A moon mission.")
            .create(&ctx.db)
            .await
            .expect("project");
        let (scene, shot, version) = scenes::Model::create_with_shot_and_version(
            &ctx.db,
            &apollo,
            &scenes::SceneParams {
                slugline: "INT. HIDDEN BUNKER - NIGHT".to_string(),
                summary: Some("The launch window opens.".to_string()),
            },
        )
        .await
        .expect("scene with shot and version");
        version
            .update_prompt_config(
                &ctx.db,
                &shot_versions::ShotVersionParams {
                    director_prompt: Some("Slow push in on the console.".to_string()),
                    adapter_key: "mock".to_string(),
                },
            )
            .await
            .expect("prompt");

        let res = request
            .get(&format!("/projects/{}", apollo.uid))
            .content_type("text/html")
            .await;
        assert_eq!(res.status_code(), 200);
        let text = res.text();
        assert!(text.contains(r#"data-controller="projects--show""#));
        assert!(text.contains(r#"data-projects--show-json-url-value="/projects/{uid}.json""#));
        assert!(text
            .contains(r#"data-projects--show-scene-url-template-value="/projects/{uid}/scenes""#));
        assert!(text.contains(r#"data-projects--show-target="content""#));
        assert!(text.contains(r#"data-testid="project-content""#));
        assert!(
            !text.contains("Hidden Apollo"),
            "the shell must not embed the project record"
        );
        assert!(
            !text.contains("INT. HIDDEN BUNKER - NIGHT"),
            "the shell must not embed scene data"
        );
        assert!(
            !text.contains(&apollo.uid.to_string()),
            "the shell must not embed record identifiers"
        );
        assert!(
            !text.contains(&scene.uid.to_string()) && !text.contains(&shot.uid.to_string()),
            "the shell must not embed nested record identifiers"
        );

        let res = request.get(&format!("/projects/{}.json", apollo.uid)).await;
        assert_eq!(res.status_code(), 200);
        let body: ProjectEnvelope = serde_json::from_str(&res.text()).expect("dashboard JSON");
        assert_eq!(body.project.name, "Hidden Apollo");
        assert_eq!(body.renderer_keys, vec!["mock", "comfyui", "comfy_router"]);
        assert!(!body.has_active_render);
        assert_eq!(body.scenes.len(), 1);
        assert_eq!(body.scenes[0].scene_number, 1);
        assert_eq!(body.scenes[0].slugline, "INT. HIDDEN BUNKER - NIGHT");
        assert_eq!(body.scenes[0].shots.len(), 1);
        assert_eq!(body.scenes[0].shots[0].code, "SH-001");
        assert_eq!(body.scenes[0].shots[0].versions.len(), 1);
        assert_eq!(
            body.scenes[0].shots[0].versions[0]
                .director_prompt
                .as_deref(),
            Some("Slow push in on the console.")
        );
        assert_eq!(
            body.scenes[0].shots[0].versions[0].adapter_key.as_deref(),
            Some("mock")
        );
        assert!(body.scenes[0].shots[0].versions[0].outputs.is_empty());

        let other_organization = organization()
            .name("Other Studio")
            .create(&ctx.db)
            .await
            .expect("other organization");
        let other_project = project()
            .for_organization(&other_organization)
            .name("Borealis")
            .create(&ctx.db)
            .await
            .expect("other project");

        let res = request
            .get(&format!("/projects/{}.json", other_project.uid))
            .await;
        assert_eq!(res.status_code(), 404);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn scene_version_and_prompt_forms_redirect_and_persist() {
    request::<App, _, _>(|request, ctx| async move {
        let organization = default_organization(&ctx).await;
        let project = project()
            .for_organization(&organization)
            .name("Form Apollo")
            .create(&ctx.db)
            .await
            .expect("project");
        let project_uid = project.uid.to_string();

        let res = request
            .post(&format!("/projects/{project_uid}/scenes"))
            .form(&serde_json::json!({
                "slugline": "EXT. LAUNCH PAD - DAY",
                "summary": "The crew boards.",
            }))
            .await;
        assert_eq!(res.status_code(), 303);
        assert!(redirect_location(&res).starts_with(&format!("/projects/{project_uid}#scene-")));

        let saved = projects::Model::find_by_uid(&ctx.db, project.uid)
            .await
            .expect("project should still exist");
        let scenes = saved.scenes(&ctx.db).await.expect("scenes");
        assert_eq!(scenes.len(), 1);
        assert_eq!(scenes[0].slugline, "EXT. LAUNCH PAD - DAY");
        assert_eq!(scenes[0].scene_number, 1);

        let shots = scenes[0].shots(&ctx.db).await.expect("shots");
        assert_eq!(shots.len(), 1);
        assert_eq!(shots[0].code, "SH-001");
        assert_eq!(shots[0].title, "EXT. LAUNCH PAD - DAY");

        let versions = shots[0].versions(&ctx.db).await.expect("versions");
        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].version_number, 1);
        assert_eq!(versions[0].adapter_key.as_deref(), Some("mock"));

        let update_url = format!(
            "/projects/{project_uid}/shots/{}/versions/{}",
            shots[0].uid, versions[0].uid
        );
        let res = request
            .post(&update_url)
            .form(&serde_json::json!({
                "director_prompt": "A wide shot of the crew walking to the rocket.",
                "adapter_key": "mock",
            }))
            .await;
        assert_eq!(res.status_code(), 303);
        assert!(redirect_location(&res).contains("#version-"));

        let versions = shots[0].versions(&ctx.db).await.expect("versions");
        assert_eq!(
            versions[0].director_prompt.as_deref(),
            Some("A wide shot of the crew walking to the rocket.")
        );

        let res = request
            .post(&format!(
                "/projects/{project_uid}/shots/{}/versions",
                shots[0].uid
            ))
            .await;
        assert_eq!(res.status_code(), 303);
        assert!(redirect_location(&res).contains("#version-"));

        let versions = shots[0].versions(&ctx.db).await.expect("versions");
        assert_eq!(versions.len(), 2);
        assert_eq!(versions[1].version_number, 2);
        assert_eq!(
            versions[1].director_prompt.as_deref(),
            Some("A wide shot of the crew walking to the rocket.")
        );
        assert_eq!(versions[1].status, shot_versions::STATUS_PENDING);

        let res = request
            .post(&format!(
                "/projects/{project_uid}/shots/{}/versions/{}",
                shots[0].uid, versions[1].uid
            ))
            .form(&serde_json::json!({
                "director_prompt": "Should not save.",
                "adapter_key": "unknown",
            }))
            .await;
        assert_eq!(res.status_code(), 303);
        assert!(redirect_location(&res).contains("?error=1"));

        let versions = shots[0].versions(&ctx.db).await.expect("versions");
        assert_eq!(
            versions[1].director_prompt.as_deref(),
            Some("A wide shot of the crew walking to the rocket."),
            "an unsupported renderer must not save the form"
        );
        assert_eq!(versions[1].adapter_key.as_deref(), Some("mock"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn render_form_waits_and_dashboard_json_shows_outputs() {
    request::<App, _, _>(|request, ctx| async move {
        let organization = default_organization(&ctx).await;
        let project = project()
            .for_organization(&organization)
            .name("Render Apollo")
            .create(&ctx.db)
            .await
            .expect("project");
        let (_, shot, version) = scenes::Model::create_with_shot_and_version(
            &ctx.db,
            &project,
            &scenes::SceneParams {
                slugline: "INT. CAPSULE - DAY".to_string(),
                summary: None,
            },
        )
        .await
        .expect("scene");
        let version_uid = version.uid;
        version
            .update_prompt_config(
                &ctx.db,
                &shot_versions::ShotVersionParams {
                    director_prompt: Some("Hero enters the capsule.".to_string()),
                    adapter_key: "mock".to_string(),
                },
            )
            .await
            .expect("prompt");

        let render_url = format!(
            "/projects/{}/shots/{}/versions/{}/render",
            project.uid, shot.uid, version_uid
        );
        let res = html_render_request(&request, &render_url)
            .form(&serde_json::json!({}))
            .await;
        assert_eq!(res.status_code(), 303);
        assert_eq!(
            redirect_location(&res),
            format!("/projects/{}#version-{}", project.uid, version_uid)
        );

        let versions = shot.versions(&ctx.db).await.expect("versions");
        let rendered = &versions[0];
        assert_eq!(rendered.status, shot_versions::STATUS_COMPLETED);
        assert_eq!(rendered.progress, 100);
        let outputs = rendered.outputs(&ctx.db).await.expect("outputs");
        assert_eq!(outputs.len(), 3);

        let res = request
            .get(&format!("/projects/{}.json", project.uid))
            .await;
        assert_eq!(res.status_code(), 200);
        let body: ProjectEnvelope = serde_json::from_str(&res.text()).expect("dashboard JSON");
        let version_card = &body.scenes[0].shots[0].versions[0];
        assert_eq!(version_card.status, shot_versions::STATUS_COMPLETED);
        assert_eq!(version_card.outputs.len(), 3);
        assert!(!body.has_active_render);
        for output in &version_card.outputs {
            let file = output.file.as_ref().expect("output file");
            assert!(file.content_url.starts_with("/files/"));
            assert!(!file.original_name.is_empty());
        }

        let res = html_render_request(&request, &render_url)
            .form(&serde_json::json!({}))
            .await;
        assert_eq!(res.status_code(), 303);
        assert!(redirect_location(&res).contains("?error=1"));

        let next = shot
            .create_next_version(&ctx.db)
            .await
            .expect("next version");
        let res = request
            .post(&format!(
                "/projects/{}/shots/{}/versions/{}/render",
                project.uid, shot.uid, next.uid
            ))
            .json(&serde_json::json!({}))
            .await;
        assert_eq!(res.status_code(), 202);
        let body: skyfilm::dtos::shot_versions::RenderMutationResponse =
            serde_json::from_str(&res.text()).expect("render JSON");
        assert_eq!(body.shot_version.status, shot_versions::STATUS_COMPLETED);
        assert_eq!(body.shot_version.outputs.len(), 3);
    })
    .await;
}
