use loco_rs::prelude::*;
use skyfilm::models::render_adapter_configs;

use super::{fake_company, fake_json, Factory};

/// Build a persisted render adapter config.
#[derive(Clone, Default)]
pub struct RenderAdapterConfigFactory {
    project_id: Option<i64>,
    name: Option<String>,
    adapter_key: Option<String>,
    endpoint_url: Option<String>,
    enabled: Option<bool>,
    config_json: Option<serde_json::Value>,
}

impl RenderAdapterConfigFactory {
    #[must_use]
    pub fn for_project(mut self, project: &skyfilm::models::projects::Model) -> Self {
        self.project_id = Some(project.id);
        self
    }

    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    #[must_use]
    pub fn adapter_key(mut self, adapter_key: impl Into<String>) -> Self {
        self.adapter_key = Some(adapter_key.into());
        self
    }

    #[must_use]
    pub fn endpoint_url(mut self, endpoint_url: impl Into<String>) -> Self {
        self.endpoint_url = Some(endpoint_url.into());
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = Some(enabled);
        self
    }

    #[must_use]
    pub fn config_json(mut self, config_json: serde_json::Value) -> Self {
        self.config_json = Some(config_json);
        self
    }
}

#[async_trait::async_trait]
impl Factory for RenderAdapterConfigFactory {
    type Model = render_adapter_configs::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        render_adapter_configs::ActiveModel {
            project_id: ActiveValue::Set(self.project_id),
            name: ActiveValue::Set(
                self.name
                    .unwrap_or_else(|| format!("{} adapter", fake_company())),
            ),
            adapter_key: ActiveValue::Set(
                self.adapter_key.unwrap_or_else(|| "comfyui".to_string()),
            ),
            endpoint_url: ActiveValue::Set(Some(
                self.endpoint_url
                    .unwrap_or_else(|| "http://localhost:8188".to_string()),
            )),
            enabled: ActiveValue::Set(self.enabled.unwrap_or(true)),
            config_json: ActiveValue::Set(self.config_json.or_else(|| Some(fake_json()))),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

#[must_use]
pub fn render_adapter_config() -> RenderAdapterConfigFactory {
    RenderAdapterConfigFactory::default()
}
