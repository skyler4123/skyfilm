use axum::extract::{FromRef, FromRequestParts};
use axum::http::request::Parts;
use loco_rs::app::AppContext;
use loco_rs::controller::extractor::auth::{extract_jwt_from_request_parts, JWT};
use loco_rs::{Error, Result};

/// A JWT when the request has one, `None` otherwise.
///
/// Use this only on a public HTML shell whose JSON branch enforces auth. A
/// mutation or a data response must use [`auth::JWT`] or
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
