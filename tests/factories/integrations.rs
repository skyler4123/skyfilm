use loco_rs::prelude::*;
use skyfilm::models::integrations;

use super::Factory;

/// Build a persisted integration connection.
#[derive(Clone, Default)]
pub struct IntegrationFactory {
    organization_id: Option<i64>,
    provider_key: Option<String>,
    endpoint_url: Option<String>,
    credentials_json: Option<serde_json::Value>,
    config_json: Option<serde_json::Value>,
    enabled: Option<bool>,
    last_health_status: Option<String>,
    last_health_message: Option<String>,
}

impl IntegrationFactory {
    #[must_use]
    pub fn for_organization(
        mut self,
        organization: &skyfilm::models::organizations::Model,
    ) -> Self {
        self.organization_id = Some(organization.id);
        self
    }

    #[must_use]
    pub fn provider_key(mut self, provider_key: impl Into<String>) -> Self {
        self.provider_key = Some(provider_key.into());
        self
    }

    #[must_use]
    pub fn endpoint_url(mut self, endpoint_url: impl Into<String>) -> Self {
        self.endpoint_url = Some(endpoint_url.into());
        self
    }

    #[must_use]
    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.credentials_json = Some(serde_json::json!({ "api_key": api_key.into() }));
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = Some(enabled);
        self
    }

    #[must_use]
    pub fn health(mut self, status: impl Into<String>, message: impl Into<String>) -> Self {
        self.last_health_status = Some(status.into());
        self.last_health_message = Some(message.into());
        self
    }
}

#[async_trait::async_trait]
impl Factory for IntegrationFactory {
    type Model = integrations::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let organization_id = match self.organization_id {
            Some(id) => id,
            None => super::organizations::organization().create(db).await?.id,
        };

        integrations::ActiveModel {
            organization_id: ActiveValue::Set(organization_id),
            provider_key: ActiveValue::Set(
                self.provider_key.unwrap_or_else(|| "comfyui".to_string()),
            ),
            endpoint_url: ActiveValue::Set(Some(
                self.endpoint_url
                    .unwrap_or_else(|| "https://cloud.comfy.org".to_string()),
            )),
            credentials_json: ActiveValue::Set(Some(
                self.credentials_json
                    .unwrap_or_else(|| serde_json::json!({ "api_key": "test-api-key-1234" })),
            )),
            config_json: ActiveValue::Set(self.config_json),
            enabled: ActiveValue::Set(self.enabled.unwrap_or(true)),
            last_health_status: ActiveValue::Set(self.last_health_status),
            last_health_message: ActiveValue::Set(self.last_health_message),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

#[must_use]
pub fn integration() -> IntegrationFactory {
    IntegrationFactory::default()
}
