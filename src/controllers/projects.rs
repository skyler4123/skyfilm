use loco_rs::prelude::*;

use crate::controllers::extractors::OptionalJWT;
use crate::dtos::projects::{
    FieldError, MessageResponse, Pagination, ProjectEnvelope, ProjectMutationResponse,
    ProjectSummary, ProjectsResponse, ValidationErrors,
};
use crate::models::{
    projects::{self, ProjectParams},
    users,
};

/// The Shell-First projects page.
///
/// HTML gets the shell only; JSON gets the records. The shell is public, but
/// the JSON branch is the authorization boundary: no valid JWT means 401 and
/// the page controller renders a sign-in prompt.
#[debug_handler]
async fn index(
    Format(respond_to): Format,
    OptionalJWT(auth): OptionalJWT,
    ViewEngine(v): ViewEngine<TeraView>,
    Query(pagination): Query<query::PaginationQuery>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let json_data = if matches!(&respond_to, RespondTo::Json) {
        let Some(auth) = auth else {
            return unauthorized("sign_in_required");
        };
        let Ok(user) = users::Model::find_by_pid(&ctx.db, &auth.claims.pid).await else {
            return unauthorized("sign_in_required");
        };
        let page = projects::Model::list_for_user(&ctx.db, &user, &pagination).await?;

        Some(ProjectsResponse {
            projects: page.page.iter().map(ProjectSummary::from).collect(),
            pagination: Pagination::from(page.meta),
        })
    } else {
        None
    };

    format::respond_to(&respond_to)
        .html(|| {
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
        })
        .json(|| json_data.map_or_else(|| unauthorized("sign_in_required"), format::json))
        .render()
}

#[debug_handler]
async fn show(
    auth: auth::JWTWithUser<users::Model>,
    Path(uid): Path<Uuid>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    match projects::Model::find_for_user(&ctx.db, uid, &auth.user).await {
        Ok(project) => format::json(ProjectEnvelope {
            project: ProjectSummary::from(&project),
        }),
        Err(error) => error_response(error),
    }
}

#[debug_handler]
async fn create(
    auth: auth::JWTWithUser<users::Model>,
    State(ctx): State<AppContext>,
    Json(params): Json<ProjectParams>,
) -> Result<Response> {
    match projects::Model::create_for_user(&ctx.db, &auth.user, &params).await {
        Ok(project) => format::render().status(201).json(ProjectMutationResponse {
            message: "projects-toast-created".to_string(),
            project: ProjectSummary::from(&project),
        }),
        Err(error) => error_response(error),
    }
}

#[debug_handler]
async fn update(
    auth: auth::JWTWithUser<users::Model>,
    Path(uid): Path<Uuid>,
    State(ctx): State<AppContext>,
    Json(params): Json<ProjectParams>,
) -> Result<Response> {
    match projects::Model::update_for_user(&ctx.db, uid, &auth.user, &params).await {
        Ok(project) => format::json(ProjectMutationResponse {
            message: "projects-toast-updated".to_string(),
            project: ProjectSummary::from(&project),
        }),
        Err(error) => error_response(error),
    }
}

#[debug_handler]
async fn destroy(
    auth: auth::JWTWithUser<users::Model>,
    Path(uid): Path<Uuid>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    match projects::Model::delete_for_user(&ctx.db, uid, &auth.user).await {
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
