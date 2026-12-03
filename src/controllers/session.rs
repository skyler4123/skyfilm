use loco_rs::prelude::*;
use serde::Deserialize;

use crate::controllers::{auth::AUTH_COOKIE_NAME, extractors::OptionalJWT};

#[derive(Debug, Deserialize)]
pub struct LoginQuery {
    pub return_to: Option<String>,
}

/// A browser-only sign-in page. This is intentionally a normal Tera page, not
/// a Shell-First page: it has no page data to fetch.
#[debug_handler]
async fn login_page(
    OptionalJWT(auth): OptionalJWT,
    Query(query): Query<LoginQuery>,
    State(_ctx): State<AppContext>,
    ViewEngine(v): ViewEngine<TeraView>,
) -> Result<Response> {
    if auth.is_some() {
        return format::redirect("/projects");
    }

    let return_to = safe_return_to(query.return_to.as_deref());

    format::render().view(
        &v,
        "auth/login.html",
        data!({
            "locale": "en-US",
            "return_to": return_to,
        }),
    )
}

/// Clears the browser JWT cookie. The client redirects to `/login`.
#[debug_handler]
async fn logout(State(ctx): State<AppContext>) -> Result<Response> {
    let mut cookie = cookie::Cookie::build((AUTH_COOKIE_NAME, ""))
        .path("/")
        .http_only(true)
        .same_site(cookie::SameSite::Lax)
        .secure(ctx.config.server.host.starts_with("https://"))
        .build();
    cookie.make_removal();

    format::render()
        .cookies(&[cookie])?
        .json(serde_json::json!({ "message": "session-signed-out" }))
}

/// Only same-site paths may be used as a post-login destination.
fn safe_return_to(return_to: Option<&str>) -> String {
    return_to
        .filter(|path| path.starts_with('/') && !path.starts_with("//") && !path.contains('\\'))
        .unwrap_or("/projects")
        .to_string()
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/login", get(login_page))
        .add("/logout", post(logout))
}
