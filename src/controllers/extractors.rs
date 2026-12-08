use axum::extract::FromRequestParts;
use axum::http::header::ACCEPT;
use axum::http::request::Parts;
use loco_rs::{Error, Result};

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
