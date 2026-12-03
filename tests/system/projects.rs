use serial_test::serial;
use thirtyfour::components::SelectElement;
use thirtyfour::prelude::*;

use crate::harness::run_test;

const XSS_NAME: &str = r#"<img src=x onerror="window.__xss=1">"#;

#[tokio::test]
#[serial]
async fn projects_page_works_without_login_and_handles_crud_and_escaping() {
    Box::pin(run_test(|driver, ctx| async move {
        // No login step: app routes resolve the default user from Init.
        driver.goto(ctx.url("/projects")).await?;
        wait_for_testid(&driver, "projects-empty").await;

        create_project(&driver, XSS_NAME, "Escaping test.", "draft").await?;
        wait_for_card_text(&driver, "<img src=x").await;

        let card = wait_for_testid(&driver, "project-card").await;
        assert!(
            card.text().await?.contains(XSS_NAME),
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

        wait_for_card_text(&driver, "Apollo").await;

        wait_for_testid(&driver, "project-edit")
            .await
            .click()
            .await?;
        wait_for_testid(&driver, "project-delete").await;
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

        driver.refresh().await?;
        wait_for_testid(&driver, "projects-empty").await;

        Ok(())
    }))
    .await;
}

#[tokio::test]
#[serial]
async fn projects_page_filters_searches_sorts_and_clears_filters() {
    Box::pin(run_test(|driver, ctx| async move {
        driver.goto(ctx.url("/projects")).await?;
        wait_for_testid(&driver, "projects-empty").await;

        create_project(&driver, "Apollo", "A moon mission.", "draft").await?;
        wait_for_card_text(&driver, "Apollo").await;
        create_project(&driver, "Neon Meridian", "A harbor courier.", "active").await?;
        wait_for_card_text(&driver, "Neon Meridian").await;
        create_project(
            &driver,
            "Solstice 9",
            "A conservatory's final bloom.",
            "archived",
        )
        .await?;
        wait_for_card_text(&driver, "Solstice 9").await;
        wait_for_card_count(&driver, 3).await;

        wait_for_filter_count(&driver, "all", "3").await;
        wait_for_filter_count(&driver, "draft", "1").await;
        wait_for_filter_count(&driver, "active", "1").await;
        wait_for_filter_count(&driver, "archived", "1").await;

        wait_for_testid(&driver, "projects-filter-active")
            .await
            .click()
            .await?;
        wait_for_card_count(&driver, 1).await;
        assert!(wait_for_testid(&driver, "project-card")
            .await
            .text()
            .await?
            .contains("Neon Meridian"));

        wait_for_testid(&driver, "projects-filter-all")
            .await
            .click()
            .await?;
        wait_for_card_count(&driver, 3).await;

        let search = wait_for_testid(&driver, "project-search").await;
        search.clear().await?;
        search.send_keys("neon").await?;
        wait_for_card_count(&driver, 1).await;
        assert!(wait_for_testid(&driver, "project-card")
            .await
            .text()
            .await?
            .contains("Neon Meridian"));

        search.clear().await?;
        search.send_keys("zzzz").await?;
        wait_for_testid(&driver, "projects-no-matches").await;
        wait_for_testid(&driver, "projects-clear-filters")
            .await
            .click()
            .await?;
        wait_for_card_count(&driver, 3).await;

        let sort = SelectElement::new(&wait_for_testid(&driver, "project-sort").await).await?;
        sort.select_by_value("name").await?;
        wait_for_first_card_text(&driver, "Apollo").await;

        Ok(())
    }))
    .await;
}

/// The login feature stays in the app even though it is not on the app path.
#[tokio::test]
#[serial]
async fn login_page_still_renders() {
    run_test(|driver, ctx| async move {
        driver.goto(ctx.url("/login")).await?;
        wait_for_testid(&driver, "login-email").await;
        wait_for_testid(&driver, "login-password").await;
        wait_for_testid(&driver, "login-submit").await;

        Ok(())
    })
    .await;
}

async fn create_project(
    driver: &WebDriver,
    name: &str,
    logline: &str,
    status: &str,
) -> WebDriverResult<()> {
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
        .send_keys(logline)
        .await?;
    let status_select =
        SelectElement::new(&wait_for_testid(driver, "project-status").await).await?;
    status_select.select_by_value(status).await?;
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

async fn wait_for_card_text(driver: &WebDriver, text: &str) {
    for _ in 0..100 {
        let cards = driver
            .query(By::Testid("project-card"))
            .nowait()
            .any()
            .await
            .unwrap_or_default();
        for card in cards {
            if card.text().await.unwrap_or_default().contains(text) {
                return;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("timed out waiting for a project card containing {text}");
}

async fn wait_for_card_count(driver: &WebDriver, count: usize) {
    for _ in 0..100 {
        let cards = driver
            .query(By::Testid("project-card"))
            .nowait()
            .any()
            .await
            .unwrap_or_default();
        if cards.len() == count {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("timed out waiting for {count} project cards");
}

async fn wait_for_first_card_text(driver: &WebDriver, text: &str) {
    for _ in 0..100 {
        let cards = driver
            .query(By::Testid("project-card"))
            .nowait()
            .any()
            .await
            .unwrap_or_default();
        if let Some(first) = cards.first() {
            if first.text().await.unwrap_or_default().contains(text) {
                return;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("timed out waiting for the first project card to contain {text}");
}

async fn wait_for_filter_count(driver: &WebDriver, filter: &str, count: &str) {
    for _ in 0..100 {
        let element = driver
            .query(By::Css(format!("[data-filter-count='{filter}']")))
            .nowait()
            .single()
            .await;
        if let Ok(element) = element {
            if element.text().await.unwrap_or_default() == count {
                return;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("timed out waiting for filter {filter} to show {count}");
}
