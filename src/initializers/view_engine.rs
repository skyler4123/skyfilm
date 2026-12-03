use async_trait::async_trait;
use axum::{Extension, Router as AxumRouter};
use fluent_templates::{ArcLoader, FluentLoader};
use loco_rs::{
    app::{AppContext, Initializer},
    controller::views::{engines, ViewEngine},
    Error, Result,
};
use tera::{Error as TeraError, Kwargs, State, TeraResult, Value};
use tracing::info;

/// Tera 2 removed the `json_encode` filter. The client i18n dictionary needs
/// JSON-safe translated strings, so restore the old behavior here.
fn json_encode(value: &Value, _: Kwargs, _: &State<'_>) -> TeraResult<Value> {
    let encoded =
        serde_json::to_string(value).map_err(|error| TeraError::message(error.to_string()))?;
    Ok(Value::from(encoded))
}

/// Register the template filters added by Skyfilm. Keep test engines using the
/// same registration so a new filter cannot break the standalone view tests.
pub fn register_filters(tera: &mut tera::Tera) {
    tera.register_filter("json_encode", json_encode);
}

const I18N_DIR: &str = "assets/i18n";
// NOTE: must live OUTSIDE `I18N_DIR` so the locale scan doesn't also pick it up;
// otherwise the shared resource is registered twice and bundle building fails
// ("Failed to add FTL resources to the bundle"). See loco-rs/loco#1749.
const I18N_SHARED: &str = "assets/shared.ftl";
#[allow(clippy::module_name_repetitions)]
pub struct ViewEngineInitializer;

#[async_trait]
impl Initializer for ViewEngineInitializer {
    fn name(&self) -> String {
        "view-engine".to_string()
    }

    async fn after_routes(&self, router: AxumRouter, _ctx: &AppContext) -> Result<AxumRouter> {
        let tera_engine = if std::path::Path::new(I18N_DIR).exists() {
            let arc = std::sync::Arc::new(
                ArcLoader::builder(&I18N_DIR, unic_langid::langid!("en-US"))
                    .shared_resources(Some(&[I18N_SHARED.into()]))
                    .customize(|bundle| bundle.set_use_isolating(false))
                    .build()
                    .map_err(|e| Error::string(&e.to_string()))?,
            );
            info!("locales loaded");

            engines::TeraView::build_with_post_process(move |tera| {
                tera.register_function("t", FluentLoader::new(arc.clone()));
                register_filters(tera);
                Ok(())
            })?
        } else {
            engines::TeraView::build()?
        };

        Ok(router.layer(Extension(ViewEngine::from(tera_engine))))
    }
}
