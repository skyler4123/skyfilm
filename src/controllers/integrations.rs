use std::time::Duration;

use loco_rs::prelude::*;

use crate::controllers::errors::model_error_response;
use crate::controllers::extractors::LocalUser;
use crate::dtos::common::MessageResponse;
use crate::dtos::integrations::{
    IntegrationHealthResponse, IntegrationMutationResponse, IntegrationSummary,
    IntegrationsResponse,
};
use crate::integrations::{provider_for, HealthStatus, IntegrationSettings};
use crate::models::integrations;

/// The Shell-First integrations page.
///
/// HTML gets only the shell; JSON gets provider metadata plus masked connection
/// state. No credential ever crosses either representation.
#[debug_handler]
async fn index(
    Format(respond_to): Format,
    LocalUser(user): LocalUser,
    ViewEngine(v): ViewEngine<TeraView>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    if matches!(&respond_to, RespondTo::Json) {
        let models = match integrations::Model::list_for_user(&ctx.db, &user).await {
            Ok(models) => models,
            Err(error) => return model_error_response(error),
        };
        return format::json(IntegrationsResponse::from_models(models));
    }

    format::render().view(
        &v,
        "integrations/index.html",
        data!({
            "locale": "en-US",
            "active_nav": "integrations",
            "json_url": "/integrations.json",
            "save_url_template": "/integrations/{provider_key}",
            "test_url_template": "/integrations/{provider_key}/test",
            "login_url": "/login?return_to=/integrations",
        }),
    )
}

/// Create or update one provider connection.
#[debug_handler]
async fn save(
    LocalUser(user): LocalUser,
    Path(provider_key): Path<String>,
    State(ctx): State<AppContext>,
    Json(params): Json<integrations::IntegrationParams>,
) -> Result<Response> {
    let model =
        match integrations::Model::save_for_user(&ctx.db, &user, &provider_key, &params).await {
            Ok(model) => model,
            Err(error) => return model_error_response(error),
        };

    let Some(provider) = provider_for(&provider_key) else {
        return model_error_response(ModelError::EntityNotFound);
    };

    format::json(IntegrationMutationResponse {
        message: "integrations-toast-saved".to_string(),
        integration: IntegrationSummary::from_model(&model, provider.as_ref()),
    })
}

/// Test the saved connection and persist the health result.
///
/// A rejected key or unreachable endpoint is a successful HTTP request: the
/// response carries the failed health state so the page can render it without
/// treating the user as unauthenticated.
#[debug_handler]
async fn test_connection(
    LocalUser(user): LocalUser,
    Path(provider_key): Path<String>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let model = match integrations::Model::find_for_user(&ctx.db, &user, &provider_key).await {
        Ok(model) => model,
        Err(error) => return model_error_response(error),
    };
    let Some(provider) = provider_for(&provider_key) else {
        return model_error_response(ModelError::EntityNotFound);
    };
    let settings = IntegrationSettings::from_context(&ctx)?;
    let connection = model.connection(provider.as_ref());
    let report = provider
        .test_connection(
            Duration::from_millis(settings.request_timeout_ms),
            &connection,
        )
        .await?;
    let saved = model.record_health(&ctx.db, &report).await?;
    let message = if report.status == HealthStatus::Ok {
        "integrations-toast-test-ok"
    } else {
        "integrations-toast-test-failed"
    };

    format::json(IntegrationHealthResponse {
        message: message.to_string(),
        integration: IntegrationSummary::from_model(&saved, provider.as_ref()),
    })
}

/// Remove one provider connection.
#[debug_handler]
async fn destroy(
    LocalUser(user): LocalUser,
    Path(provider_key): Path<String>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    match integrations::Model::delete_for_user(&ctx.db, &user, &provider_key).await {
        Ok(()) => format::json(MessageResponse {
            message: "integrations-toast-removed".to_string(),
        }),
        Err(error) => model_error_response(error),
    }
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/integrations", get(index))
        .add("/integrations/{provider_key}", put(save).delete(destroy))
        .add("/integrations/{provider_key}/test", post(test_connection))
}
