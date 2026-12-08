use serial_test::serial;
use thirtyfour::prelude::*;

use skyfilm::models::projects::{self, ProjectParams};

use crate::harness::run_test;

#[tokio::test]
#[serial]
async fn library_page_creates_and_lists_a_character() {
    Box::pin(run_test(|driver, ctx| async move {
        let project = projects::Model::create(
            &ctx.ctx.db,
            &ProjectParams {
                name: "Library Browser".to_string(),
                logline: None,
                status: None,
            },
        )
        .await
        .expect("project");

        driver
            .goto(ctx.url(&format!("/projects/{}/library", project.uid)))
            .await?;
        wait_for_testid(&driver, "library-page").await;
        wait_for_testid(&driver, "library-add")
            .await
            .click()
            .await?;

        driver
            .find(By::Css("input[name='name']"))
            .await?
            .send_keys("Red-Haired Woman")
            .await?;
        driver
            .find(By::Css("textarea[name='prompt']"))
            .await?
            .send_keys("red-haired woman in elegant attire")
            .await?;
        wait_for_testid(&driver, "library-save")
            .await
            .click()
            .await?;

        let list = wait_for_testid(&driver, "library-list").await;
        assert!(list.text().await?.contains("Red-Haired Woman"));

        driver.refresh().await?;
        let list = wait_for_testid(&driver, "library-list").await;
        assert!(list.text().await?.contains("Red-Haired Woman"));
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
