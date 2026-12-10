use std::collections::HashMap;
use std::time::Duration;

use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::dtos::common::{MessageResponse, ValidationErrors};
use skyfilm::dtos::integrations::{
    IntegrationHealthResponse, IntegrationMutationResponse, IntegrationsResponse,
};
use skyfilm::integrations::{provider_for, HealthStatus, IntegrationConnection};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const API_KEY: &str = "test-api-key-1234";

async fn comfyui_mock(status: u16, api_key: &str) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/user"))
        .and(header("X-API-Key", api_key))
        .respond_with(
            ResponseTemplate::new(status).set_body_json(serde_json::json!({
                "id": "test-user",
                "status": if status == 200 { "active" } else { "inactive" }
            })),
        )
        .mount(&server)
        .await;
    server
}

const DEPLOYMENT_ID: &str = "test-deployment-id";

async fn runcomfy_mock(status: u16, api_key: &str, deployment_status: u16) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/prod/v2/balance"))
        .and(header("Authorization", format!("Bearer {api_key}")))
        .respond_with(
            ResponseTemplate::new(status).set_body_json(serde_json::json!({
                "balance_microdollars": 4830000,
                "balance_usd": 4.83,
                "currency": "USD"
            })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/prod/v2/deployments/{DEPLOYMENT_ID}")))
        .and(header("Authorization", format!("Bearer {api_key}")))
        .respond_with(
            ResponseTemplate::new(deployment_status).set_body_json(serde_json::json!({
                "id": DEPLOYMENT_ID,
                "status": "standby",
                "is_enabled": true
            })),
        )
        .mount(&server)
        .await;
    server
}

async fn save_connection(
    request: &axum_test::TestServer,
    endpoint_url: &str,
    api_key: Option<&str>,
) -> axum_test::TestResponse {
    let credentials = api_key.map_or_else(
        serde_json::Value::default,
        |api_key| serde_json::json!({ "api_key": api_key }),
    );
    request
        .put("/integrations/comfyui")
        .json(&serde_json::json!({
            "endpoint_url": endpoint_url,
            "credentials": credentials,
            "enabled": true
        }))
        .await
}

#[tokio::test]
#[serial]
async fn shell_and_json_never_expose_the_api_key() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = save_connection(
            &request,
            "https://cloud.comfy.org",
            Some("super-secret-key-9999"),
        )
        .await;
        assert_eq!(res.status_code(), 200);

        let res = request.get("/integrations").content_type("text/html").await;
        assert_eq!(res.status_code(), 200);
        let text = res.text();
        assert!(text.contains(r#"data-controller="integrations--index""#));
        assert!(text.contains(r#"data-integrations--index-target="content""#));
        assert!(text.contains(r#"data-testid="studio-nav-integrations""#));
        assert!(!text.contains("super-secret-key-9999"));

        let res = request.get("/integrations.json").await;
        assert_eq!(res.status_code(), 200);
        let text = res.text();
        assert!(!text.contains("super-secret-key-9999"));
        let body: IntegrationsResponse = serde_json::from_str(&text).expect("integrations JSON");
        let comfyui = body
            .providers
            .iter()
            .find(|provider| provider.key == "comfyui")
            .expect("comfyui provider");
        let integration = comfyui
            .integration
            .as_ref()
            .expect("configured integration");
        assert!(integration.configured);
        assert_eq!(
            integration.credentials[0].hint.as_deref(),
            Some("9999"),
            "only the last four characters are exposed"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn saves_tests_updates_and_removes_a_connection() {
    request::<App, _, _>(|request, _ctx| async move {
        let server = comfyui_mock(200, API_KEY).await;

        let res = save_connection(&request, &server.uri(), Some(API_KEY)).await;
        assert_eq!(res.status_code(), 200);
        let saved: IntegrationMutationResponse =
            serde_json::from_str(&res.text()).expect("save JSON");
        assert_eq!(saved.message, "integrations-toast-saved");
        assert!(saved.integration.configured);
        assert!(saved.integration.last_health_status.is_none());

        let res = request
            .post("/integrations/comfyui/test")
            .json(&serde_json::json!({}))
            .await;
        assert_eq!(res.status_code(), 200);
        let text = res.text();
        let tested: IntegrationHealthResponse = serde_json::from_str(&text).expect("test JSON");
        assert_eq!(tested.message, "integrations-toast-test-ok");
        assert_eq!(tested.integration.last_health_status.as_deref(), Some("ok"));
        assert_eq!(
            tested.integration.last_health_message.as_deref(),
            Some("ok")
        );
        assert!(tested.integration.last_health_checked_at.is_some());
        assert!(!text.contains(API_KEY));

        // A save without a key keeps the previously stored key.
        let res = request
            .put("/integrations/comfyui")
            .json(&serde_json::json!({ "credentials": {}, "enabled": true }))
            .await;
        assert_eq!(res.status_code(), 200);
        let res = request
            .post("/integrations/comfyui/test")
            .json(&serde_json::json!({}))
            .await;
        assert_eq!(res.status_code(), 200);
        let text = res.text();
        let tested: IntegrationHealthResponse = serde_json::from_str(&text).expect("test JSON");
        assert_eq!(
            tested.integration.last_health_status.as_deref(),
            Some("ok"),
            "the mock only accepts the retained API key"
        );

        let res = request.delete("/integrations/comfyui").await;
        assert_eq!(res.status_code(), 200);
        let removed: MessageResponse = serde_json::from_str(&res.text()).expect("remove JSON");
        assert_eq!(removed.message, "integrations-toast-removed");

        let res = request.get("/integrations.json").await;
        assert_eq!(res.status_code(), 200);
        let body: IntegrationsResponse = serde_json::from_str(&res.text()).expect("list JSON");
        assert!(body
            .providers
            .iter()
            .find(|provider| provider.key == "comfyui")
            .expect("comfyui provider")
            .integration
            .is_none());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn maps_rejected_keys_inactive_accounts_and_unreachable_endpoints() {
    request::<App, _, _>(|request, _ctx| async move {
        let server = comfyui_mock(401, API_KEY).await;
        let res = save_connection(&request, &server.uri(), Some(API_KEY)).await;
        assert_eq!(res.status_code(), 200);

        let res = request
            .post("/integrations/comfyui/test")
            .json(&serde_json::json!({}))
            .await;
        assert_eq!(res.status_code(), 200);
        let tested: IntegrationHealthResponse =
            serde_json::from_str(&res.text()).expect("test JSON");
        assert_eq!(
            tested.integration.last_health_status.as_deref(),
            Some("error")
        );
        assert_eq!(
            tested.integration.last_health_message.as_deref(),
            Some("invalid_key")
        );

        let inactive = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/user"))
            .respond_with(ResponseTemplate::new(429))
            .mount(&inactive)
            .await;
        let res = save_connection(&request, &inactive.uri(), Some(API_KEY)).await;
        assert_eq!(res.status_code(), 200);
        let res = request
            .post("/integrations/comfyui/test")
            .json(&serde_json::json!({}))
            .await;
        let tested: IntegrationHealthResponse =
            serde_json::from_str(&res.text()).expect("test JSON");
        assert_eq!(
            tested.integration.last_health_message.as_deref(),
            Some("inactive_subscription")
        );

        let res = save_connection(&request, "http://127.0.0.1:1", Some(API_KEY)).await;
        assert_eq!(res.status_code(), 200);
        let res = request
            .post("/integrations/comfyui/test")
            .json(&serde_json::json!({}))
            .await;
        let tested: IntegrationHealthResponse =
            serde_json::from_str(&res.text()).expect("test JSON");
        assert_eq!(
            tested.integration.last_health_message.as_deref(),
            Some("unreachable")
        );
    })
    .await;
}

/// Manual live check. CI never runs this; mocked tests cover the same path.
///
/// Run with the developer key loaded:
/// `COMFYUI=... cargo test --test mod comfyui_live -- --ignored`
#[tokio::test]
#[ignore = "requires COMFYUI and network access"]
async fn comfyui_live_connection_check() {
    let api_key = std::env::var("COMFYUI").expect("COMFYUI must be set for the live check");
    let provider = provider_for("comfyui").expect("comfyui provider");
    let connection = IntegrationConnection {
        endpoint_url: "https://cloud.comfy.org".to_string(),
        credentials: HashMap::from([("api_key".to_string(), api_key)]),
        config: HashMap::new(),
    };

    let report = provider
        .test_connection(Duration::from_secs(10), &connection)
        .await
        .expect("live connection check");
    assert_eq!(report.status, HealthStatus::Ok);
}

#[tokio::test]
#[serial]
async fn runcomfy_saves_tests_and_removes_a_connection() {
    request::<App, _, _>(|request, _ctx| async move {
        // The deployment ID is a required non-secret config field.
        let res = request
            .put("/integrations/runcomfy")
            .json(&serde_json::json!({
                "credentials": { "api_key": API_KEY },
                "enabled": true
            }))
            .await;
        assert_eq!(res.status_code(), 422);
        let errors: ValidationErrors = serde_json::from_str(&res.text()).expect("error JSON");
        assert!(errors
            .errors
            .iter()
            .any(|error| error.field == "deployment_id" && error.code == "required"));

        let server = runcomfy_mock(200, API_KEY, 200).await;

        let res = request
            .put("/integrations/runcomfy")
            .json(&serde_json::json!({
                "endpoint_url": server.uri(),
                "credentials": { "api_key": API_KEY },
                "config": { "deployment_id": DEPLOYMENT_ID },
                "enabled": true
            }))
            .await;
        assert_eq!(res.status_code(), 200);
        let text = res.text();
        assert!(!text.contains(API_KEY));
        let saved: IntegrationMutationResponse = serde_json::from_str(&text).expect("save JSON");
        assert!(saved.integration.configured);
        assert_eq!(
            saved.integration.credentials[0].hint.as_deref(),
            Some("1234"),
            "only the last four characters are exposed"
        );
        assert_eq!(
            saved.integration.credentials[1].value.as_deref(),
            Some(DEPLOYMENT_ID),
            "non-secret config values round-trip to the form"
        );
        assert!(saved.integration.last_health_status.is_none());

        let res = request
            .post("/integrations/runcomfy/test")
            .json(&serde_json::json!({}))
            .await;
        assert_eq!(res.status_code(), 200);
        let text = res.text();
        let tested: IntegrationHealthResponse = serde_json::from_str(&text).expect("test JSON");
        assert_eq!(tested.message, "integrations-toast-test-ok");
        assert_eq!(tested.integration.last_health_status.as_deref(), Some("ok"));
        assert_eq!(
            tested.integration.last_health_message.as_deref(),
            Some("ok")
        );
        assert!(tested.integration.last_health_checked_at.is_some());
        assert!(!text.contains(API_KEY));

        // A rejected key maps to invalid_key.
        let rejected = runcomfy_mock(401, API_KEY, 200).await;
        let res = request
            .put("/integrations/runcomfy")
            .json(&serde_json::json!({
                "endpoint_url": rejected.uri(),
                "credentials": { "api_key": API_KEY },
                "config": { "deployment_id": DEPLOYMENT_ID },
                "enabled": true
            }))
            .await;
        assert_eq!(res.status_code(), 200);

        let res = request
            .post("/integrations/runcomfy/test")
            .json(&serde_json::json!({}))
            .await;
        assert_eq!(res.status_code(), 200);
        let tested: IntegrationHealthResponse =
            serde_json::from_str(&res.text()).expect("test JSON");
        assert_eq!(
            tested.integration.last_health_status.as_deref(),
            Some("error")
        );
        assert_eq!(
            tested.integration.last_health_message.as_deref(),
            Some("invalid_key")
        );

        // A missing deployment maps to deployment_not_found.
        let missing = runcomfy_mock(200, API_KEY, 404).await;
        let res = request
            .put("/integrations/runcomfy")
            .json(&serde_json::json!({
                "endpoint_url": missing.uri(),
                "credentials": { "api_key": API_KEY },
                "config": { "deployment_id": DEPLOYMENT_ID },
                "enabled": true
            }))
            .await;
        assert_eq!(res.status_code(), 200);

        let res = request
            .post("/integrations/runcomfy/test")
            .json(&serde_json::json!({}))
            .await;
        assert_eq!(res.status_code(), 200);
        let tested: IntegrationHealthResponse =
            serde_json::from_str(&res.text()).expect("test JSON");
        assert_eq!(
            tested.integration.last_health_status.as_deref(),
            Some("error")
        );
        assert_eq!(
            tested.integration.last_health_message.as_deref(),
            Some("deployment_not_found")
        );

        let res = request.delete("/integrations/runcomfy").await;
        assert_eq!(res.status_code(), 200);
        let removed: MessageResponse = serde_json::from_str(&res.text()).expect("remove JSON");
        assert_eq!(removed.message, "integrations-toast-removed");

        let res = request.get("/integrations.json").await;
        assert_eq!(res.status_code(), 200);
        let body: IntegrationsResponse = serde_json::from_str(&res.text()).expect("list JSON");
        assert!(body
            .providers
            .iter()
            .find(|provider| provider.key == "runcomfy")
            .expect("runcomfy provider")
            .integration
            .is_none());
    })
    .await;
}

/// Manual live check. CI never runs this; mocked tests cover the same path.
///
/// Run with the developer key and deployment ID loaded:
/// `RUNCOMFY=... RUNCOMFY_DEPLOYMENT_ID=... cargo test --test mod runcomfy_live -- --ignored`
#[tokio::test]
#[ignore = "requires RUNCOMFY, RUNCOMFY_DEPLOYMENT_ID and network access"]
async fn runcomfy_live_connection_check() {
    let api_key = std::env::var("RUNCOMFY").expect("RUNCOMFY must be set for the live check");
    let deployment_id = std::env::var("RUNCOMFY_DEPLOYMENT_ID")
        .expect("RUNCOMFY_DEPLOYMENT_ID must be set for the live check");
    let provider = provider_for("runcomfy").expect("runcomfy provider");
    let connection = IntegrationConnection {
        endpoint_url: "https://api.runcomfy.net".to_string(),
        credentials: HashMap::from([("api_key".to_string(), api_key)]),
        config: HashMap::from([("deployment_id".to_string(), deployment_id)]),
    };

    let report = provider
        .test_connection(Duration::from_secs(10), &connection)
        .await
        .expect("live connection check");
    assert_eq!(report.status, HealthStatus::Ok);
}

#[tokio::test]
#[serial]
async fn validates_connections_and_unknown_providers() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request
            .put("/integrations/comfyui")
            .json(&serde_json::json!({ "credentials": {} }))
            .await;
        assert_eq!(res.status_code(), 422);
        let errors: ValidationErrors = serde_json::from_str(&res.text()).expect("error JSON");
        assert!(errors
            .errors
            .iter()
            .any(|error| error.field == "api_key" && error.code == "required"));

        let res = request
            .put("/integrations/comfyui")
            .json(&serde_json::json!({
                "endpoint_url": "not a url",
                "credentials": { "api_key": API_KEY }
            }))
            .await;
        assert_eq!(res.status_code(), 422);
        let errors: ValidationErrors = serde_json::from_str(&res.text()).expect("error JSON");
        assert!(errors
            .errors
            .iter()
            .any(|error| error.field == "endpoint_url" && error.code == "invalid"));

        let res = request
            .put("/integrations/unknown")
            .json(&serde_json::json!({ "credentials": { "api_key": API_KEY } }))
            .await;
        assert_eq!(res.status_code(), 404);

        let res = request
            .post("/integrations/comfyui/test")
            .json(&serde_json::json!({}))
            .await;
        assert_eq!(res.status_code(), 404);
    })
    .await;
}
