use loco_rs::prelude::*;

pub use super::_entities::folders::{ActiveModel, Column, Entity, Model};

/// The display name of the root folder created for every project.
pub const DEFAULT_NAME: &str = "Files";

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
    /// Find a folder by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no folder has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        Entity::find()
            .filter(Column::Uid.eq(uid))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Find the single root folder owned by a project.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the project has no folder.
    /// Projects created before the one-folder invariant have no folder; reset
    /// the pre-release database rather than backfilling it.
    pub async fn find_for_project(db: &DatabaseConnection, project_id: i64) -> ModelResult<Self> {
        Entity::find()
            .filter(Column::ProjectId.eq(project_id))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// The project that owns this folder.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn project(&self, db: &DatabaseConnection) -> ModelResult<super::projects::Model> {
        self.find_related(super::projects::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Files directly in this folder, newest first.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn files(&self, db: &DatabaseConnection) -> ModelResult<Vec<super::files::Model>> {
        Ok(super::files::Entity::find()
            .filter(super::files::Column::FolderId.eq(self.id))
            .order_by_desc(super::files::Column::CreatedAt)
            .all(db)
            .await?)
    }
}

impl ActiveModel {}

impl Entity {}
