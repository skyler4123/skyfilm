use std::path::PathBuf;

use base64::Engine as _;
use serial_test::serial;
use thirtyfour::components::SelectElement;
use thirtyfour::prelude::*;

use crate::harness::run_test;

const DROP_PNG_BASE64: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";

#[tokio::test]
#[serial]
async fn assets_page_creates_nested_folders_and_uploads_with_button_and_drag_drop() {
    Box::pin(run_test(|driver, ctx| async move {
        driver.goto(ctx.url("/assets")).await?;
        wait_for_testid(&driver, "assets-empty").await;
        wait_for_testid(&driver, "assets-go-projects")
            .await
            .click()
            .await?;

        wait_for_testid(&driver, "projects-empty").await;
        create_project(&driver, "Assets Apollo").await?;
        wait_for_testid(&driver, "project-card").await;

        wait_for_testid(&driver, "studio-nav-assets")
            .await
            .click()
            .await?;
        wait_for_testid(&driver, "assets-project-card").await;
        assert!(wait_for_testid(&driver, "assets-project-card")
            .await
            .text()
            .await?
            .contains("Assets Apollo"));
        wait_for_testid(&driver, "assets-project-open")
            .await
            .click()
            .await?;

        wait_for_testid(&driver, "assets-folder-page").await;
        wait_for_testid(&driver, "assets-empty-folder").await;
        let assets_nav = wait_for_testid(&driver, "studio-nav-assets").await;
        assert_eq!(
            assets_nav.attr("aria-current").await?,
            Some("page".to_string())
        );

        create_folder(&driver, "Shots").await?;
        wait_for_folder_text(&driver, "Shots").await;
        wait_for_folder_text(&driver, "Shots").await.click().await?;
        wait_for_breadcrumb(&driver, "Shots").await;

        create_folder(&driver, "Day 1").await?;
        wait_for_folder_text(&driver, "Day 1").await;
        wait_for_folder_text(&driver, "Day 1").await.click().await?;
        wait_for_breadcrumb(&driver, "Day 1").await;

        assert_upload_button_opens_picker(&driver).await?;

        let sample_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("sample/image");
        let sample_png =
            std::fs::read(sample_dir.join("sample.png")).expect("sample PNG should be readable");
        let sample_jpg =
            std::fs::read(sample_dir.join("sample.jpg")).expect("sample JPEG should be readable");
        let sample_webp =
            std::fs::read(sample_dir.join("sample.webp")).expect("sample WebP should be readable");
        drop_files(
            &driver,
            vec![
                (
                    "sample.png".to_string(),
                    "image/png".to_string(),
                    base64::engine::general_purpose::STANDARD.encode(sample_png),
                ),
                (
                    "dropped.png".to_string(),
                    "image/png".to_string(),
                    DROP_PNG_BASE64.to_string(),
                ),
                (
                    "sample.jpg".to_string(),
                    "image/jpeg".to_string(),
                    base64::engine::general_purpose::STANDARD.encode(sample_jpg),
                ),
                (
                    "sample.webp".to_string(),
                    "image/webp".to_string(),
                    base64::engine::general_purpose::STANDARD.encode(sample_webp),
                ),
            ],
        )
        .await?;
        wait_for_file_row(&driver, "sample.png").await;
        wait_for_file_row(&driver, "dropped.png").await;
        wait_for_file_row(&driver, "sample.jpg").await;
        wait_for_file_row(&driver, "sample.webp").await;
        wait_for_file_count(&driver, 4).await;
        let row = wait_for_file_row(&driver, "sample.png").await;
        let row_text = row.text().await?;
        assert!(
            row_text.contains("image/png"),
            "row should show the MIME type"
        );
        assert!(
            row_text.contains("380 × 320"),
            "row should show the resolution"
        );
        assert!(
            row_text.contains("KB"),
            "row should show a human-readable size"
        );
        let row = wait_for_file_row(&driver, "dropped.png").await;
        assert!(row.text().await?.contains("1 × 1"));
        let row = wait_for_file_row(&driver, "sample.jpg").await;
        let row_text = row.text().await?;
        assert!(row_text.contains("image/jpeg"));
        assert!(row_text.contains("320 × 180"));
        let row = wait_for_file_row(&driver, "sample.webp").await;
        let row_text = row.text().await?;
        assert!(row_text.contains("image/webp"));
        assert!(row_text.contains("320 × 180"));

        driver.refresh().await?;
        wait_for_file_row(&driver, "sample.png").await;
        wait_for_file_row(&driver, "dropped.png").await;
        wait_for_file_row(&driver, "sample.jpg").await;
        wait_for_file_row(&driver, "sample.webp").await;
        wait_for_file_count(&driver, 4).await;
        wait_for_breadcrumb(&driver, "Day 1").await;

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
        .send_keys("Assets feature test.")
        .await?;
    let status_select =
        SelectElement::new(&wait_for_testid(driver, "project-status").await).await?;
    status_select.select_by_value("draft").await?;
    wait_for_testid(driver, "project-save")
        .await
        .click()
        .await?;

    Ok(())
}

async fn create_folder(driver: &WebDriver, name: &str) -> WebDriverResult<()> {
    let button = wait_for_testid(driver, "assets-new-folder").await;
    button.wait_until().enabled().await?;
    button.click().await?;

    wait_for_testid(driver, "assets-folder-dialog").await;
    let input = wait_for_testid(driver, "assets-folder-name").await;
    input.clear().await?;
    input.send_keys(name).await?;
    wait_for_testid(driver, "assets-folder-save")
        .await
        .click()
        .await?;

    Ok(())
}

/// WebDriver cannot operate the OS file picker. Prove the Upload button opens
/// the hidden picker, then exercise the actual upload through drag-and-drop,
/// where a real DataTransfer can carry the file bytes.
async fn assert_upload_button_opens_picker(driver: &WebDriver) -> WebDriverResult<()> {
    let result = driver
        .execute(
            r#"
            const input = document.querySelector('[data-testid="assets-upload-input"]');
            window.__uploadPickerOpened = false;
            input.click = () => { window.__uploadPickerOpened = true; };
            return true;
            "#,
            Vec::<serde_json::Value>::new(),
        )
        .await?;
    assert_eq!(result.json().as_bool(), Some(true));

    wait_for_testid(driver, "assets-upload")
        .await
        .click()
        .await?;

    let opened = driver
        .execute(
            "return window.__uploadPickerOpened",
            Vec::<serde_json::Value>::new(),
        )
        .await?;
    assert_eq!(opened.json().as_bool(), Some(true));
    Ok(())
}

async fn drop_files(
    driver: &WebDriver,
    files: Vec<(String, String, String)>,
) -> WebDriverResult<()> {
    let file_count = files.len();
    let specs = files
        .into_iter()
        .map(|(name, content_type, base64)| {
            serde_json::json!({ "name": name, "type": content_type, "base64": base64 })
        })
        .collect::<Vec<_>>();
    let specs = serde_json::to_string(&specs).expect("file specs should serialize");
    let script = format!(
        r#"
        const specs = {specs};
        const transfer = new DataTransfer();
        for (const spec of specs) {{
          const binary = atob(spec.base64);
          const bytes = new Uint8Array(binary.length);
          for (let i = 0; i < binary.length; i += 1) bytes[i] = binary.charCodeAt(i);
          transfer.items.add(new File([bytes], spec.name, {{ type: spec.type }}));
        }}
        const zone = document.querySelector('[data-testid="assets-content"]');
        const options = {{ bubbles: true, cancelable: true, dataTransfer: transfer }};
        zone.dispatchEvent(new DragEvent("dragenter", options));
        zone.dispatchEvent(new DragEvent("dragover", options));
        zone.dispatchEvent(new DragEvent("drop", options));
        return transfer.files.length;
        "#
    );
    let result = driver
        .execute(&script, Vec::<serde_json::Value>::new())
        .await?;
    assert_eq!(result.json().as_u64(), Some(file_count as u64));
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

async fn wait_for_folder_text(driver: &WebDriver, text: &str) -> WebElement {
    for _ in 0..100 {
        let folders = driver
            .query(By::Testid("asset-folder-card"))
            .nowait()
            .any()
            .await
            .unwrap_or_default();
        for folder in folders {
            if folder.text().await.unwrap_or_default().contains(text) {
                return folder;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("timed out waiting for a folder card containing {text}");
}

async fn wait_for_file_row(driver: &WebDriver, text: &str) -> WebElement {
    for _ in 0..100 {
        let rows = driver
            .query(By::Testid("asset-file-row"))
            .nowait()
            .any()
            .await
            .unwrap_or_default();
        for row in rows {
            if row.text().await.unwrap_or_default().contains(text) {
                return row;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("timed out waiting for a file row containing {text}");
}

async fn wait_for_file_count(driver: &WebDriver, count: usize) {
    for _ in 0..100 {
        let rows = driver
            .query(By::Testid("asset-file-row"))
            .nowait()
            .any()
            .await
            .unwrap_or_default();
        if rows.len() == count {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("timed out waiting for {count} file rows");
}

async fn wait_for_breadcrumb(driver: &WebDriver, text: &str) {
    for _ in 0..100 {
        let breadcrumb = driver
            .query(By::Testid("assets-breadcrumb"))
            .nowait()
            .single()
            .await;
        if let Ok(breadcrumb) = breadcrumb {
            if breadcrumb.text().await.unwrap_or_default().contains(text) {
                return;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("timed out waiting for breadcrumb containing {text}");
}
