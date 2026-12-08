use serial_test::serial;
use thirtyfour::prelude::*;

use skyfilm::models::projects::{self, ProjectParams};
use skyfilm::models::scenes::{self, SceneParams};

use crate::harness::run_test;

#[tokio::test]
#[serial]
async fn scene_version_page_edits_the_shared_prompt() {
    Box::pin(run_test(|driver, ctx| async move {
        let project = projects::Model::create(
            &ctx.ctx.db,
            &ProjectParams {
                name: "Scene Pool Browser".to_string(),
                logline: None,
                status: None,
            },
        )
        .await
        .expect("project");
        let (scene, _shot, _version) = scenes::Model::create_with_shot_and_version(
            &ctx.ctx.db,
            &project,
            &SceneParams {
                slugline: "INT. FOREST - DAY".to_string(),
                summary: Some("A scene pool test.".to_string()),
            },
        )
        .await
        .expect("scene");
        let scene_version = scene
            .latest_version(&ctx.ctx.db)
            .await
            .expect("scene version query")
            .expect("scene version");

        driver
            .goto(ctx.url(&format!(
                "/projects/{}/scenes/{}/versions/{}",
                project.uid, scene.uid, scene_version.uid
            )))
            .await?;
        wait_for_testid(&driver, "scene-version-page").await;
        wait_for_testid(&driver, "scene-version-form").await;
        assert!(wait_for_testid(&driver, "scene-pool-characters")
            .await
            .text()
            .await?
            .contains("Characters"));

        let prompt = wait_for_testid(&driver, "scene-version-shared-prompt").await;
        prompt.clear().await?;
        prompt.send_keys("muted green forest").await?;
        wait_for_testid(&driver, "scene-version-save")
            .await
            .click()
            .await?;
        wait_for_testid(&driver, "toast").await;
        driver.refresh().await?;

        let prompt = wait_for_testid(&driver, "scene-version-shared-prompt").await;
        assert_eq!(
            prompt.prop("value").await?.unwrap_or_default(),
            "muted green forest"
        );
        Ok(())
    }))
    .await;
}

async fn wait_for_testid(driver: &WebDriver, testid: &str) -> WebElement {
    for _ in 0..100 {
        if let Ok(element) = driver.query(By::Testid(testid)).nowait().single().await {
            return element;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("timed out waiting for data-testid={testid}");
}
