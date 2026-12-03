use loco_rs::prelude::*;

/// Sends the root URL straight into the app.
///
/// Skyfilm is local-first and has no sign-in gate in the current stage, so the
/// server root lands on the projects page instead of the starter home view.
async fn index() -> Result<Response> {
    format::redirect("/projects")
}

pub fn routes() -> Routes {
    Routes::new().add("/", get(index))
}
