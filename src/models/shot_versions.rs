use loco_rs::prelude::*;

pub use super::_entities::shot_versions::{ActiveModel, Column, Entity, Model};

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
    /// Find a shot version by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no version has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        let model = Entity::find().filter(Column::Uid.eq(uid)).one(db).await?;
        model.ok_or(ModelError::EntityNotFound)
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
