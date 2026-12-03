use fluent_templates::{ArcLoader, FluentLoader};
use loco_rs::controller::views::{engines, ViewRenderer};

/// Renders the shipped Tera view through the same view engine the app builds at
/// boot, including the i18n `t()` function the template calls and the layout
/// that owns the import map.
///
/// This covers the whole server-side rendering path end to end: registering a
/// custom function, loading templates that use it, resolving locales, and
/// resolving `{% extends %}` / `{% include %}`. The template engine validates
/// function references when templates are loaded, so a registration-ordering
/// mistake fails here rather than at runtime.
#[test]
fn renders_home_view_with_i18n() {
    let loader = std::sync::Arc::new(
        ArcLoader::builder("assets/i18n", unic_langid::langid!("en-US"))
            .shared_resources(Some(&["assets/shared.ftl".into()]))
            .customize(|bundle| bundle.set_use_isolating(false))
            .build()
            .expect("locales should load"),
    );

    let view = engines::TeraView::build_with_post_process(move |tera| {
        tera.register_function("t", FluentLoader::new(loader.clone()));
        skyfilm::initializers::view_engine::register_filters(tera);
        Ok(())
    })
    .expect("view engine should build");

    let rendered = view
        .render("home/hello.html", serde_json::json!({}))
        .expect("home view should render");

    assert!(
        rendered.contains("Hello World"),
        "expected the i18n key to resolve, got: {rendered}"
    );
    assert!(rendered.contains(r#"<script type="importmap">"#));
    assert!(rendered.contains(r#"data-controller="hello""#));
    assert!(rendered.contains(r#"data-controller="date""#));
    assert!(rendered.contains("/static/vendor/dayjs.js"));
}
