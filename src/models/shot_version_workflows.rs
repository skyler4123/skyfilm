use loco_rs::prelude::*;
use serde_json::Value;
use sha2::{Digest, Sha256};

pub use super::_entities::shot_version_workflows::{ActiveModel, Column, Entity, Model};

/// Provenance for a shot workflow.
pub const ORIGIN_BUNDLED: &str = "bundled";
pub const ORIGIN_SCENE: &str = "scene";
pub const ORIGIN_SYNCED: &str = "synced";
pub const ORIGIN_MANUAL: &str = "manual";

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        let mut this = self;
        if insert {
            crate::models::assign_uid(&mut this.uid);
        } else if this.updated_at.is_unchanged() {
            this.updated_at = ActiveValue::Set(chrono::Utc::now().into());
        }
        Ok(this)
    }
}

impl Model {
    /// Find the workflow attached to a shot version.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn find_for_shot_version(
        db: &DatabaseConnection,
        shot_version_id: i64,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::ShotVersionId.eq(shot_version_id))
            .one(db)
            .await?)
    }

    /// Find or create the workflow row for a shot version.
    ///
    /// # Errors
    /// Returns a database error when the insert fails.
    pub async fn ensure_for_shot_version(
        db: &DatabaseConnection,
        version: &super::shot_versions::Model,
    ) -> ModelResult<Self> {
        if let Some(workflow) = Self::find_for_shot_version(db, version.id).await? {
            return Ok(workflow);
        }
        ActiveModel {
            shot_version_id: ActiveValue::Set(version.id),
            adapter_key: ActiveValue::Set(version.adapter_key.clone()),
            origin: ActiveValue::Set(ORIGIN_BUNDLED.to_string()),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }

    /// Store only the binding map, preserving the workflow JSON and origin.
    ///
    /// # Errors
    /// Returns a database error when the update fails.
    pub async fn save_bindings(
        self,
        db: &DatabaseConnection,
        bindings: Value,
    ) -> ModelResult<Self> {
        let mut active = self.into_active_model();
        active.bindings_json = ActiveValue::Set(Some(bindings));
        Ok(active.update(db).await?)
    }

    /// Store a UI-format workflow and mark the executable API JSON stale.
    ///
    /// # Errors
    /// Returns a database error when the update fails.
    pub async fn save_ui(self, db: &DatabaseConnection, ui: Value) -> ModelResult<Self> {
        let mut active = self.into_active_model();
        active.ui_workflow_json = ActiveValue::Set(Some(ui));
        active.api_stale = ActiveValue::Set(true);
        active.origin = ActiveValue::Set(ORIGIN_SYNCED.to_string());
        active.ui_synced_at = ActiveValue::Set(Some(chrono::Utc::now().into()));
        active.last_synced_at = ActiveValue::Set(Some(chrono::Utc::now().into()));
        Ok(active.update(db).await?)
    }

    /// Store an executable API-format workflow and clear the stale flag.
    ///
    /// # Errors
    /// Returns a database error when the update fails.
    pub async fn save_api(self, db: &DatabaseConnection, api: Value) -> ModelResult<Self> {
        let hash = workflow_hash(&api);
        let mut active = self.into_active_model();
        active.api_workflow_json = ActiveValue::Set(Some(api));
        active.api_stale = ActiveValue::Set(false);
        active.origin = ActiveValue::Set(ORIGIN_SYNCED.to_string());
        active.workflow_hash = ActiveValue::Set(Some(hash));
        active.api_synced_at = ActiveValue::Set(Some(chrono::Utc::now().into()));
        active.last_synced_at = ActiveValue::Set(Some(chrono::Utc::now().into()));
        Ok(active.update(db).await?)
    }

    /// Store both UI and executable API workflows in one update.
    ///
    /// # Errors
    /// Returns a database error when the update fails.
    pub async fn save_both(
        self,
        db: &DatabaseConnection,
        ui: Value,
        api: Value,
    ) -> ModelResult<Self> {
        let hash = workflow_hash(&api);
        let now = chrono::Utc::now();
        let mut active = self.into_active_model();
        active.ui_workflow_json = ActiveValue::Set(Some(ui));
        active.api_workflow_json = ActiveValue::Set(Some(api));
        active.api_stale = ActiveValue::Set(false);
        active.origin = ActiveValue::Set(ORIGIN_SYNCED.to_string());
        active.workflow_hash = ActiveValue::Set(Some(hash));
        active.ui_synced_at = ActiveValue::Set(Some(now.into()));
        active.api_synced_at = ActiveValue::Set(Some(now.into()));
        active.last_synced_at = ActiveValue::Set(Some(now.into()));
        Ok(active.update(db).await?)
    }

    /// Set the stored template values without changing provenance.
    ///
    /// # Errors
    /// Returns a database error when the update fails.
    pub async fn store_template(
        self,
        db: &DatabaseConnection,
        adapter_key: Option<String>,
        origin: &str,
        ui: Option<Value>,
        api: Option<Value>,
        bindings: Option<Value>,
    ) -> ModelResult<Self> {
        let hash = api.as_ref().map(workflow_hash);
        let mut active = self.into_active_model();
        active.adapter_key = ActiveValue::Set(adapter_key);
        active.origin = ActiveValue::Set(origin.to_string());
        active.ui_workflow_json = ActiveValue::Set(ui);
        active.api_workflow_json = ActiveValue::Set(api);
        active.bindings_json = ActiveValue::Set(bindings);
        active.api_stale = ActiveValue::Set(false);
        active.workflow_hash = ActiveValue::Set(hash);
        Ok(active.update(db).await?)
    }
}

/// Stable SHA-256 of a workflow JSON document.
#[must_use]
pub fn workflow_hash(value: &Value) -> String {
    let bytes = serde_json::to_vec(value).unwrap_or_default();
    let digest = Sha256::digest(bytes);
    format!("{digest:x}")
}

impl ActiveModel {}

impl Entity {}
