use loco_rs::prelude::*;

pub use super::_entities::shot_version_outputs_shot_versions_link::{
    ActiveModel, Column, Entity, Model,
};

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        let mut this = self;
        if !insert && this.updated_at.is_unchanged() {
            this.updated_at = ActiveValue::Set(chrono::Utc::now().into());
        }
        Ok(this)
    }
}

impl Model {
    /// Reference an earlier output from a downstream shot version.
    ///
    /// # Errors
    /// Returns a database error when the pair already exists or a foreign key
    /// is invalid.
    pub async fn link(
        db: &DatabaseConnection,
        shot_version_output_id: i64,
        shot_version_id: i64,
        slot_name: String,
        metadata_json: Option<serde_json::Value>,
    ) -> ModelResult<Self> {
        ActiveModel {
            shot_version_output_id: ActiveValue::Set(shot_version_output_id),
            shot_version_id: ActiveValue::Set(shot_version_id),
            slot_name: ActiveValue::Set(slot_name),
            metadata_json: ActiveValue::Set(metadata_json),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }

    /// The output side of this link.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn shot_version_output(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<super::shot_version_outputs::Model> {
        self.find_related(super::shot_version_outputs::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// The shot version side of this link.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn shot_version(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<super::shot_versions::Model> {
        self.find_related(super::shot_versions::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }
}

impl ActiveModel {}

impl Entity {}
