use sea_orm::{ActiveModelTrait, ActiveValue, EntityTrait, IntoActiveModel};
use serial_test::serial;
use skyfilm::models::{projects, scenes, shot_versions};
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

#[tokio::test]
#[serial]
async fn project_dashboard_polls_an_active_render_in_place() {
    Box::pin(run_test(|driver, ctx| async move {
        let db = &ctx.ctx.db;
        let project = projects::Model::create(
            db,
            &projects::ProjectParams {
                name: "Polling Apollo".to_string(),
                logline: None,
                status: None,
            },
        )
        .await
        .expect("project");

        let (_, shot, version) = scenes::Model::create_with_shot_and_version(
            db,
            &project,
            &scenes::SceneParams {
                slugline: "INT. POLLING BAY - DAY".to_string(),
                summary: None,
            },
        )
        .await
        .expect("scene");

        // A second, pending version keeps an editable prompt on the page while
        // the first one renders.
        shot.create_next_version(db).await.expect("next version");

        let mut active = version.clone().into_active_model();
        active.status = ActiveValue::Set(shot_versions::STATUS_RENDERING.to_string());
        active.progress = ActiveValue::Set(25);
        active.external_job_id = ActiveValue::Set(Some("test-render".to_string()));
        active.update(db).await.expect("rendering version");

        driver
            .goto(ctx.url(&format!("/projects/{}", project.uid)))
            .await?;

        wait_for_testid(&driver, "render-activity").await;

        let status_selector = format!("#version-{} [data-testid='version-status']", version.uid);
        let progress_selector =
            format!("#version-{} [data-testid='version-progress']", version.uid);
        assert!(wait_for_css(&driver, &status_selector)
            .await
            .text()
            .await?
            .contains("Rendering"));
        wait_for_css(&driver, &progress_selector).await;

        // An unsaved edit in another version must survive the status update.
        wait_for_testid(&driver, "version-prompt")
            .await
            .send_keys("Unsaved next take")
            .await?;

        let mut completed = shot_versions::Entity::find_by_id(version.id)
            .one(db)
            .await
            .expect("reload version")
            .expect("version exists")
            .into_active_model();
        completed.status = ActiveValue::Set(shot_versions::STATUS_COMPLETED.to_string());
        completed.progress = ActiveValue::Set(100);
        completed.update(db).await.expect("completed version");

        // The page polls on its own; no refresh or navigation is issued here.
        assert!(wait_for_css_text(&driver, &status_selector, "Completed")
            .await
            .text()
            .await?
            .contains("Completed"));

        let prompt = wait_for_testid(&driver, "version-prompt").await;
        assert_eq!(
            prompt.prop("value").await?.unwrap_or_default(),
            "Unsaved next take",
            "polling must not re-render other version forms"
        );

        let activity = driver
            .query(By::Testid("render-activity"))
            .nowait()
            .single()
            .await?;
        assert!(
            !activity.is_displayed().await?,
            "the activity banner should disappear when no render is active"
        );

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

async fn wait_for_css(driver: &WebDriver, selector: &str) -> WebElement {
    for _ in 0..100 {
        if let Ok(element) = driver.query(By::Css(selector)).nowait().single().await {
            if element.is_displayed().await.unwrap_or(false) {
                return element;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("timed out waiting for CSS selector {selector}");
}

async fn wait_for_css_text(driver: &WebDriver, selector: &str, text: &str) -> WebElement {
    for _ in 0..100 {
        if let Ok(element) = driver.query(By::Css(selector)).nowait().single().await {
            if element.is_displayed().await.unwrap_or(false)
                && element.text().await.unwrap_or_default().contains(text)
            {
                return element;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("timed out waiting for {selector} to contain {text}");
}
