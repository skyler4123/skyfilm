use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::integrations::{
    all_providers, CredentialField, CredentialKind, IntegrationProvider, ProviderMetadata,
};
use crate::models::integrations;

/// One provider card plus the connection it belongs to, when configured.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct IntegrationProviderView {
    pub key: String,
    pub name_key: String,
    pub description_key: String,
    pub docs_url: String,
    pub api_key_url: Option<String>,
    pub default_endpoint: String,
    pub requires_endpoint: bool,
    pub credential_fields: Vec<IntegrationCredentialFieldView>,
    pub integration: Option<IntegrationSummary>,
}

/// One provider field the page should render.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct IntegrationCredentialFieldView {
    pub key: String,
    pub label_key: String,
    /// `secret`, `text`, or `url`.
    pub kind: String,
    pub required: bool,
    pub placeholder_key: Option<String>,
    pub help_key: Option<String>,
}

/// The safe, public state of one configured connection.
///
/// Secret values are represented only by `configured` and an optional last-four
/// hint. The full credential never crosses the JSON boundary.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct IntegrationSummary {
    pub provider_key: String,
    pub configured: bool,
    pub enabled: bool,
    pub endpoint_url: String,
    pub credentials: Vec<IntegrationCredentialState>,
    pub last_health_status: Option<String>,
    pub last_health_message: Option<String>,
    pub last_health_checked_at: Option<String>,
}

/// The public state of one provider field.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct IntegrationCredentialState {
    pub key: String,
    pub configured: bool,
    /// Last four characters for a configured secret.
    pub hint: Option<String>,
    /// Stored value for a non-secret field.
    pub value: Option<String>,
}

/// The page data for `GET /integrations.json`.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct IntegrationsResponse {
    pub providers: Vec<IntegrationProviderView>,
}

/// A successful save response.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct IntegrationMutationResponse {
    pub message: String,
    pub integration: IntegrationSummary,
}

/// The result of one connection check.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct IntegrationHealthResponse {
    pub message: String,
    pub integration: IntegrationSummary,
}

impl IntegrationsResponse {
    #[must_use]
    pub fn from_models(models: Vec<integrations::Model>) -> Self {
        let providers = all_providers();
        let mut by_key: HashMap<String, integrations::Model> = models
            .into_iter()
            .map(|model| (model.provider_key.clone(), model))
            .collect();

        Self {
            providers: providers
                .iter()
                .map(|provider| {
                    let key = provider.metadata().key.to_string();
                    let integration = by_key.remove(&key);
                    IntegrationProviderView::new(provider.as_ref(), integration)
                })
                .collect(),
        }
    }
}

impl IntegrationProviderView {
    #[must_use]
    pub fn new(
        provider: &dyn IntegrationProvider,
        integration: Option<integrations::Model>,
    ) -> Self {
        let metadata = provider.metadata();
        Self {
            key: metadata.key.to_string(),
            name_key: metadata.name_key.to_string(),
            description_key: metadata.description_key.to_string(),
            docs_url: metadata.docs_url.to_string(),
            api_key_url: metadata.api_key_url.map(str::to_string),
            default_endpoint: metadata.default_endpoint.to_string(),
            requires_endpoint: metadata.requires_endpoint,
            credential_fields: provider
                .credential_fields()
                .iter()
                .map(IntegrationCredentialFieldView::from)
                .collect(),
            integration: integration.map(|model| IntegrationSummary::from_model(&model, provider)),
        }
    }
}

impl From<&CredentialField> for IntegrationCredentialFieldView {
    fn from(field: &CredentialField) -> Self {
        Self {
            key: field.key.to_string(),
            label_key: field.label_key.to_string(),
            kind: field.kind.as_str().to_string(),
            required: field.required,
            placeholder_key: field.placeholder_key.map(str::to_string),
            help_key: field.help_key.map(str::to_string),
        }
    }
}

impl IntegrationSummary {
    #[must_use]
    pub fn from_model(model: &integrations::Model, provider: &dyn IntegrationProvider) -> Self {
        let credentials = model.credentials();
        let config = model.config();
        let metadata: ProviderMetadata = provider.metadata();

        Self {
            provider_key: model.provider_key.clone(),
            configured: model.is_configured(provider),
            enabled: model.enabled,
            endpoint_url: model
                .endpoint_url
                .clone()
                .unwrap_or_else(|| metadata.default_endpoint.to_string()),
            credentials: provider
                .credential_fields()
                .iter()
                .map(|field| {
                    let map = if field.kind == CredentialKind::Secret {
                        &credentials
                    } else {
                        &config
                    };
                    let value = map.get(field.key).map(String::as_str);
                    IntegrationCredentialState {
                        key: field.key.to_string(),
                        configured: value.is_some(),
                        hint: if field.kind == CredentialKind::Secret {
                            value.and_then(secret_hint)
                        } else {
                            None
                        },
                        value: if field.kind == CredentialKind::Secret {
                            None
                        } else {
                            value.map(str::to_string)
                        },
                    }
                })
                .collect(),
            last_health_status: model.last_health_status.clone(),
            last_health_message: model.last_health_message.clone(),
            last_health_checked_at: model
                .last_health_checked_at
                .map(|checked_at| checked_at.to_rfc3339()),
        }
    }
}

fn secret_hint(value: &str) -> Option<String> {
    let characters: Vec<char> = value.chars().collect();
    (characters.len() > 8).then(|| {
        characters[characters.len() - 4..]
            .iter()
            .collect::<String>()
    })
}
