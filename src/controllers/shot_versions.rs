use loco_rs::prelude::*;

use crate::controllers::errors::model_error_response;
use crate::controllers::extractors::LocalUser;
use crate::dtos::files::FolderSummary;
use crate::dtos::shot_versions::{
    RenderMutationResponse, ShotVersionEnvelope, ShotVersionOutputSummary, ShotVersionSummary,
};
use crate::models::{projects, shot_versions, shots, users};
use crate::render;

/// Queue one shot version for rendering.
#[debug_handler]
async fn render(
    LocalUser(user): LocalUser,
    Path((project_uid, shot_uid, version_uid)): Path<(Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let (shot, version) = match resolve(&ctx, project_uid, shot_uid, version_uid, &user).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };

    let version = match render::enqueue(&ctx, version).await {
        Ok(version) => version,
        Err(error) => return model_error_response(error),
    };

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
    let (shot, version) = match resolve(&ctx, project_uid, shot_uid, version_uid, &user).await {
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
) -> ModelResult<(shots::Model, shot_versions::Model)> {
    let project = projects::Model::find_for_user(&ctx.db, project_uid, user).await?;
    let shot = shots::Model::find_in_project(&ctx.db, project.id, shot_uid).await?;
    let version = shot_versions::Model::find_in_shot(&ctx.db, shot.id, version_uid).await?;
    Ok((shot, version))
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
            "/projects/{project_uid}/shots/{shot_uid}/versions/{version_uid}",
            get(show),
        )
        .add(
            "/projects/{project_uid}/shots/{shot_uid}/versions/{version_uid}/render",
            post(render),
        )
}
