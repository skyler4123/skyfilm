use std::time::Duration;

use async_trait::async_trait;
use loco_rs::{Error, Result};

use super::provider::{
    ConnectionReport, CredentialField, CredentialKind, IntegrationConnection, IntegrationProvider,
    ProviderMetadata,
};

/// RunComfy, hosted at `api.runcomfy.net`.
///
/// The health check proves both halves of the connection: the balance
/// endpoint accepts the API key (a zero balance is a normal response, not an
/// error), and the configured serverless deployment exists and is accessible
/// with that key. Response bodies are never copied into the stored health
/// state.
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
        vec![
            CredentialField {
                key: "api_key",
                label_key: "integrations-field-api-key",
                kind: CredentialKind::Secret,
                required: true,
                placeholder_key: Some("integrations-field-api-key-placeholder"),
                help_key: Some("integrations-field-api-key-help"),
            },
            CredentialField {
                key: "deployment_id",
                label_key: "integrations-field-deployment-id",
                kind: CredentialKind::Text,
                required: true,
                placeholder_key: Some("integrations-field-deployment-id-placeholder"),
                help_key: Some("integrations-field-deployment-id-help"),
            },
        ]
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
        let Some(deployment_id) = connection
            .config
            .get("deployment_id")
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
        else {
            return Ok(ConnectionReport::error("missing_deployment_id"));
        };

        let client = reqwest::Client::builder()
            .timeout(timeout)
            .user_agent(concat!("skyfilm/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|error| Error::Any(Box::new(error)))?;

        let endpoint = connection.endpoint_url.trim_end_matches('/');
        if let Some(message) = error_code(
            &client,
            format!("{endpoint}/prod/v2/balance"),
            api_key,
            "http_error",
        )
        .await
        {
            return Ok(ConnectionReport::error(message));
        }
        if let Some(message) = error_code(
            &client,
            format!("{endpoint}/prod/v2/deployments/{deployment_id}"),
            api_key,
            "deployment_not_found",
        )
        .await
        {
            return Ok(ConnectionReport::error(message));
        }
        Ok(ConnectionReport::ok())
    }
}

/// Call one authenticated GET endpoint and map the outcome to the stable
/// health vocabulary. `None` means the endpoint returned success; a `404`
/// maps to the caller-provided code because its meaning is endpoint-specific.
async fn error_code(
    client: &reqwest::Client,
    url: String,
    api_key: &str,
    not_found: &'static str,
) -> Option<&'static str> {
    let response = match client
        .get(url)
        .bearer_auth(api_key)
        .header("Accept", "application/json")
        .send()
        .await
    {
        Ok(response) => response,
        Err(error) => {
            return Some(if error.is_timeout() {
                "timeout"
            } else {
                "unreachable"
            });
        }
    };

    let status = response.status();
    if status.is_success() {
        return None;
    }
    Some(match status.as_u16() {
        401 => "invalid_key",
        403 => "forbidden",
        404 => not_found,
        500..=599 => "provider_error",
        _ => "http_error",
    })
}
