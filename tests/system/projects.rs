use serial_test::serial;
use skyfilm::models::users::{self, RegisterParams};
use thirtyfour::prelude::*;

use crate::harness::run_test;

const EMAIL: &str = "e2e-projects@example.com";
const PASSWORD: &str = "password123";
const XSS_NAME: &str = r#"<img src=x onerror="window.__xss=1">"#;

#[tokio::test]
#[serial]
async fn projects_page_handles_auth_crud_escaping_and_sign_out() {
    Box::pin(run_test(|driver, ctx| async move {
        users::Model::create_with_password(
            &ctx.ctx.db,
            &RegisterParams {
                name: "E2E Director".to_string(),
                email: EMAIL.to_string(),
                password: PASSWORD.to_string(),
            },
        )
        .await
        .expect("the test user should be created");

        driver.goto(ctx.url("/projects")).await?;
        wait_for_testid(&driver, "projects-sign-in").await;
        wait_for_testid(&driver, "projects-sign-in-link")
            .await
            .click()
            .await?;

        wait_for_testid(&driver, "login-email")
            .await
            .send_keys(EMAIL)
            .await?;
        wait_for_testid(&driver, "login-password")
            .await
            .send_keys(PASSWORD)
            .await?;
        wait_for_css(&driver, "[data-auth--login-ready='true']").await;
        wait_for_testid(&driver, "login-submit")
            .await
            .click()
            .await?;
        wait_for_testid(&driver, "projects-empty").await;
        wait_for_testid(&driver, "projects-empty-create")
            .await
            .click()
            .await?;

        wait_for_testid(&driver, "project-dialog").await;
        wait_for_testid(&driver, "project-name")
            .await
            .send_keys(XSS_NAME)
            .await?;
        wait_for_testid(&driver, "project-logline")
            .await
            .send_keys("Escaping test.")
            .await?;
        wait_for_testid(&driver, "project-save")
            .await
            .click()
            .await?;

        wait_for_row_text(&driver, "<img src=x").await;
        let row = wait_for_testid(&driver, "project-row").await;
        assert!(
            row.text().await?.contains(XSS_NAME),
            "the escaped project name should be visible as text"
        );
        let injected = driver.query(By::Css("img[src='x']")).nowait().any().await?;
        assert!(injected.is_empty(), "project names must not inject HTML");
        let xss = driver
            .execute("return window.__xss", Vec::<serde_json::Value>::new())
            .await?;
        assert_eq!(xss.json(), &serde_json::Value::Null);

        wait_for_testid(&driver, "project-edit")
            .await
            .click()
            .await?;
        wait_for_testid(&driver, "project-dialog").await;
        let name_input = wait_for_testid(&driver, "project-name").await;
        let current_name = name_input.prop("value").await?.unwrap_or_default();
        assert_eq!(
            current_name, XSS_NAME,
            "the edit form should load the record"
        );
        name_input.clear().await?;
        name_input.send_keys("Apollo").await?;
        wait_for_testid(&driver, "project-save")
            .await
            .click()
            .await?;

        wait_for_row_text(&driver, "Apollo").await;
        assert!(wait_for_testid(&driver, "project-row")
            .await
            .text()
            .await?
            .contains("Apollo"));

        wait_for_testid(&driver, "project-delete")
            .await
            .click()
            .await?;
        wait_for_testid(&driver, "project-delete-dialog").await;
        assert!(wait_for_testid(&driver, "project-delete-dialog")
            .await
            .text()
            .await?
            .contains("Apollo"));
        wait_for_testid(&driver, "project-delete-confirm")
            .await
            .click()
            .await?;

        wait_for_testid(&driver, "projects-empty").await;

        wait_for_testid(&driver, "sign-out").await.click().await?;
        wait_for_testid(&driver, "login-email").await;

        driver.goto(ctx.url("/projects")).await?;
        wait_for_testid(&driver, "projects-sign-in").await;

        Ok(())
    }))
    .await;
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

async fn wait_for_css(driver: &WebDriver, selector: &str) {
    for _ in 0..100 {
        if let Ok(element) = driver.query(By::Css(selector)).nowait().single().await {
            if element.is_displayed().await.unwrap_or(false) {
                return;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("timed out waiting for CSS selector {selector}");
}

async fn wait_for_row_text(driver: &WebDriver, text: &str) {
    for _ in 0..100 {
        let rows = driver
            .query(By::Testid("project-row"))
            .nowait()
            .any()
            .await
            .unwrap_or_default();
        for row in rows {
            if row.text().await.unwrap_or_default().contains(text) {
                return;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("timed out waiting for a project row containing {text}");
}
