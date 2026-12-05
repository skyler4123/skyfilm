use loco_rs::prelude::*;

pub use super::_entities::shots::{ActiveModel, Column, Entity, Model};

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

    /// Create the shot's folder below the project's `Shots` folder.
    async fn after_save<C>(model: Model, db: &C, insert: bool) -> std::result::Result<Model, DbErr>
    where
        C: ConnectionTrait,
    {
        if insert {
            super::folders::Model::ensure_for_shot(db, &model)
                .await
                .map_err(|error| DbErr::Custom(error.to_string()))?;
        }
        Ok(model)
    }
}

impl Model {
    /// Find a shot by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no shot has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        let model = Entity::find().filter(Column::Uid.eq(uid)).one(db).await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// Find a shot by public UID only when it belongs to the given project.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the shot is missing or belongs
    /// to another project.
    pub async fn find_in_project(
        db: &DatabaseConnection,
        project_id: i64,
        uid: Uuid,
    ) -> ModelResult<Self> {
        Entity::find()
            .filter(Column::ProjectId.eq(project_id))
            .filter(Column::Uid.eq(uid))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Find a shot by its project-local code.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the project has no such shot.
    pub async fn find_by_code(
        db: &DatabaseConnection,
        project_id: i64,
        code: &str,
    ) -> ModelResult<Self> {
        let model = Entity::find()
            .filter(Column::ProjectId.eq(project_id))
            .filter(Column::Code.eq(code))
            .one(db)
            .await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// The project this shot belongs to.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn project(&self, db: &DatabaseConnection) -> ModelResult<super::projects::Model> {
        self.find_related(super::projects::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// The scene this shot is planned in, when assigned.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn scene(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Option<super::scenes::Model>> {
        Ok(self.find_related(super::scenes::Entity).one(db).await?)
    }

    /// The folder that owns this shot's media, below the project `Shots`
    /// folder.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when the folder is missing, or a database
    /// error.
    pub async fn folder(&self, db: &DatabaseConnection) -> ModelResult<super::folders::Model> {
        super::folders::Model::find_for_shot(db, self.id).await
    }

    /// All generation/render versions of this shot.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn versions(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::shot_versions::Model>> {
        Ok(self
            .find_related(super::shot_versions::Entity)
            .order_by_asc(super::shot_versions::Column::VersionNumber)
            .all(db)
            .await?)
    }

    /// The version currently active for this shot, if any.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the pointer references a
    /// version that no longer exists.
    pub async fn active_version(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Option<super::shot_versions::Model>> {
        match self.active_version_id {
            Some(version_id) => {
                let version = super::shot_versions::Entity::find_by_id(version_id)
                    .one(db)
                    .await?;
                version.ok_or(ModelError::EntityNotFound).map(Some)
            }
            None => Ok(None),
        }
    }

    /// Script elements adapted by this shot.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn script_elements(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::script_elements::Model>> {
        let rows = super::shots_script_elements_link::Entity::find()
            .filter(super::shots_script_elements_link::Column::ShotId.eq(self.id))
            .order_by_asc(super::shots_script_elements_link::Column::Position)
            .find_with_related(super::script_elements::Entity)
            .all(db)
            .await?;
        Ok(rows
            .into_iter()
            .flat_map(|(_, elements)| elements)
            .collect::<Vec<_>>())
    }

    /// Assets cast in this shot.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn assets(&self, db: &DatabaseConnection) -> ModelResult<Vec<super::assets::Model>> {
        let rows = super::assets_shots_link::Entity::find()
            .filter(super::assets_shots_link::Column::ShotId.eq(self.id))
            .order_by_asc(super::assets_shots_link::Column::AssetId)
            .find_with_related(super::assets::Entity)
            .all(db)
            .await?;
        Ok(rows
            .into_iter()
            .flat_map(|(_, assets)| assets)
            .collect::<Vec<_>>())
    }
}

impl ActiveModel {
    /// Set the active version for this shot.
    ///
    /// # Errors
    /// Returns an error when the version belongs to a different shot or the
    /// update fails.
    pub async fn activate_version(
        mut self,
        db: &DatabaseConnection,
        version: &super::shot_versions::Model,
    ) -> ModelResult<Model> {
        let shot_id = crate::models::persisted_id(&self.id)?;
        if version.shot_id != shot_id {
            return Err(ModelError::msg("shot version belongs to a different shot"));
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
