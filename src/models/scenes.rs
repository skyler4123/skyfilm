use loco_rs::prelude::*;

pub use super::_entities::scenes::{ActiveModel, Column, Entity, Model};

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
    /// Find a scene by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no scene has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        let model = Entity::find().filter(Column::Uid.eq(uid)).one(db).await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// Find a scene by its number inside a project.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the project has no such scene.
    pub async fn find_by_number(
        db: &DatabaseConnection,
        project_id: i64,
        scene_number: i64,
    ) -> ModelResult<Self> {
        let model = Entity::find()
            .filter(Column::ProjectId.eq(project_id))
            .filter(Column::SceneNumber.eq(scene_number))
            .one(db)
            .await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// The project this scene belongs to.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn project(&self, db: &DatabaseConnection) -> ModelResult<super::projects::Model> {
        self.find_related(super::projects::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Script elements in this scene.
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

    /// Shots planned for this scene.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn shots(&self, db: &DatabaseConnection) -> ModelResult<Vec<super::shots::Model>> {
        Ok(self.find_related(super::shots::Entity).all(db).await?)
    }
}

impl ActiveModel {}

impl Entity {}
