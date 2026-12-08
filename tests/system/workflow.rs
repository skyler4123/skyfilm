use serial_test::serial;
use thirtyfour::prelude::*;

use skyfilm::models::projects::{self, ProjectParams};
use skyfilm::models::scenes::{self, SceneParams};

use crate::harness::run_test;

#[tokio::test]
#[serial]
async fn workflow_page_seeds_and_prefills_the_bundled_workflow() {
    Box::pin(run_test(|driver, ctx| async move {
        let project = projects::Model::create(
            &ctx.ctx.db,
            &ProjectParams {
                name: "Workflow Browser".to_string(),
                logline: None,
                status: None,
            },
        )
        .await
        .expect("project");
        let (scene, shot, version) = scenes::Model::create_with_shot_and_version(
            &ctx.ctx.db,
            &project,
            &SceneParams {
                slugline: "INT. FOREST - DAY".to_string(),
                summary: Some("A workflow test.".to_string()),
            },
        )
        .await
        .expect("scene");
        let scene_version = scene
            .latest_version(&ctx.ctx.db)
            .await
            .expect("scene version query")
            .expect("scene version");
        for (name, prompt, alias) in [
            ("Red-Haired Woman", "red-haired woman", "a"),
            ("Aged Robot", "aged robot", "b"),
        ] {
            let character = skyfilm::models::characters::Model::create(
                &ctx.ctx.db,
                &project,
                &skyfilm::models::characters::CharacterParams {
                    name: name.to_string(),
                    slug: None,
                    prompt: Some(prompt.to_string()),
                    voice_notes: None,
                    ref_file_uid: None,
                },
            )
            .await
            .expect("character");
            skyfilm::models::scene_version_characters::Model::add(
                &ctx.ctx.db,
                &scene_version,
                &character,
                Some(alias),
                None,
                None,
            )
            .await
            .expect("pool character");
        }

        driver
            .goto(ctx.url(&format!(
                "/projects/{}/shots/{}/versions/{}/workflow",
                project.uid, shot.uid, version.uid
            )))
            .await?;
        wait_for_testid(&driver, "workflow-page").await;
        wait_for_testid(&driver, "workflow-seed-bundled")
            .await
            .click()
            .await?;

        let form = wait_for_testid(&driver, "workflow-sync-form").await;
        assert!(form.is_displayed().await?);
        let api = wait_for_testid(&driver, "workflow-api-json").await;
        let value = api.prop("value").await?.unwrap_or_default();
        assert!(value.contains("\"41\""));
        assert!(value.contains("\"prompt\""));

        wait_for_testid(&driver, "workflow-promote")
            .await
            .click()
            .await?;
        wait_for_testid(&driver, "workflow-sync-form").await;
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
