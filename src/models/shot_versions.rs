use loco_rs::prelude::*;
use serde::Deserialize;

pub use super::_entities::shot_versions::{ActiveModel, Column, Entity, Model};

/// Render states stored on `shot_versions.status`.
pub const STATUS_PENDING: &str = "pending";
pub const STATUS_QUEUED: &str = "queued";
pub const STATUS_RENDERING: &str = "rendering";
pub const STATUS_COMPLETED: &str = "completed";
pub const STATUS_FAILED: &str = "failed";

/// The form body for saving a version's prompt and renderer.
#[derive(Debug, Deserialize)]
pub struct ShotVersionParams {
    pub director_prompt: Option<String>,
    pub adapter_key: String,
}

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

    /// Create the `v{number}` folder that owns this version's renders.
    async fn after_save<C>(model: Model, db: &C, insert: bool) -> std::result::Result<Model, DbErr>
    where
        C: ConnectionTrait,
    {
        if insert {
            super::folders::Model::ensure_for_shot_version(db, &model)
                .await
                .map_err(|error| DbErr::Custom(error.to_string()))?;
        }
        Ok(model)
    }
}

impl Model {
    /// Find a shot version by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no version has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        let model = Entity::find().filter(Column::Uid.eq(uid)).one(db).await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// Find a version by public UID only when it belongs to the given shot.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the version is missing or
    /// belongs to another shot.
    pub async fn find_in_shot(
        db: &DatabaseConnection,
        shot_id: i64,
        uid: Uuid,
    ) -> ModelResult<Self> {
        Entity::find()
            .filter(Column::ShotId.eq(shot_id))
            .filter(Column::Uid.eq(uid))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Find a version by its number inside a shot.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the shot has no such version.
    pub async fn find_by_number(
        db: &DatabaseConnection,
        shot_id: i64,
        version_number: i64,
    ) -> ModelResult<Self> {
        let model = Entity::find()
            .filter(Column::ShotId.eq(shot_id))
            .filter(Column::VersionNumber.eq(version_number))
            .one(db)
            .await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// Save the director prompt and renderer for a version that has not
    /// rendered yet.
    ///
    /// A version is locked while it is queued or rendering, and a completed
    /// version is final. Create a new version to render again after success.
    ///
    /// # Errors
    /// Returns a validation error for an unsupported renderer, an oversized
    /// prompt, or a version that can no longer be edited; or a database error.
    pub async fn update_prompt_config(
        self,
        db: &DatabaseConnection,
        params: &ShotVersionParams,
    ) -> ModelResult<Self> {
        match self.status.as_str() {
            STATUS_QUEUED | STATUS_RENDERING => {
                return Err(crate::models::field_error("render", "in_progress"));
            }
            STATUS_COMPLETED => {
                return Err(crate::models::field_error("render", "completed"));
            }
            _ => {}
        }

        let adapter_key = params.adapter_key.trim();
        if !crate::render::supported_keys().contains(&adapter_key) {
            return Err(crate::models::field_error("adapter_key", "unsupported"));
        }

        let prompt = params
            .director_prompt
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        if prompt.is_some_and(|value| value.chars().count() > 8_000) {
            return Err(crate::models::field_error("director_prompt", "too_long"));
        }

        let previous_adapter = self.adapter_key.clone();
        let previous_profile = self.workflow_profile_key.clone();
        let profile = if previous_adapter.as_deref() == Some(adapter_key) {
            previous_profile
        } else {
            crate::render::default_profile_key(adapter_key).map(str::to_string)
        };

        let mut active = self.into_active_model();
        active.director_prompt = ActiveValue::Set(prompt.map(str::to_string));
        active.adapter_key = ActiveValue::Set(Some(adapter_key.to_string()));
        active.workflow_profile_key = ActiveValue::Set(profile);
        Ok(active.update(db).await?)
    }

    /// The folder that owns this version's rendered assets.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when the folder is missing, or a database
    /// error.
    pub async fn folder(&self, db: &DatabaseConnection) -> ModelResult<super::folders::Model> {
        super::folders::Model::find_for_shot_version(db, self.id).await
    }

    /// The shot this version belongs to.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn shot(&self, db: &DatabaseConnection) -> ModelResult<super::shots::Model> {
        self.find_related(super::shots::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// The camera preset version used by this shot version, when set.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn camera_preset_version(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Option<super::camera_preset_versions::Model>> {
        Ok(self
            .find_related(super::camera_preset_versions::Entity)
            .one(db)
            .await?)
    }

    /// The prompt preset version used by this shot version, when set.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn prompt_preset_version(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Option<super::prompt_preset_versions::Model>> {
        Ok(self
            .find_related(super::prompt_preset_versions::Entity)
            .one(db)
            .await?)
    }

    /// Outputs produced by this shot version.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn outputs(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::shot_version_outputs::Model>> {
        Ok(self
            .find_related(super::shot_version_outputs::Entity)
            .order_by_asc(super::shot_version_outputs::Column::Id)
            .all(db)
            .await?)
    }

    /// Asset versions referenced by this shot version.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn asset_versions(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::asset_versions::Model>> {
        let rows = super::asset_versions_shot_versions_link::Entity::find()
            .filter(super::asset_versions_shot_versions_link::Column::ShotVersionId.eq(self.id))
            .order_by_asc(super::asset_versions_shot_versions_link::Column::AssetVersionId)
            .find_with_related(super::asset_versions::Entity)
            .all(db)
            .await?;
        Ok(rows
            .into_iter()
            .flat_map(|(_, versions)| versions)
            .collect::<Vec<_>>())
    }

    /// Earlier outputs referenced by this shot version, e.g. continuity frames.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn reference_outputs(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::shot_version_outputs::Model>> {
        let rows = super::shot_version_outputs_shot_versions_link::Entity::find()
            .filter(
                super::shot_version_outputs_shot_versions_link::Column::ShotVersionId.eq(self.id),
            )
            .order_by_asc(
                super::shot_version_outputs_shot_versions_link::Column::ShotVersionOutputId,
            )
            .find_with_related(super::shot_version_outputs::Entity)
            .all(db)
            .await?;
        Ok(rows
            .into_iter()
            .flat_map(|(_, outputs)| outputs)
            .collect::<Vec<_>>())
    }
}

impl ActiveModel {}

impl Entity {}
