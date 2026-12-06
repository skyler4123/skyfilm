use std::time::Duration;

use async_trait::async_trait;
use loco_rs::{Error, Result};

use super::provider::{
    ConnectionReport, CredentialField, CredentialKind, IntegrationConnection, IntegrationProvider,
    ProviderMetadata,
};

/// `ComfyUI` Cloud, hosted at `cloud.comfy.org`.
///
/// The health check calls the lightweight authenticated `/api/user` endpoint.
/// A 200 with an active account proves both reachability and that the API key
/// is accepted. Response bodies are never copied into the stored health state.
pub struct ComfyUiProvider;

const DEFAULT_ENDPOINT: &str = "https://cloud.comfy.org";

#[async_trait]
impl IntegrationProvider for ComfyUiProvider {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            key: "comfyui",
            name_key: "integrations-provider-comfyui-name",
            description_key: "integrations-provider-comfyui-description",
            docs_url: "https://docs.comfy.org/development/cloud/overview",
            api_key_url: Some("https://platform.comfy.org"),
            default_endpoint: DEFAULT_ENDPOINT,
            requires_endpoint: true,
        }
    }

    fn credential_fields(&self) -> Vec<CredentialField> {
        vec![CredentialField {
            key: "api_key",
            label_key: "integrations-field-api-key",
            kind: CredentialKind::Secret,
            required: true,
            placeholder_key: Some("integrations-field-api-key-placeholder"),
            help_key: Some("integrations-field-api-key-help"),
        }]
    }

    async fn test_connection(
        &self,
        timeout: Duration,
        connection: &IntegrationConnection,
    ) -> Result<ConnectionReport> {
        let Some(api_key) = connection
            .credentials
            .get("api_key")
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
        else {
            return Ok(ConnectionReport::error("missing_key"));
        };

        let client = reqwest::Client::builder()
            .timeout(timeout)
            .user_agent(concat!("skyfilm/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|error| Error::Any(Box::new(error)))?;

        let url = format!("{}/api/user", connection.endpoint_url.trim_end_matches('/'));
        let response = match client
            .get(url)
            .header("X-API-Key", api_key)
            .header("Accept", "application/json")
            .send()
            .await
        {
            Ok(response) => response,
            Err(error) => {
                let message = if error.is_timeout() {
                    "timeout"
                } else {
                    "unreachable"
                };
                return Ok(ConnectionReport::error(message));
            }
        };

        let status = response.status();
        if status.is_success() {
            let body = response
                .json::<serde_json::Value>()
                .await
                .unwrap_or_default();
            if body
                .get("status")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|account_status| account_status != "active")
            {
                return Ok(ConnectionReport::error("inactive_subscription"));
            }
            return Ok(ConnectionReport::ok());
        }

        let message = match status.as_u16() {
            401 => "invalid_key",
            402 => "insufficient_credits",
            403 => "forbidden",
            429 => "inactive_subscription",
            500..=599 => "provider_error",
            _ => "http_error",
        };
        Ok(ConnectionReport::error(message))
    }
}
