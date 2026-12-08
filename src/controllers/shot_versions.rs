use std::time::Duration;

use loco_rs::prelude::*;

use crate::controllers::errors::model_error_response;
use crate::controllers::extractors::{LocalUser, WantsHtml};
use crate::dtos::files::FolderSummary;
use crate::dtos::shot_versions::{
    RenderMutationResponse, ShotVersionEnvelope, ShotVersionOutputSummary, ShotVersionSummary,
};
use crate::models::{projects, shot_versions, shots, users};
use crate::render;

/// Create the next version of a shot from the dashboard.
#[debug_handler]
async fn create_version(
    LocalUser(user): LocalUser,
    Path((project_uid, shot_uid)): Path<(Uuid, Uuid)>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let project = projects::Model::find_for_user(&ctx.db, project_uid, &user).await?;
    let shot = shots::Model::find_in_project(&ctx.db, project.id, shot_uid).await?;
    let defaults = render::RenderSettings::from_context(&ctx)?.new_version_defaults();
    let version = shot
        .create_next_version_with_defaults(&ctx.db, &defaults)
        .await?;

    format::redirect(&format!(
        "/projects/{}#version-{}",
        project.uid, version.uid
    ))
}

/// Save a version's prompt and renderer from the dashboard.
#[debug_handler]
async fn update_version(
    LocalUser(user): LocalUser,
    Path((project_uid, shot_uid, version_uid)): Path<(Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Form(params): Form<shot_versions::ShotVersionParams>,
) -> Result<Response> {
    let (project, _shot, version) =
        match resolve(&ctx, project_uid, shot_uid, version_uid, &user).await {
            Ok(found) => found,
            Err(error) => return model_error_response(error),
        };
    let version_uid = version.uid;

    match version.update_prompt_config(&ctx.db, &params).await {
        Ok(_) => format::redirect(&format!(
            "/projects/{}#version-{}",
            project.uid, version_uid
        )),
        Err(ModelError::Validation(_)) => format::redirect(&format!(
            "/projects/{}?error=1#version-{}",
            project.uid, version_uid
        )),
        Err(error) => Err(error.into()),
    }
}

/// Queue one shot version for rendering.
///
/// JSON clients still receive `202` with the version summary. A browser form
/// redirects back to the dashboard, which refreshes itself while the worker is
/// running.
#[debug_handler]
async fn render(
    WantsHtml(wants_html): WantsHtml,
    LocalUser(user): LocalUser,
    Path((project_uid, shot_uid, version_uid)): Path<(Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let (project, shot, version) =
        match resolve(&ctx, project_uid, shot_uid, version_uid, &user).await {
            Ok(found) => found,
            Err(error) => return model_error_response(error),
        };
    let version_uid = version.uid;

    let version = match render::enqueue(&ctx, version).await {
        Ok(version) => version,
        Err(error) => {
            if wants_html {
                return match error {
                    ModelError::Validation(_) => format::redirect(&format!(
                        "/projects/{}?error=1#version-{}",
                        project.uid, version_uid
                    )),
                    error => Err(error.into()),
                };
            }
            return model_error_response(error);
        }
    };

    if wants_html {
        // The dashboard is server-rendered as a Shell-First page on reload. A
        // short wait lets a quick render finish before that reload, so the
        // artist sees its files immediately. If it times out, the page still
        // shows the in-progress version and the worker keeps running.
        let wait_ms = render::RenderSettings::from_context(&ctx)?.wait_for_terminal_ms;
        let _ = render::wait_for_terminal(&ctx, version.id, Duration::from_millis(wait_ms)).await?;
        return format::redirect(&format!(
            "/projects/{}#version-{}",
            project.uid, version.uid
        ));
    }

    match version_summary(&ctx, &version, &shot).await {
        Ok(shot_version) => format::render().status(202).json(RenderMutationResponse {
            message: "shot-versions-toast-render-queued".to_string(),
            shot_version,
        }),
        Err(error) => Err(error),
    }
}

/// Show one shot version's render state and rendered outputs.
#[debug_handler]
async fn show(
    LocalUser(user): LocalUser,
    Path((project_uid, shot_uid, version_uid)): Path<(Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let (_project, shot, version) =
        match resolve(&ctx, project_uid, shot_uid, version_uid, &user).await {
            Ok(found) => found,
            Err(error) => return model_error_response(error),
        };

    match version_summary(&ctx, &version, &shot).await {
        Ok(shot_version) => format::json(ShotVersionEnvelope { shot_version }),
        Err(error) => Err(error),
    }
}

async fn resolve(
    ctx: &AppContext,
    project_uid: Uuid,
    shot_uid: Uuid,
    version_uid: Uuid,
    user: &users::Model,
) -> ModelResult<(projects::Model, shots::Model, shot_versions::Model)> {
    let project = projects::Model::find_for_user(&ctx.db, project_uid, user).await?;
    let shot = shots::Model::find_in_project(&ctx.db, project.id, shot_uid).await?;
    let version = shot_versions::Model::find_in_shot(&ctx.db, shot.id, version_uid).await?;
    Ok((project, shot, version))
}

async fn version_summary(
    ctx: &AppContext,
    version: &shot_versions::Model,
    shot: &shots::Model,
) -> Result<ShotVersionSummary> {
    let folder = match version.folder(&ctx.db).await {
        Ok(folder) => Some(FolderSummary::from(&folder)),
        Err(ModelError::EntityNotFound) => None,
        Err(error) => return Err(error.into()),
    };

    let outputs = version.outputs(&ctx.db).await?;
    let mut summaries = Vec::with_capacity(outputs.len());
    for output in outputs {
        let file = output.file(&ctx.db).await?;
        summaries.push(ShotVersionOutputSummary::from_model(&output, file.as_ref()));
    }

    Ok(ShotVersionSummary::from_parts(
        version,
        &shot.uid.to_string(),
        &shot.code,
        folder,
        summaries,
    ))
}

pub fn routes() -> Routes {
    Routes::new()
        .add(
            "/projects/{project_uid}/shots/{shot_uid}/versions",
            post(create_version),
        )
        .add(
            "/projects/{project_uid}/shots/{shot_uid}/versions/{version_uid}",
            get(show).post(update_version),
        )
        .add(
            "/projects/{project_uid}/shots/{shot_uid}/versions/{version_uid}/render",
            post(render),
        )
}
