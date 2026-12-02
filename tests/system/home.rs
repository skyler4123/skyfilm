use regex::Regex;
use serial_test::serial;
use thirtyfour::prelude::*;

use crate::harness::run_test;

/// The server-rendered home page, as a browser sees it.
#[tokio::test]
#[serial]
async fn home_page_renders() {
    run_test(|driver, ctx| async move {
        driver.goto(ctx.url("/")).await?;

        assert_eq!(driver.title().await?, "Skyfilm");

        let heading = driver
            .query(By::Css("h1"))
            .desc("home page heading")
            .single()
            .await?;
        assert_eq!(heading.text().await?, "Skyfilm");

        let image = driver
            .query(By::Css(r#"img[alt="Skyfilm"]"#))
            .desc("home page image")
            .single()
            .await?;
        let natural_width: u32 = image
            .prop("naturalWidth")
            .await?
            .unwrap_or_default()
            .parse()
            .unwrap_or_default();
        assert!(
            natural_width > 0,
            "expected the static image to load, naturalWidth was {natural_width}"
        );

        let english = driver
            .query(By::Testid("hello-en"))
            .desc("English greeting")
            .single()
            .await?;
        assert_eq!(english.text().await?, "Hello World!");

        let german = driver
            .query(By::Testid("hello-de"))
            .desc("German greeting")
            .single()
            .await?;
        assert_eq!(german.text().await?, "Hallo Welt!");

        Ok(())
    })
    .await;
}

/// The import map, vendored Stimulus, lazy controller loader, and dayjs all
/// work in a real browser.
#[tokio::test]
#[serial]
async fn home_page_boots_stimulus_and_date_controller() {
    run_test(|driver, ctx| async move {
        driver.goto(ctx.url("/")).await?;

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

        let date = driver
            .query(By::Testid("home-date"))
            .desc("date controller output")
            .single()
            .await?;

        let date_shape =
            Regex::new(r"^[A-Za-z]+, \d{1,2} [A-Za-z]+ \d{4}$").expect("date regex should compile");
        date.wait_until()
            .error("the date controller should replace the placeholder with a formatted date")
            .has_text(date_shape)
            .await?;

        Ok(())
    })
    .await;
}

/// Clicking the Stimulus button updates the count without a page reload.
#[tokio::test]
#[serial]
async fn hello_button_increments() {
    run_test(|driver, ctx| async move {
        driver.goto(ctx.url("/")).await?;

        let button = driver
            .query(By::Testid("home-hello-button"))
            .desc("hello increment button")
            .single()
            .await?;
        button.wait_until().clickable().await?;

        let count = driver
            .query(By::Testid("home-hello-count"))
            .desc("hello click count")
            .single()
            .await?;
        assert_eq!(count.text().await?, "0");

        button.click().await?;
        count.wait_until().has_text("1").await?;

        button.click().await?;
        count.wait_until().has_text("2").await?;

        Ok(())
    })
    .await;
}
