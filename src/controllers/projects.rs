use loco_rs::prelude::*;

use crate::controllers::extractors::LocalUser;
use crate::dtos::projects::{
    FieldError, MessageResponse, Pagination, ProjectEnvelope, ProjectMutationResponse,
    ProjectSummary, ProjectsResponse, ValidationErrors,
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
        Err(error) => error_response(error),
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
        Err(error) => error_response(error),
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
        Err(error) => error_response(error),
    }
}

#[debug_handler]
async fn destroy(
    LocalUser(user): LocalUser,
    Path(uid): Path<Uuid>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    match projects::Model::delete_for_user(&ctx.db, uid, &user).await {
        Ok(()) => format::json(MessageResponse {
            message: "projects-toast-deleted".to_string(),
        }),
        Err(error) => error_response(error),
    }
}

fn error_response(error: ModelError) -> Result<Response> {
    match error {
        ModelError::Validation(errors) => {
            let mut fields = Vec::new();
            for (field, list) in errors.errors {
                for error in list {
                    fields.push(FieldError {
                        field: field.clone(),
                        code: error.code,
                    });
                }
            }
            format::render()
                .status(422)
                .json(ValidationErrors { errors: fields })
        }
        ModelError::EntityNotFound => format::render().status(404).json(ValidationErrors {
            errors: vec![FieldError {
                field: "base".to_string(),
                code: "not_found".to_string(),
            }],
        }),
        error => Err(error.into()),
    }
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/projects", get(index).post(create))
        .add("/projects/{uid}", get(show).patch(update).delete(destroy))
}
