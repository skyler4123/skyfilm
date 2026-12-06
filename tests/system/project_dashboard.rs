use serial_test::serial;
use thirtyfour::prelude::*;

use crate::harness::run_test;

#[tokio::test]
#[serial]
async fn project_dashboard_creates_scene_renders_and_persists_outputs() {
    Box::pin(run_test(|driver, ctx| async move {
        driver.goto(ctx.url("/projects")).await?;
        wait_for_testid(&driver, "projects-empty").await;

        create_project(&driver, "Dashboard Apollo").await?;
        wait_for_testid(&driver, "project-open")
            .await
            .click()
            .await?;

        wait_for_testid(&driver, "project-name").await;
        assert!(driver.current_url().await?.as_str().contains("/projects/"));

        wait_for_testid(&driver, "scenes-empty").await;
        wait_for_testid(&driver, "scene-slugline")
            .await
            .send_keys("INT. MISSION CONTROL - NIGHT")
            .await?;
        wait_for_testid(&driver, "scene-summary")
            .await
            .send_keys("The launch window opens.")
            .await?;
        wait_for_testid(&driver, "scene-create")
            .await
            .click()
            .await?;

        wait_for_testid(&driver, "project-scene").await;
        assert!(wait_for_testid(&driver, "shot-card")
            .await
            .text()
            .await?
            .contains("SH-001"));

        let prompt = wait_for_testid(&driver, "version-prompt").await;
        prompt.send_keys("Slow push in on the console.").await?;
        wait_for_testid(&driver, "version-save")
            .await
            .click()
            .await?;

        let prompt = wait_for_testid(&driver, "version-prompt").await;
        assert_eq!(
            prompt.prop("value").await?.unwrap_or_default(),
            "Slow push in on the console."
        );
        let renderer = wait_for_testid(&driver, "version-renderer").await;
        assert!(renderer.text().await?.contains("Mock"));

        wait_for_testid(&driver, "version-render")
            .await
            .click()
            .await?;

        let outputs = wait_for_testid(&driver, "version-outputs").await;
        assert!(outputs.text().await?.contains("SH-001-v1-primary.mp4"));
        assert_eq!(
            driver.query(By::Css("video")).nowait().any().await?.len(),
            1
        );
        assert_eq!(
            driver.query(By::Css("audio")).nowait().any().await?.len(),
            1
        );
        assert!(
            !driver
                .query(By::Css("img[src*='/files/']"))
                .nowait()
                .any()
                .await?
                .is_empty(),
            "the preview image should point at the stored file"
        );

        driver.refresh().await?;
        wait_for_testid(&driver, "version-outputs").await;
        assert!(wait_for_testid(&driver, "project-name")
            .await
            .text()
            .await?
            .contains("Dashboard Apollo"));

        Ok(())
    }))
    .await;
}

async fn create_project(driver: &WebDriver, name: &str) -> WebDriverResult<()> {
    let new_button = wait_for_testid(driver, "projects-new").await;
    new_button.wait_until().enabled().await?;
    new_button.click().await?;

    wait_for_testid(driver, "project-dialog").await;
    wait_for_testid(driver, "project-name")
        .await
        .send_keys(name)
        .await?;
    wait_for_testid(driver, "project-logline")
        .await
        .send_keys("A dashboard browser test.")
        .await?;
    wait_for_testid(driver, "project-save")
        .await
        .click()
        .await?;

    Ok(())
}

async fn wait_for_testid(driver: &WebDriver, testid: &str) -> WebElement {
    for _ in 0..100 {
        if let Ok(element) = driver.query(By::Testid(testid)).nowait().single().await {
            if element.is_displayed().await.unwrap_or(false) {
                return element;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("timed out waiting for data-testid={testid}");
}
