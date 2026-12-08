use loco_rs::prelude::*;
use serde::Deserialize;

use crate::controllers::errors::model_error_response;
use crate::dtos::common::MessageResponse;
use crate::dtos::projects::{
    Pagination, ProjectCounts, ProjectEnvelope, ProjectListItem, ProjectMutationResponse,
    ProjectSummary, ProjectsResponse,
};
use crate::models::projects::{self, ProjectParams};

/// The Shell-First projects page.
///
/// HTML gets the shell only; JSON gets the records. Skyfilm is a local
/// single-user app, so every request sees every project.
#[debug_handler]
async fn index(
    Format(respond_to): Format,
    ViewEngine(v): ViewEngine<TeraView>,
    Query(list_query): Query<projects::ProjectsListQuery>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    if matches!(&respond_to, RespondTo::Json) {
        let result = match projects::Model::list(&ctx.db, &list_query).await {
            Ok(result) => result,
            Err(error) => return model_error_response(error),
        };

        return format::json(ProjectsResponse {
            projects: result.items.iter().map(ProjectListItem::from).collect(),
            pagination: Pagination::from(result.meta),
            counts: ProjectCounts::from(result.counts),
        });
    }

    format::render().view(
        &v,
        "projects/index.html",
        data!({
            "locale": "en-US",
            "active_nav": "projects",
            "json_url": "/projects.json",
            "member_url_template": "/projects/{uid}.json",
            "assets_url_template": "/projects/{uid}/assets",
        }),
    )
}

/// Query parameters used only by the project dashboard shell.
#[derive(Debug, Default, Deserialize)]
struct ProjectPageQuery {
    /// Present when a form action redirected back after a validation error.
    error: Option<String>,
}

/// The Shell-First project dashboard.
///
/// The HTML branch loads no records. The Stimulus page controller fetches the
/// same route as JSON and composes the scene/shot/version content. Form actions
/// are plain browser posts that redirect here, so the page always comes back
/// through this shell and its JSON contract.
#[debug_handler]
async fn show(
    Format(respond_to): Format,
    Path(uid): Path<Uuid>,
    Query(page_query): Query<ProjectPageQuery>,
    ViewEngine(v): ViewEngine<TeraView>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    if matches!(&respond_to, RespondTo::Json) {
        let project = match projects::Model::find_by_uid(&ctx.db, uid).await {
            Ok(project) => project,
            Err(error) => return model_error_response(error),
        };
        let dashboard = match project.dashboard(&ctx.db).await {
            Ok(dashboard) => dashboard,
            Err(error) => return Err(error.into()),
        };
        let renderer_keys = crate::render::supported_keys()
            .iter()
            .map(|key| (*key).to_string())
            .collect();

        return format::json(ProjectEnvelope::from_dashboard(&dashboard, renderer_keys));
    }

    format::render().view(
        &v,
        "projects/show.html",
        data!({
            "locale": "en-US",
            "active_nav": "projects",
            "json_url_template": "/projects/{uid}.json",
            "scene_url_template": "/projects/{uid}/scenes",
            "version_create_url_template": "/projects/{uid}/shots/{shot_uid}/versions",
            "version_url_template": "/projects/{uid}/shots/{shot_uid}/versions/{version_uid}",
            "version_render_url_template": "/projects/{uid}/shots/{shot_uid}/versions/{version_uid}/render",
            "assets_url_template": "/projects/{uid}/assets",
            "show_error": page_query.error.is_some(),
        }),
    )
}

#[debug_handler]
async fn create(
    State(ctx): State<AppContext>,
    Json(params): Json<ProjectParams>,
) -> Result<Response> {
    match projects::Model::create(&ctx.db, &params).await {
        Ok(project) => format::render().status(201).json(ProjectMutationResponse {
            message: "projects-toast-created".to_string(),
            project: ProjectSummary::from(&project),
        }),
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn update(
    Path(uid): Path<Uuid>,
    State(ctx): State<AppContext>,
    Json(params): Json<ProjectParams>,
) -> Result<Response> {
    match projects::Model::update(&ctx.db, uid, &params).await {
        Ok(project) => format::json(ProjectMutationResponse {
            message: "projects-toast-updated".to_string(),
            project: ProjectSummary::from(&project),
        }),
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn destroy(Path(uid): Path<Uuid>, State(ctx): State<AppContext>) -> Result<Response> {
    match projects::Model::delete(&ctx.db, &ctx.storage, uid).await {
        Ok(()) => format::json(MessageResponse {
            message: "projects-toast-deleted".to_string(),
        }),
        Err(error) => model_error_response(error),
    }
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/projects", get(index).post(create))
        .add("/projects/{uid}", get(show).patch(update).delete(destroy))
}
