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

    /// Create the next version of this shot.
    ///
    /// The newest version's prompt and renderer configuration are copied so
    /// the artist can iterate from the last attempt. The new version starts
    /// as `pending`.
    ///
    /// # Errors
    /// Returns a database error when the transaction fails.
    pub async fn create_next_version(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<super::shot_versions::Model> {
        self.create_next_version_with_defaults(db, &crate::render::NewVersionDefaults::default())
            .await
    }

    /// Create the next version, applying renderer defaults when the previous
    /// version used a different renderer.
    ///
    /// The prompt is copied only when the previous version used the same
    /// adapter. Switching renderers should not carry a prompt written for a
    /// different model into the new render.
    ///
    /// # Errors
    /// Returns a database error when the transaction fails.
    pub async fn create_next_version_with_defaults(
        &self,
        db: &DatabaseConnection,
        defaults: &crate::render::NewVersionDefaults,
    ) -> ModelResult<super::shot_versions::Model> {
        let txn = db.begin().await?;

        let latest = super::shot_versions::Entity::find()
            .filter(super::shot_versions::Column::ShotId.eq(self.id))
            .order_by_desc(super::shot_versions::Column::VersionNumber)
            .one(&txn)
            .await?;

        let version_number = latest
            .as_ref()
            .map_or(1, |version| version.version_number + 1);
        let scene_version_id = match self.scene_id {
            Some(scene_id) => super::scene_versions::Entity::find()
                .filter(super::scene_versions::Column::SceneId.eq(scene_id))
                .order_by_desc(super::scene_versions::Column::VersionNumber)
                .one(&txn)
                .await?
                .map(|version| version.id),
            None => latest.as_ref().and_then(|version| version.scene_version_id),
        };
        let copy_prompt = latest.as_ref().is_some_and(|version| {
            version.adapter_key.as_deref() == Some(defaults.adapter_key.as_str())
        });
        let (
            workflow_profile_key,
            director_prompt,
            compiled_prompt,
            negative_prompt,
            script_snapshot,
            render_params_json,
        ) = match latest {
            Some(ref version) => (
                if copy_prompt {
                    version
                        .workflow_profile_key
                        .clone()
                        .or_else(|| defaults.workflow_profile_key.clone())
                } else {
                    defaults.workflow_profile_key.clone()
                },
                if copy_prompt {
                    version.director_prompt.clone()
                } else {
                    defaults.director_prompt.clone()
                },
                version.compiled_prompt.clone(),
                version.negative_prompt.clone(),
                version.script_snapshot.clone(),
                version.render_params_json.clone(),
            ),
            None => (
                defaults.workflow_profile_key.clone(),
                defaults.director_prompt.clone(),
                None,
                None,
                None,
                None,
            ),
        };

        let version = super::shot_versions::ActiveModel {
            shot_id: ActiveValue::Set(self.id),
            scene_version_id: ActiveValue::Set(scene_version_id),
            version_number: ActiveValue::Set(version_number),
            adapter_key: ActiveValue::Set(Some(defaults.adapter_key.clone())),
            workflow_profile_key: ActiveValue::Set(workflow_profile_key),
            director_prompt: ActiveValue::Set(director_prompt),
            compiled_prompt: ActiveValue::Set(compiled_prompt),
            negative_prompt: ActiveValue::Set(negative_prompt),
            script_snapshot: ActiveValue::Set(script_snapshot),
            render_params_json: ActiveValue::Set(render_params_json),
            status: ActiveValue::Set(super::shot_versions::STATUS_PENDING.to_string()),
            progress: ActiveValue::Set(0),
            ..Default::default()
        }
        .insert(&txn)
        .await?;

        if let Some(latest) = &latest {
            if let Some(workflow) = super::shot_version_workflows::Entity::find()
                .filter(super::shot_version_workflows::Column::ShotVersionId.eq(latest.id))
                .one(&txn)
                .await?
            {
                super::shot_version_workflows::ActiveModel {
                    shot_version_id: ActiveValue::Set(version.id),
                    adapter_key: ActiveValue::Set(workflow.adapter_key),
                    origin: ActiveValue::Set(workflow.origin),
                    ui_workflow_json: ActiveValue::Set(workflow.ui_workflow_json),
                    api_workflow_json: ActiveValue::Set(workflow.api_workflow_json),
                    bindings_json: ActiveValue::Set(workflow.bindings_json),
                    api_stale: ActiveValue::Set(workflow.api_stale),
                    workflow_hash: ActiveValue::Set(workflow.workflow_hash),
                    ..Default::default()
                }
                .insert(&txn)
                .await?;
            }
        }

        txn.commit().await?;
        Ok(version)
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

    /// Characters cast in this shot.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn characters(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::characters::Model>> {
        let mut characters = Vec::new();
        for version in self.versions(db).await? {
            for (binding, mut pool_rows) in super::shot_version_characters::Entity::find()
                .filter(super::shot_version_characters::Column::ShotVersionId.eq(version.id))
                .find_with_related(super::scene_version_characters::Entity)
                .all(db)
                .await?
            {
                let _ = binding;
                let Some(pool_row) = pool_rows.pop() else {
                    continue;
                };
                if let Some(character) =
                    super::characters::Entity::find_by_id(pool_row.character_id)
                        .one(db)
                        .await?
                {
                    characters.push(character);
                }
            }
        }
        characters.sort_by_key(|character| character.id);
        characters.dedup_by_key(|character| character.id);
        Ok(characters)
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
