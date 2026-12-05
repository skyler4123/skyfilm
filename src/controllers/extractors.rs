use axum::extract::{FromRef, FromRequestParts};
use axum::http::header::ACCEPT;
use axum::http::request::Parts;
use loco_rs::app::AppContext;
use loco_rs::controller::extractor::auth::{extract_jwt_from_request_parts, JWT};
use loco_rs::{Error, Result};

use crate::models::users;

/// A JWT when the request has one, `None` otherwise.
///
/// Use this only where an optional token is genuinely optional, such as the
/// sign-in page's "already authenticated" redirect check. App data routes use
/// [`LocalUser`] in the current local stage. When real auth returns, mutations
/// and data responses must use [`auth::JWT`] or
/// [`auth::JWTWithUser`](loco_rs::controller::extractor::auth::JWTWithUser)
/// instead, so a missing token is rejected before the handler runs.
pub struct OptionalJWT(pub Option<JWT>);

impl<S> FromRequestParts<S> for OptionalJWT
where
    AppContext: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = Error;

    #[allow(clippy::unused_async_trait_impl)]
    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self> {
        Ok(Self(extract_jwt_from_request_parts(parts, state).ok()))
    }
}

/// Whether a browser navigation asked for HTML.
///
/// [`Format`](loco_rs::controller::middleware::format::Format) reads
/// `Content-Type` before `Accept`, so a form POST
/// (`application/x-www-form-urlencoded`) is not reported as HTML even when the
/// browser sent `Accept: text/html`. Use this extractor for HTML form actions
/// that share a route with the JSON API.
pub struct WantsHtml(pub bool);

impl<S> FromRequestParts<S> for WantsHtml
where
    S: Send + Sync,
{
    type Rejection = Error;

    #[allow(clippy::unused_async_trait_impl)]
    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self> {
        let wants_html = parts
            .headers
            .get(ACCEPT)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| {
                value.split(',').any(|media_range| {
                    media_range.split(';').next().is_some_and(|media_type| {
                        media_type.trim().eq_ignore_ascii_case("text/html")
                    })
                })
            });

        Ok(Self(wants_html))
    }
}

/// The single local user every app route acts as while Skyfilm is pre-release.
///
/// Login, JWT, and the auth APIs stay in the app for future work, but they are
/// not part of the current app path: this extractor deliberately ignores any
/// token or cookie and always resolves the default user created by Init.
///
/// The rejection is an internal server error, not a 401: a missing default
/// user means Init did not run or its record was deleted, which is a server
/// misconfiguration, not an authentication failure.
pub struct LocalUser(pub users::Model);

impl<S> FromRequestParts<S> for LocalUser
where
    AppContext: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = Error;

    #[allow(clippy::unused_async_trait_impl)]
    async fn from_request_parts(_parts: &mut Parts, state: &S) -> Result<Self> {
        let ctx = AppContext::from_ref(state);
        let user = users::Model::find_by_email(&ctx.db, users::DEFAULT_EMAIL)
            .await
            .map_err(|error| {
                tracing::error!(
                    error = %error,
                    "default local user is missing; the Init initializer did not run"
                );
                Error::InternalServerError
            })?;

        Ok(Self(user))
    }
}
