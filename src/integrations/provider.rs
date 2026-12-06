use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use loco_rs::Result;

/// A connection is usable.
pub const HEALTH_OK: &str = "ok";
/// A connection was attempted but failed.
pub const HEALTH_ERROR: &str = "error";

/// The small, stable health vocabulary persisted on an integration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    Ok,
    Error,
}

impl HealthStatus {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ok => HEALTH_OK,
            Self::Error => HEALTH_ERROR,
        }
    }
}

/// The outcome of one provider connection check.
///
/// The message is a translation key suffix, never provider response text. That
/// keeps account details and HTML error pages out of the database and the wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionReport {
    pub status: HealthStatus,
    pub message: &'static str,
}

impl ConnectionReport {
    #[must_use]
    pub const fn ok() -> Self {
        Self {
            status: HealthStatus::Ok,
            message: HEALTH_OK,
        }
    }

    #[must_use]
    pub const fn error(message: &'static str) -> Self {
        Self {
            status: HealthStatus::Error,
            message,
        }
    }
}

/// Provider credentials and endpoints passed to a connection check.
///
/// This type deliberately does not implement `Debug`: it carries secrets that
/// must never reach a log line or an error response.
pub struct IntegrationConnection {
    pub endpoint_url: String,
    pub credentials: HashMap<String, String>,
    pub config: HashMap<String, String>,
}

/// How a provider field is rendered and stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialKind {
    Secret,
    Text,
    Url,
}

impl CredentialKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Secret => "secret",
            Self::Text => "text",
            Self::Url => "url",
        }
    }
}

/// One field a provider needs in order to connect.
#[derive(Debug, Clone)]
pub struct CredentialField {
    pub key: &'static str,
    pub label_key: &'static str,
    pub kind: CredentialKind,
    pub required: bool,
    pub placeholder_key: Option<&'static str>,
    pub help_key: Option<&'static str>,
}

/// Static information the integrations page uses to render a provider card.
#[derive(Debug, Clone)]
pub struct ProviderMetadata {
    pub key: &'static str,
    pub name_key: &'static str,
    pub description_key: &'static str,
    pub docs_url: &'static str,
    pub api_key_url: Option<&'static str>,
    pub default_endpoint: &'static str,
    pub requires_endpoint: bool,
}

/// The seam every integration provider implements.
///
/// A provider owns only metadata and the connection check. Persistence, secret
/// masking, and page rendering stay in the model, DTOs, and controllers.
#[async_trait]
pub trait IntegrationProvider: Send + Sync {
    fn metadata(&self) -> ProviderMetadata;

    fn credential_fields(&self) -> Vec<CredentialField>;

    async fn test_connection(
        &self,
        timeout: Duration,
        connection: &IntegrationConnection,
    ) -> Result<ConnectionReport>;
}
