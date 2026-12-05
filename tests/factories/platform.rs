use loco_rs::prelude::*;
use skyfilm::models::{
    action_usage_events, production_events, render_adapter_configs, storage_usage_snapshots,
};

use super::{fake_company, fake_json, Factory};

/// Build a persisted render adapter config.
#[derive(Clone, Default)]
pub struct RenderAdapterConfigFactory {
    organization_id: Option<i64>,
    project_id: Option<i64>,
    name: Option<String>,
    adapter_key: Option<String>,
    endpoint_url: Option<String>,
    enabled: Option<bool>,
    config_json: Option<serde_json::Value>,
}

impl RenderAdapterConfigFactory {
    #[must_use]
    pub fn for_organization(
        mut self,
        organization: &skyfilm::models::organizations::Model,
    ) -> Self {
        self.organization_id = Some(organization.id);
        self
    }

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
            organization_id: ActiveValue::Set(self.organization_id),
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

/// Build a persisted production event.
#[derive(Clone, Default)]
pub struct ProductionEventFactory {
    organization_id: Option<i64>,
    project_id: Option<i64>,
    user_id: Option<i64>,
    event_name: Option<String>,
    target_table: Option<String>,
    target_record_id: Option<i64>,
    payload_json: Option<serde_json::Value>,
}

impl ProductionEventFactory {
    #[must_use]
    pub fn for_organization(
        mut self,
        organization: &skyfilm::models::organizations::Model,
    ) -> Self {
        self.organization_id = Some(organization.id);
        self
    }

    #[must_use]
    pub fn for_project(mut self, project: &skyfilm::models::projects::Model) -> Self {
        self.project_id = Some(project.id);
        self
    }

    #[must_use]
    pub fn for_user(mut self, user: &skyfilm::models::users::Model) -> Self {
        self.user_id = Some(user.id);
        self
    }

    #[must_use]
    pub fn event_name(mut self, event_name: impl Into<String>) -> Self {
        self.event_name = Some(event_name.into());
        self
    }

    #[must_use]
    pub fn target(mut self, table: impl Into<String>, record_id: i64) -> Self {
        self.target_table = Some(table.into());
        self.target_record_id = Some(record_id);
        self
    }
}

#[async_trait::async_trait]
impl Factory for ProductionEventFactory {
    type Model = production_events::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let project_id = match self.project_id {
            Some(id) => id,
            None => super::projects::project().create(db).await?.id,
        };

