use loco_rs::prelude::*;

pub use super::_entities::prompt_preset_versions::{ActiveModel, Column, Entity, Model};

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
    /// Find a prompt preset version by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no version has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        let model = Entity::find().filter(Column::Uid.eq(uid)).one(db).await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// Find a version by its number inside a preset.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the preset has no such version.
    pub async fn find_by_number(
        db: &DatabaseConnection,
        prompt_preset_id: i64,
        version_number: i64,
    ) -> ModelResult<Self> {
        let model = Entity::find()
            .filter(Column::PromptPresetId.eq(prompt_preset_id))
            .filter(Column::VersionNumber.eq(version_number))
            .one(db)
            .await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// The prompt preset this version belongs to.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn prompt_preset(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<super::prompt_presets::Model> {
        self.find_related(super::prompt_presets::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Shot versions that use this prompt preset version.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn shot_versions(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::shot_versions::Model>> {
        Ok(self
            .find_related(super::shot_versions::Entity)
            .all(db)
            .await?)
    }
}

impl ActiveModel {}

impl Entity {}
