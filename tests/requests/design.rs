use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;

/// The internal design catalog is wired into the router and renders through
/// Tera with the canonical semantic snippets.
#[tokio::test]
#[serial]
async fn can_get_design_kitchen_sink() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/design").await;

        assert_eq!(res.status_code(), 200);
        let text = res.text();
        assert!(
            text.contains("Design kitchen sink"),
            "expected the rendered catalog, got: {text}"
        );
        assert!(text.contains(r#"data-testid="kitchen-sink""#));
        assert!(text.contains(r#"data-testid="kitchen-sink-primary""#));
        assert!(text.contains(r#"data-testid="kitchen-sink-empty""#));
        assert!(
            text.contains("bg-primary"),
            "the catalog should render semantic utilities"
        );
        assert!(
            !text.contains("bg-white"),
            "the catalog must not use raw palette classes"
        );
    })
    .await;
}
