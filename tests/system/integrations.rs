use serial_test::serial;
use thirtyfour::prelude::*;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::harness::run_test;

const API_KEY: &str = "e2e-api-key-1234";

#[tokio::test]
#[serial]
async fn integrations_page_saves_tests_and_removes_a_connection() {
    Box::pin(run_test(|driver, ctx| async move {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/user"))
            .and(header("X-API-Key", API_KEY))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": "e2e-user",
                "status": "active"
            })))
            .mount(&server)
            .await;

        driver.goto(ctx.url("/integrations")).await?;
        wait_for_testid(&driver, "integrations-page").await;
        wait_for_testid(&driver, "integration-card-comfyui").await;

        let nav = wait_for_testid(&driver, "studio-nav-integrations").await;
        assert_eq!(nav.attr("aria-current").await?, Some("page".to_string()));

        let endpoint = wait_for_testid(&driver, "integration-endpoint-comfyui").await;
        endpoint.clear().await?;
        endpoint.send_keys(server.uri()).await?;

        let api_key = wait_for_testid(&driver, "integration-field-comfyui-api_key").await;
        api_key.send_keys(API_KEY).await?;

        wait_for_testid(&driver, "integration-save-comfyui")
            .await
            .click()
            .await?;
        wait_for_testid(&driver, "integration-key-saved-comfyui").await;
        wait_for_status(&driver, "Not tested").await;

        wait_for_testid(&driver, "integration-test-comfyui")
            .await
            .click()
            .await?;
        wait_for_status(&driver, "Connected").await;

        let html = driver
            .execute(
                "return document.body.innerHTML",
                Vec::<serde_json::Value>::new(),
            )
            .await?;
        assert!(
            !html.json().as_str().unwrap_or_default().contains(API_KEY),
            "the API key must never be written into the page"
        );

        wait_for_testid(&driver, "integration-remove-comfyui")
            .await
            .click()
            .await?;
        wait_for_testid(&driver, "integration-remove-dialog").await;
        wait_for_testid(&driver, "integration-remove-confirm")
            .await
            .click()
            .await?;
        wait_for_status(&driver, "Not configured").await;

        driver.refresh().await?;
        wait_for_status(&driver, "Not configured").await;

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

async fn wait_for_status(driver: &WebDriver, text: &str) {
    for _ in 0..100 {
        if let Ok(element) = driver
            .query(By::Testid("integration-status-comfyui"))
            .nowait()
            .single()
            .await
        {
            if element.text().await.unwrap_or_default().contains(text) {
                return;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("timed out waiting for integration status containing {text}");
}
