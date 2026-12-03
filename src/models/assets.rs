use loco_rs::prelude::*;

pub use super::_entities::assets::{ActiveModel, Column, Entity, Model};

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
    /// Find an asset by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no asset has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        let model = Entity::find().filter(Column::Uid.eq(uid)).one(db).await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// The project this asset belongs to.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn project(&self, db: &DatabaseConnection) -> ModelResult<super::projects::Model> {
        self.find_related(super::projects::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// All versions of this asset.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn versions(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::asset_versions::Model>> {
        Ok(self
            .find_related(super::asset_versions::Entity)
            .order_by_asc(super::asset_versions::Column::VersionNumber)
            .all(db)
            .await?)
    }

    /// The version currently locked for this asset, if any.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the pointer references a
    /// version that no longer exists.
    pub async fn locked_version(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Option<super::asset_versions::Model>> {
        match self.locked_version_id {
            Some(version_id) => {
                let version = super::asset_versions::Entity::find_by_id(version_id)
                    .one(db)
                    .await?;
                version.ok_or(ModelError::EntityNotFound).map(Some)
            }
            None => Ok(None),
        }
    }

    /// Script elements that use this asset as their character reference.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn script_elements(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::script_elements::Model>> {
        Ok(self
            .find_related(super::script_elements::Entity)
            .all(db)
            .await?)
    }

    /// Shots that cast this asset.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn shots(&self, db: &DatabaseConnection) -> ModelResult<Vec<super::shots::Model>> {
        let rows = super::assets_shots_link::Entity::find()
            .filter(super::assets_shots_link::Column::AssetId.eq(self.id))
            .order_by_asc(super::assets_shots_link::Column::ShotId)
            .find_with_related(super::shots::Entity)
            .all(db)
            .await?;
        Ok(rows
            .into_iter()
            .flat_map(|(_, shots)| shots)
            .collect::<Vec<_>>())
    }
}

impl ActiveModel {
    /// Lock this asset to one of its versions.
    ///
    /// # Errors
    /// Returns an error when the version belongs to a different asset or the
    /// update fails.
    pub async fn lock_version(
        mut self,
        db: &DatabaseConnection,
        version: &super::asset_versions::Model,
    ) -> ModelResult<Model> {
        let asset_id = crate::models::persisted_id(&self.id)?;
        if version.asset_id != asset_id {
            return Err(ModelError::msg(
                "asset version belongs to a different asset",
            ));
        }
        self.locked_version_id = ActiveValue::Set(Some(version.id));
        self.update(db).await.map_err(ModelError::from)
    }

    /// Clear the locked version pointer.
    ///
    /// # Errors
    /// Returns a database error when the update fails.
    pub async fn unlock_version(mut self, db: &DatabaseConnection) -> ModelResult<Model> {
        self.locked_version_id = ActiveValue::Set(None);
        self.update(db).await.map_err(ModelError::from)
    }
}

impl Entity {}
