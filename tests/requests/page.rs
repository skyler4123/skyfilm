use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;

fn importmap_json(html: &str) -> &str {
    let marker = r#"<script type="importmap">"#;
    let start = html
        .find(marker)
        .expect("home page should include an import map")
        + marker.len();
    let end = html[start..]
        .find("</script>")
        .expect("import map should have a closing script tag")
        + start;
    &html[start..end]
}

/// The server-side rendered root page.
///
/// This asserts the whole path end to end — route, `ViewEngine` extractor,
/// Tera lookup, i18n function, layout inheritance, and the import map.
#[tokio::test]
#[serial]
async fn can_get_home_page() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/").await;

        assert_eq!(res.status_code(), 200);
        let text = res.text();
        assert!(
            text.contains("Hello World"),
            "expected the rendered view, got: {text}"
        );
        assert!(text.contains(r#"data-controller="hello""#));
        assert!(text.contains(r#"data-controller="date""#));
        assert!(text.contains("/static/javascript/application.js"));

        let importmap: serde_json::Value =
            serde_json::from_str(importmap_json(&text)).expect("import map should be valid JSON");
        assert_eq!(
            importmap["imports"]["@hotwired/stimulus"].as_str(),
            Some("/static/vendor/@hotwired--stimulus.js")
        );
        assert_eq!(
            importmap["imports"]["dayjs"].as_str(),
            Some("/static/vendor/dayjs.js")
        );
        assert_eq!(
            importmap["imports"]["controllers/"].as_str(),
            Some("/static/javascript/controllers/")
        );
        assert_eq!(
            importmap["imports"]["lib/"].as_str(),
            Some("/static/javascript/lib/")
        );
    })
    .await;
}

/// The app itself must serve the vendored modules and the application
/// controllers: import maps do not copy files, they only tell the browser
/// where to fetch them.
#[tokio::test]
#[serial]
async fn can_serve_importmap_javascript() {
    request::<App, _, _>(|request, _ctx| async move {
        for (path, needle) in [
            ("/static/vendor/@hotwired--stimulus.js", "class Application"),
            ("/static/vendor/dayjs.js", "export"),
            ("/static/javascript/application.js", "Application.start"),
            ("/static/javascript/controllers/date_controller.js", "dayjs"),
            ("/static/javascript/lib/page_controller.js", "fetchJson"),
            ("/static/javascript/lib/api.js", "fetchJson"),
        ] {
            let res = request.get(path).await;
            assert_eq!(res.status_code(), 200, "expected 200 for {path}");
            assert!(res.text().contains(needle), "expected `{needle}` in {path}");
        }
    })
    .await;
}
