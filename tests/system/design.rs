use serial_test::serial;
use thirtyfour::prelude::*;

use crate::harness::run_test;

/// The kitchen sink is reachable, uses the canonical controls, and repaints
/// with the semantic tokens when the theme changes.
#[tokio::test]
#[serial]
async fn design_kitchen_sink_renders_and_repaints() {
    Box::pin(run_test(|driver, ctx| async move {
        driver.goto(ctx.url("/design")).await?;

        let heading = driver
            .query(By::Css("h1"))
            .desc("kitchen sink heading")
            .single()
            .await?;
        assert_eq!(heading.text().await?, "Design kitchen sink");

        let primary = driver
            .query(By::Testid("kitchen-sink-primary"))
            .desc("canonical primary button")
            .single()
            .await?;
        primary.wait_until().displayed().await?;
        assert_eq!(
            primary.css_value("cursor").await?,
            "pointer",
            "canonical buttons must use cursor-pointer"
        );

        let empty = driver
            .query(By::Testid("kitchen-sink-empty"))
            .desc("canonical empty state")
            .single()
            .await?;
        empty.wait_until().displayed().await?;
        assert!(
            empty.text().await?.contains("No shots yet"),
            "the empty state should render its message"
        );

        let card = driver
            .query(By::Testid("kitchen-sink-card"))
            .desc("semantic card")
            .single()
            .await?;
        let before = card.css_value("background-color").await?;

        let toggle = driver
            .query(By::Testid("theme-toggle"))
            .desc("theme toggle")
            .single()
            .await?;
        toggle
            .wait_until()
            .has_attribute("data-darkmode-ready", "true")
            .await?;
        toggle.click().await?;

        let after = card.css_value("background-color").await?;
        assert_ne!(
            before, after,
            "semantic card colors should repaint when the theme changes"
        );

        Ok(())
    }))
    .await;
}
