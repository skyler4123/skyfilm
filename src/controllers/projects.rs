use loco_rs::prelude::*;

use crate::controllers::errors::model_error_response;
use crate::controllers::extractors::LocalUser;
use crate::dtos::common::MessageResponse;
use crate::dtos::projects::{
    Pagination, ProjectEnvelope, ProjectMutationResponse, ProjectSummary, ProjectsResponse,
};
use crate::models::projects::{self, ProjectParams};

/// The Shell-First projects page.
///
/// HTML gets the shell only; JSON gets the records. The JSON branch scopes
/// every query to the resolved local user. While Skyfilm is pre-release,
/// `LocalUser` always resolves the default user created by Init; the login
/// feature is kept for future auth work but is not on the app path.
#[debug_handler]
async fn index(
    Format(respond_to): Format,
    LocalUser(user): LocalUser,
    ViewEngine(v): ViewEngine<TeraView>,
    Query(pagination): Query<query::PaginationQuery>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    if matches!(&respond_to, RespondTo::Json) {
        let page = projects::Model::list_for_user(&ctx.db, &user, &pagination).await?;

        return format::json(ProjectsResponse {
            projects: page.page.iter().map(ProjectSummary::from).collect(),
            pagination: Pagination::from(page.meta),
        });
    }

    format::render().view(
        &v,
        "projects/index.html",
        data!({
            "locale": "en-US",
            "json_url": "/projects.json",
            "member_url_template": "/projects/{uid}.json",
            "login_url": "/login?return_to=/projects",
        }),
    )
}

#[debug_handler]
async fn show(
    LocalUser(user): LocalUser,
    Path(uid): Path<Uuid>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    match projects::Model::find_for_user(&ctx.db, uid, &user).await {
        Ok(project) => format::json(ProjectEnvelope {
            project: ProjectSummary::from(&project),
        }),
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn create(
    LocalUser(user): LocalUser,
    State(ctx): State<AppContext>,
    Json(params): Json<ProjectParams>,
) -> Result<Response> {
    match projects::Model::create_for_user(&ctx.db, &user, &params).await {
        Ok(project) => format::render().status(201).json(ProjectMutationResponse {
            message: "projects-toast-created".to_string(),
            project: ProjectSummary::from(&project),
        }),
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn update(
    LocalUser(user): LocalUser,
    Path(uid): Path<Uuid>,
    State(ctx): State<AppContext>,
    Json(params): Json<ProjectParams>,
) -> Result<Response> {
    match projects::Model::update_for_user(&ctx.db, uid, &user, &params).await {
        Ok(project) => format::json(ProjectMutationResponse {
            message: "projects-toast-updated".to_string(),
            project: ProjectSummary::from(&project),
        }),
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn destroy(
    LocalUser(user): LocalUser,
    Path(uid): Path<Uuid>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    match projects::Model::delete_for_user(&ctx.db, &ctx.storage, uid, &user).await {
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
