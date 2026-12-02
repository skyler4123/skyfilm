use loco_rs::prelude::*;

pub use super::_entities::asset_versions::{ActiveModel, Column, Entity, Model};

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
    /// Find an asset version by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no version has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        let model = Entity::find().filter(Column::Uid.eq(uid)).one(db).await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// Find a version by its number inside an asset.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the asset has no such version.
    pub async fn find_by_number(
        db: &DatabaseConnection,
        asset_id: i64,
        version_number: i64,
    ) -> ModelResult<Self> {
        let model = Entity::find()
            .filter(Column::AssetId.eq(asset_id))
            .filter(Column::VersionNumber.eq(version_number))
            .one(db)
            .await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// The asset this version belongs to.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn asset(&self, db: &DatabaseConnection) -> ModelResult<super::assets::Model> {
        self.find_related(super::assets::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Shot versions that reference this asset version.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn shot_versions(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::shot_versions::Model>> {
        let rows = super::asset_versions_shot_versions_link::Entity::find()
            .filter(super::asset_versions_shot_versions_link::Column::AssetVersionId.eq(self.id))
            .order_by_asc(super::asset_versions_shot_versions_link::Column::ShotVersionId)
            .find_with_related(super::shot_versions::Entity)
            .all(db)
            .await?;
        Ok(rows
            .into_iter()
            .flat_map(|(_, versions)| versions)
            .collect::<Vec<_>>())
    }
}

impl ActiveModel {}

impl Entity {}