        production_events::ActiveModel {
            organization_id: ActiveValue::Set(self.organization_id),
            project_id: ActiveValue::Set(project_id),
            user_id: ActiveValue::Set(self.user_id),
            event_name: ActiveValue::Set(
                self.event_name
                    .unwrap_or_else(|| "shot.created".to_string()),
            ),
            target_table: ActiveValue::Set(self.target_table.or_else(|| Some("shots".to_string()))),
            target_record_id: ActiveValue::Set(self.target_record_id),
            payload_json: ActiveValue::Set(self.payload_json.or_else(|| Some(fake_json()))),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

/// Build a persisted storage usage snapshot.
#[derive(Clone, Default)]
pub struct StorageUsageSnapshotFactory {
    organization_id: Option<i64>,
    project_id: Option<i64>,
    total_bytes: Option<i64>,
    asset_versions_bytes: Option<i64>,
    shot_version_outputs_bytes: Option<i64>,
    recorded_at: Option<DateTimeWithTimeZone>,
}

impl StorageUsageSnapshotFactory {
    #[must_use]
    pub fn for_organization(
        mut self,
        organization: &skyfilm::models::organizations::Model,
    ) -> Self {
        self.organization_id = Some(organization.id);
        self
    }

    #[must_use]
    pub fn for_project(mut self, project: &skyfilm::models::projects::Model) -> Self {
        self.project_id = Some(project.id);
        self
    }

    #[must_use]
    pub fn total_bytes(mut self, total_bytes: i64) -> Self {
        self.total_bytes = Some(total_bytes);
        self
    }

    #[must_use]
    pub fn recorded_at(mut self, recorded_at: DateTimeWithTimeZone) -> Self {
        self.recorded_at = Some(recorded_at);
        self
    }
}

#[async_trait::async_trait]
impl Factory for StorageUsageSnapshotFactory {
    type Model = storage_usage_snapshots::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        storage_usage_snapshots::ActiveModel {
            organization_id: ActiveValue::Set(self.organization_id),
            project_id: ActiveValue::Set(self.project_id),
            total_bytes: ActiveValue::Set(self.total_bytes.unwrap_or(0)),
            asset_versions_bytes: ActiveValue::Set(self.asset_versions_bytes.unwrap_or(0)),
            shot_version_outputs_bytes: ActiveValue::Set(
                self.shot_version_outputs_bytes.unwrap_or(0),
            ),
            recorded_at: ActiveValue::Set(
                self.recorded_at
                    .unwrap_or_else(|| chrono::Utc::now().into()),
            ),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

/// Build a persisted action usage event.
#[derive(Clone, Default)]
pub struct ActionUsageEventFactory {
    organization_id: Option<i64>,
    project_id: Option<i64>,
    user_id: Option<i64>,
    action_key: Option<String>,
    quantity: Option<i64>,
    billable: Option<bool>,
    charge_cents: Option<i64>,
    metadata_json: Option<serde_json::Value>,
    occurred_at: Option<DateTimeWithTimeZone>,
}

impl ActionUsageEventFactory {
    #[must_use]
    pub fn for_organization(
        mut self,
        organization: &skyfilm::models::organizations::Model,
    ) -> Self {
        self.organization_id = Some(organization.id);
        self
    }

    #[must_use]
    pub fn for_project(mut self, project: &skyfilm::models::projects::Model) -> Self {
        self.project_id = Some(project.id);
        self
    }

    #[must_use]
    pub fn for_user(mut self, user: &skyfilm::models::users::Model) -> Self {
        self.user_id = Some(user.id);
        self
    }

    #[must_use]
    pub fn action_key(mut self, action_key: impl Into<String>) -> Self {
        self.action_key = Some(action_key.into());
        self
    }

    #[must_use]
    pub fn billable(mut self, billable: bool) -> Self {
        self.billable = Some(billable);
        self
    }

    #[must_use]
    pub fn charge_cents(mut self, charge_cents: i64) -> Self {
        self.charge_cents = Some(charge_cents);
        self
    }
}

#[async_trait::async_trait]
impl Factory for ActionUsageEventFactory {
    type Model = action_usage_events::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        action_usage_events::ActiveModel {
            organization_id: ActiveValue::Set(self.organization_id),
            project_id: ActiveValue::Set(self.project_id),
            user_id: ActiveValue::Set(self.user_id),
            action_key: ActiveValue::Set(
                self.action_key.unwrap_or_else(|| "render.shot".to_string()),
            ),
            quantity: ActiveValue::Set(self.quantity.unwrap_or(1)),
            billable: ActiveValue::Set(self.billable.unwrap_or(false)),
            charge_cents: ActiveValue::Set(self.charge_cents.unwrap_or(0)),
            metadata_json: ActiveValue::Set(self.metadata_json.or_else(|| Some(fake_json()))),
            occurred_at: ActiveValue::Set(
                self.occurred_at
                    .unwrap_or_else(|| chrono::Utc::now().into()),
            ),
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

#[must_use]
pub fn production_event() -> ProductionEventFactory {
    ProductionEventFactory::default()
}

#[must_use]
pub fn storage_usage_snapshot() -> StorageUsageSnapshotFactory {
    StorageUsageSnapshotFactory::default()
}

#[must_use]
pub fn action_usage_event() -> ActionUsageEventFactory {
    ActionUsageEventFactory::default()
}
