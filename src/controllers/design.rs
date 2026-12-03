use loco_rs::prelude::*;

/// Serves the internal design kitchen sink at `/design`.
///
/// This is a living catalog of the canonical snippets in `DESIGN.md`. New pages
/// copy from it; new repeated patterns are added here first.
#[debug_handler]
async fn kitchen_sink(ViewEngine(v): ViewEngine<TeraView>) -> Result<Response> {
    format::render().view(&v, "design/kitchen_sink.html", data!({}))
}

pub fn routes() -> Routes {
    Routes::new().add("/design", get(kitchen_sink))
}
