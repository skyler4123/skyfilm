use loco_rs::prelude::*;

pub use super::_entities::projects::{ActiveModel, Column, Entity, Model};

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
    /// Find a project by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no project has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        let model = Entity::find().filter(Column::Uid.eq(uid)).one(db).await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// The organization that owns this project, when scoped to one.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn organization(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Option<super::organizations::Model>> {
        Ok(self
            .find_related(super::organizations::Entity)
            .one(db)
            .await?)
    }

    /// Scenes in this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn scenes(&self, db: &DatabaseConnection) -> ModelResult<Vec<super::scenes::Model>> {
        Ok(self.find_related(super::scenes::Entity).all(db).await?)
    }

    /// Script elements in this project.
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

    /// Reusable assets in this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn assets(&self, db: &DatabaseConnection) -> ModelResult<Vec<super::assets::Model>> {
        Ok(self.find_related(super::assets::Entity).all(db).await?)
    }

    /// Camera presets available to this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn camera_presets(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::camera_presets::Model>> {
        Ok(self
            .find_related(super::camera_presets::Entity)
            .all(db)
            .await?)
    }

    /// Prompt presets available to this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn prompt_presets(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::prompt_presets::Model>> {
        Ok(self
            .find_related(super::prompt_presets::Entity)
            .all(db)
            .await?)
    }

    /// Shots in this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn shots(&self, db: &DatabaseConnection) -> ModelResult<Vec<super::shots::Model>> {
        Ok(self.find_related(super::shots::Entity).all(db).await?)
    }

    /// Render adapter configurations scoped to this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn render_adapter_configs(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::render_adapter_configs::Model>> {
        Ok(self
            .find_related(super::render_adapter_configs::Entity)
            .all(db)
            .await?)
    }

    /// Production events recorded for this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn production_events(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::production_events::Model>> {
        Ok(self
            .find_related(super::production_events::Entity)
            .all(db)
            .await?)
    }

    /// Storage usage snapshots for this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn storage_usage_snapshots(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::storage_usage_snapshots::Model>> {
        Ok(self
            .find_related(super::storage_usage_snapshots::Entity)
            .all(db)
            .await?)
    }

    /// Action usage events for this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn action_usage_events(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::action_usage_events::Model>> {
        Ok(self
            .find_related(super::action_usage_events::Entity)
            .all(db)
            .await?)
    }
}

impl ActiveModel {}

impl Entity {}
