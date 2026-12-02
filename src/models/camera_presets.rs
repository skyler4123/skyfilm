use loco_rs::prelude::*;

pub use super::_entities::camera_presets::{ActiveModel, Column, Entity, Model};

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
    /// Find a camera preset by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no preset has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        let model = Entity::find().filter(Column::Uid.eq(uid)).one(db).await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// The project this preset is scoped to, or `None` for a global preset.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn project(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Option<super::projects::Model>> {
        Ok(self.find_related(super::projects::Entity).one(db).await?)
    }

    /// All versions of this preset.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn versions(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::camera_preset_versions::Model>> {
        Ok(self
            .find_related(super::camera_preset_versions::Entity)
            .order_by_asc(super::camera_preset_versions::Column::VersionNumber)
            .all(db)
            .await?)
    }

    /// The version currently active for this preset, if any.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the pointer references a
    /// version that no longer exists.
    pub async fn active_version(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Option<super::camera_preset_versions::Model>> {
        match self.active_version_id {
            Some(version_id) => {
                let version = super::camera_preset_versions::Entity::find_by_id(version_id)
                    .one(db)
                    .await?;
                version.ok_or(ModelError::EntityNotFound).map(Some)
            }
            None => Ok(None),
        }
    }
}

impl ActiveModel {
    /// Set the active version for this preset.
    ///
    /// # Errors
    /// Returns an error when the version belongs to a different preset or the
    /// update fails.
    pub async fn activate_version(
        mut self,
        db: &DatabaseConnection,
        version: &super::camera_preset_versions::Model,
    ) -> ModelResult<Model> {
        let preset_id = crate::models::persisted_id(&self.id)?;
        if version.camera_preset_id != preset_id {
            return Err(ModelError::msg(
                "camera preset version belongs to a different preset",
            ));
        }
        self.active_version_id = ActiveValue::Set(Some(version.id));
        self.update(db).await.map_err(ModelError::from)
    }

    /// Clear the active version pointer.
    ///
    /// # Errors
    /// Returns a database error when the update fails.
    pub async fn deactivate_version(mut self, db: &DatabaseConnection) -> ModelResult<Model> {
        self.active_version_id = ActiveValue::Set(None);
        self.update(db).await.map_err(ModelError::from)
    }
}

impl Entity {}
