use std::collections::HashMap;

use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::integrations::ConnectionReport;
use skyfilm::models::{integrations, organizations, users};

use crate::factories::prelude::*;

fn connection_params(api_key: Option<&str>) -> integrations::IntegrationParams {
    integrations::IntegrationParams {
        endpoint_url: Some("https://cloud.comfy.org".to_string()),
        credentials: api_key
            .map(|api_key| HashMap::from([("api_key".to_string(), api_key.to_string())])),
        config: None,
        enabled: Some(true),
    }
}

#[tokio::test]
#[serial]
async fn saves_updates_and_scopes_integrations() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;
    let default_organization = organizations::Model::find_by_slug(db, organizations::DEFAULT_SLUG)
        .await
        .expect("default organization");
    let user = users::Model::find_by_email(db, users::DEFAULT_EMAIL)
        .await
        .expect("default user");

    let saved_connection = integrations::Model::save_for_user(
        db,
        &user,
        "comfyui",
        &connection_params(Some("test-api-key-1234")),
    )
    .await
    .expect("save integration");
    assert_eq!(saved_connection.organization_id, default_organization.id);
    assert!(saved_connection.enabled);
    assert_eq!(
        saved_connection
            .credentials()
            .get("api_key")
            .map(String::as_str),
        Some("test-api-key-1234")
    );
    assert!(saved_connection.last_health_status.is_none());
    assert!(!saved_connection.uid.is_nil());

    let saved = saved_connection
        .clone()
        .record_health(db, &ConnectionReport::error("invalid_key"))
        .await
        .expect("record error health");
    assert_eq!(saved.last_health_status.as_deref(), Some("error"));
    assert_eq!(saved.last_health_message.as_deref(), Some("invalid_key"));
    assert!(saved.last_health_checked_at.is_some());

    // Saving only the enabled flag should not clear the key or the health.
    let disabled = integrations::Model::save_for_user(
        db,
        &user,
        "comfyui",
        &integrations::IntegrationParams {
            endpoint_url: None,
            credentials: None,
            config: None,
            enabled: Some(false),
        },
    )
    .await
    .expect("disable integration");
    assert!(!disabled.enabled);
    assert_eq!(
        disabled.credentials().get("api_key").map(String::as_str),
        Some("test-api-key-1234")
    );
    assert_eq!(disabled.last_health_status.as_deref(), Some("error"));

    // Replacing the key is a connection change and clears stale health.
    let replaced = integrations::Model::save_for_user(
        db,
        &user,
        "comfyui",
        &connection_params(Some("test-api-key-5678")),
    )
    .await
    .expect("replace key");
    assert_eq!(
        replaced.credentials().get("api_key").map(String::as_str),
        Some("test-api-key-5678")
    );
    assert!(replaced.last_health_status.is_none());
    assert!(replaced.last_health_message.is_none());
    assert!(replaced.last_health_checked_at.is_none());

    assert_eq!(
        integrations::Model::list_for_user(db, &user)
            .await
            .expect("list integrations")
            .len(),
        1,
        "saving twice must update the same organization/provider row"
    );

    let other = organization()
        .name("Other Studio")
        .create(db)
        .await
        .expect("other organization");
    integration()
        .for_organization(&other)
        .endpoint_url("https://other.example.com")
        .api_key("other-key-1234")
        .create(db)
        .await
        .expect("other integration");
    assert_eq!(
        integrations::Model::list_for_user(db, &user)
            .await
            .expect("scoped integrations")
            .len(),
        1,
        "integrations in another organization must stay invisible"
    );

    integrations::Model::delete_for_user(db, &user, "comfyui")
        .await
        .expect("delete integration");
    assert!(
        integrations::Model::find_for_organization(db, default_organization.id, "comfyui")
            .await
            .is_err()
    );
}

#[tokio::test]
#[serial]
async fn rejects_unknown_providers_missing_keys_and_invalid_endpoints() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;
    let user = users::Model::find_by_email(db, users::DEFAULT_EMAIL)
        .await
        .expect("default user");

    let unknown = integrations::Model::save_for_user(
        db,
        &user,
        "unknown",
        &connection_params(Some("test-key-1234")),
    )
    .await;
    assert!(unknown.is_err(), "unknown providers must be rejected");

    let missing_key =
        integrations::Model::save_for_user(db, &user, "comfyui", &connection_params(None)).await;
    assert!(missing_key.is_err(), "the API key is required");

    let invalid_endpoint = integrations::Model::save_for_user(
        db,
        &user,
        "comfyui",
        &integrations::IntegrationParams {
            endpoint_url: Some("not a url".to_string()),
            credentials: Some(HashMap::from([(
                "api_key".to_string(),
                "test-key-1234".to_string(),
            )])),
            config: None,
            enabled: Some(true),
        },
    )
    .await;
    assert!(
        invalid_endpoint.is_err(),
        "invalid endpoints must be rejected"
    );
}
