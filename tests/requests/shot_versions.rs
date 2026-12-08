use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::dtos::projects::ValidationErrors;
use skyfilm::dtos::shot_versions::{RenderMutationResponse, ShotVersionEnvelope};
use skyfilm::models::{organizations, shot_versions};

use crate::factories::prelude::*;

async fn default_organization(ctx: &loco_rs::app::AppContext) -> organizations::Model {
    organizations::Model::find_by_slug(&ctx.db, organizations::DEFAULT_SLUG)
        .await
        .expect("Init should create the default organization")
}

fn render_url(project_uid: &str, shot_uid: &str, version_uid: &str) -> String {
    format!("/projects/{project_uid}/shots/{shot_uid}/versions/{version_uid}/render")
}

fn show_url(project_uid: &str, shot_uid: &str, version_uid: &str) -> String {
    format!("/projects/{project_uid}/shots/{shot_uid}/versions/{version_uid}")
}

#[tokio::test]
#[serial]
async fn can_render_and_show_a_shot_version() {
    request::<App, _, _>(|request, ctx| async move {
        let organization = default_organization(&ctx).await;
        let project = project()
            .for_organization(&organization)
            .name("Render Apollo")
            .create(&ctx.db)
            .await
            .expect("project");
        let shot = shot()
            .for_project(&project)
            .code("SH-001")
            .create(&ctx.db)
            .await
            .expect("shot");
        let version = shot_version()
            .for_shot(&shot)
            .version_number(1)
            .adapter_key("mock")
            .create(&ctx.db)
            .await
            .expect("shot version");

        let url = render_url(
            &project.uid.to_string(),
            &shot.uid.to_string(),
            &version.uid.to_string(),
        );
        let res = request.post(&url).json(&serde_json::json!({})).await;
        assert_eq!(res.status_code(), 202);
        let body: RenderMutationResponse = serde_json::from_str(&res.text()).expect("render JSON");
        assert_eq!(body.message, "shot-versions-toast-render-queued");
        assert_eq!(body.shot_version.uid, version.uid.to_string());
        assert_eq!(body.shot_version.status, shot_versions::STATUS_COMPLETED);
        assert_eq!(body.shot_version.progress, 100);
        assert_eq!(body.shot_version.outputs.len(), 3);
        assert_eq!(
            body.shot_version
                .folder
                .as_ref()
                .expect("version folder")
                .name,
            "v1"
        );
        for output in &body.shot_version.outputs {
            let file = output.file.as_ref().expect("output file");
            assert_eq!(output.byte_size, Some(file.byte_size));
            assert!(file.content_url.starts_with("/files/"));
        }

        let res = request
            .get(&show_url(
                &project.uid.to_string(),
                &shot.uid.to_string(),
                &version.uid.to_string(),
            ))
            .await;
        assert_eq!(res.status_code(), 200);
        let body: ShotVersionEnvelope = serde_json::from_str(&res.text()).expect("show JSON");
        assert_eq!(body.shot_version.status, shot_versions::STATUS_COMPLETED);
        assert_eq!(body.shot_version.outputs.len(), 3);

        let res = request.post(&url).json(&serde_json::json!({})).await;
        assert_eq!(res.status_code(), 422);
        let errors: ValidationErrors = serde_json::from_str(&res.text()).expect("error JSON");
        assert!(errors
            .errors
            .iter()
            .any(|error| error.field == "render" && error.code == "completed"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn render_rejects_in_progress_unsupported_and_invisible_versions() {
    request::<App, _, _>(|request, ctx| async move {
        let organization = default_organization(&ctx).await;
        let project = project()
            .for_organization(&organization)
            .create(&ctx.db)
            .await
            .expect("project");
        let shot = shot()
            .for_project(&project)
            .create(&ctx.db)
            .await
            .expect("shot");

        let in_progress = shot_version()
            .for_shot(&shot)
            .version_number(1)
            .status(shot_versions::STATUS_RENDERING)
            .adapter_key("mock")
            .create(&ctx.db)
            .await
            .expect("in-progress version");
        let res = request
            .post(&render_url(
                &project.uid.to_string(),
                &shot.uid.to_string(),
                &in_progress.uid.to_string(),
            ))
            .json(&serde_json::json!({}))
            .await;
        assert_eq!(res.status_code(), 422);
        let errors: ValidationErrors = serde_json::from_str(&res.text()).expect("error JSON");
        assert!(errors
            .errors
            .iter()
            .any(|error| error.field == "render" && error.code == "in_progress"));

        let unsupported = shot_version()
            .for_shot(&shot)
            .version_number(2)
            .adapter_key("unknown")
            .create(&ctx.db)
            .await
            .expect("unsupported version");
        let res = request
            .post(&render_url(
                &project.uid.to_string(),
                &shot.uid.to_string(),
                &unsupported.uid.to_string(),
            ))
            .json(&serde_json::json!({}))
            .await;
        assert_eq!(res.status_code(), 422);
        let errors: ValidationErrors = serde_json::from_str(&res.text()).expect("error JSON");
        assert!(errors
            .errors
            .iter()
            .any(|error| error.field == "adapter_key" && error.code == "unsupported"));

        let other_project = crate::factories::projects::project()
            .create(&ctx.db)
            .await
            .expect("other project");
        let res = request
            .get(&show_url(
                &other_project.uid.to_string(),
                &shot.uid.to_string(),
                &unsupported.uid.to_string(),
            ))
            .await;
        assert_eq!(res.status_code(), 404);

        let res = request
            .post(&render_url(
                &other_project.uid.to_string(),
                &shot.uid.to_string(),
                &unsupported.uid.to_string(),
            ))
            .json(&serde_json::json!({}))
            .await;
        assert_eq!(res.status_code(), 404);
    })
    .await;
}
