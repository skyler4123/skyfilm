use std::time::Duration;

use async_trait::async_trait;
use loco_rs::{Error, Result};

use super::provider::{
    ConnectionReport, CredentialField, CredentialKind, IntegrationConnection, IntegrationProvider,
    ProviderMetadata,
};

/// RunComfy, hosted at `api.runcomfy.net`.
///
/// The health check calls the lightweight authenticated balance endpoint.
/// A 200 proves both reachability and that the API key is accepted; the
/// balance value itself is never copied into the stored health state, and a
/// zero balance is a normal response, not an error.
pub struct RunComfyProvider;

const DEFAULT_ENDPOINT: &str = "https://api.runcomfy.net";

#[async_trait]
impl IntegrationProvider for RunComfyProvider {
    fn metadata(&self) -> ProviderMetadata {
        ProviderMetadata {
            key: "runcomfy",
            name_key: "integrations-provider-runcomfy-name",
            description_key: "integrations-provider-runcomfy-description",
            docs_url: "https://docs.runcomfy.com/serverless/authentication",
            api_key_url: Some("https://www.runcomfy.com/profile"),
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

        let url = format!(
            "{}/prod/v2/balance",
            connection.endpoint_url.trim_end_matches('/')
        );
        let response = match client
            .get(url)
            .bearer_auth(api_key)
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
            return Ok(ConnectionReport::ok());
        }

        let message = match status.as_u16() {
            401 => "invalid_key",
            403 => "forbidden",
            500..=599 => "provider_error",
            _ => "http_error",
        };
        Ok(ConnectionReport::error(message))
    }
}
