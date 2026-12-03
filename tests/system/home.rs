use serial_test::serial;
use thirtyfour::prelude::*;

use crate::harness::run_test;

/// Opening the server root lands directly on the projects page.
#[tokio::test]
#[serial]
async fn root_opens_projects_page() {
    run_test(|driver, ctx| async move {
        driver.goto(ctx.url("/")).await?;

        assert_eq!(driver.title().await?, "Skyfilm");

        let heading = driver
            .query(By::Css("h1"))
            .desc("projects page heading")
            .single()
            .await?;
        assert_eq!(heading.text().await?, "Projects");

        let page = driver
            .query(By::Testid("projects-page"))
            .desc("projects page controller root")
            .single()
            .await?;
        assert!(page.is_displayed().await?);

        let stimulus = driver
            .execute(
                "return Boolean(window.Stimulus)",
                Vec::<serde_json::Value>::new(),
            )
            .await?;
        assert_eq!(
            stimulus.json().as_bool(),
            Some(true),
            "application.js should start Stimulus"
        );

        Ok(())
    })
    .await;
}

/// The floating theme toggle flips the document class, stores the choice, and
/// restores it across a reload.
#[tokio::test]
#[serial]
async fn theme_toggle_switches_and_persists() {
    run_test(|driver, ctx| async move {
        driver.goto(ctx.url("/projects")).await?;

        let button = driver
            .query(By::Testid("theme-toggle"))
            .desc("theme toggle button")
            .single()
            .await?;
        button.wait_until().clickable().await?;
        button
            .wait_until()
            .has_attribute("data-darkmode-ready", "true")
            .await?;

        let before = current_theme(&driver).await?;
        let before_background = body_background(&driver).await?;

        button.click().await?;

        let after = current_theme(&driver).await?;
        assert_ne!(before, after, "clicking the toggle should switch the theme");

        let after_background = body_background(&driver).await?;
        assert_ne!(
            before_background, after_background,
            "the semantic tokens should repaint the page when the theme changes"
        );

        let stored = stored_theme(&driver).await?;
        assert_eq!(
            stored.as_deref(),
            Some(if after { "dark" } else { "light" }),
            "the toggle should persist the chosen theme"
        );

        driver.refresh().await?;

        let persisted = current_theme(&driver).await?;
        assert_eq!(
            persisted, after,
            "the pre-paint script should restore the saved theme after a reload"
        );

        Ok(())
    })
    .await;
}

async fn current_theme(driver: &WebDriver) -> WebDriverResult<bool> {
    let result = driver
        .execute(
            "return document.documentElement.classList.contains('dark')",
            Vec::<serde_json::Value>::new(),
        )
        .await?;

    Ok(result.json().as_bool().unwrap_or_default())
}

async fn body_background(driver: &WebDriver) -> WebDriverResult<String> {
    let result = driver
        .execute(
            "return getComputedStyle(document.body).backgroundColor",
            Vec::<serde_json::Value>::new(),
        )
        .await?;

    Ok(result.json().as_str().unwrap_or_default().to_owned())
}

async fn stored_theme(driver: &WebDriver) -> WebDriverResult<Option<String>> {
    let result = driver
        .execute(
            "return localStorage.getItem('skyfilm-theme')",
            Vec::<serde_json::Value>::new(),
        )
        .await?;

    Ok(result.json().as_str().map(str::to_owned))
}
