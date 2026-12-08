use loco_rs::prelude::*;
use serde::Deserialize;

pub use super::_entities::scenes::{ActiveModel, Column, Entity, Model};

/// The form body for creating a scene on the project dashboard.
#[derive(Debug, Deserialize)]
pub struct SceneParams {
    pub slugline: String,
    pub summary: Option<String>,
}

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

    /// Shots planned for this scene, in call order.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn shots(&self, db: &DatabaseConnection) -> ModelResult<Vec<super::shots::Model>> {
        Ok(self
            .find_related(super::shots::Entity)
            .order_by_asc(super::shots::Column::CallOrder)
            .order_by_asc(super::shots::Column::Code)
            .all(db)
            .await?)
    }

    /// Scene versions for this scene, newest first.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn versions(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::scene_versions::Model>> {
        Ok(self
            .find_related(super::scene_versions::Entity)
            .order_by_desc(super::scene_versions::Column::VersionNumber)
            .all(db)
            .await?)
    }

    /// The latest scene version, when one exists.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn latest_version(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Option<super::scene_versions::Model>> {
        Ok(super::scene_versions::Entity::find()
            .filter(super::scene_versions::Column::SceneId.eq(self.id))
            .order_by_desc(super::scene_versions::Column::VersionNumber)
            .one(db)
            .await?)
    }

    /// Create a scene together with its first shot and first shot version.
    ///
    /// Skyfilm's current artist dashboard has one shot per scene. The scene
    /// number is allocated inside the transaction, and the shot folder and
    /// version folder are created by the existing model hooks on the same
    /// transaction connection.
    ///
    /// # Errors
    /// Returns a validation error for an empty or oversized slugline/summary,
    /// or a database error when the transaction fails.
    pub async fn create_with_shot_and_version(
        db: &DatabaseConnection,
        project: &super::projects::Model,
        params: &SceneParams,
    ) -> ModelResult<(Self, super::shots::Model, super::shot_versions::Model)> {
        Self::create_with_shot_and_version_and_defaults(
            db,
            project,
            params,
            &crate::render::NewVersionDefaults::default(),
        )
        .await
    }

    /// Create a scene plus its first shot and version with explicit renderer
    /// defaults.
    ///
    /// # Errors
    /// Returns a validation error for an empty or oversized slugline/summary,
    /// or a database error when the transaction fails.
    pub async fn create_with_shot_and_version_and_defaults(
        db: &DatabaseConnection,
        project: &super::projects::Model,
        params: &SceneParams,
        defaults: &crate::render::NewVersionDefaults,
    ) -> ModelResult<(Self, super::shots::Model, super::shot_versions::Model)> {
        let slugline = params.slugline.trim();
        if slugline.is_empty() {
            return Err(crate::models::field_error("slugline", "required"));
        }
        if slugline.chars().count() > 200 {
            return Err(crate::models::field_error("slugline", "too_long"));
        }

        let summary = params
            .summary
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        if summary.is_some_and(|value| value.chars().count() > 2_000) {
            return Err(crate::models::field_error("summary", "too_long"));
        }

        let txn = db.begin().await?;

        let latest = Entity::find()
            .filter(Column::ProjectId.eq(project.id))
            .order_by_desc(Column::SceneNumber)
            .one(&txn)
            .await?;
        let scene_number = latest.map_or(1, |scene| scene.scene_number + 1);

        let scene = ActiveModel {
            project_id: ActiveValue::Set(project.id),
            scene_number: ActiveValue::Set(scene_number),
            slugline: ActiveValue::Set(slugline.to_string()),
            summary: ActiveValue::Set(summary.map(str::to_string)),
            position: ActiveValue::Set(scene_number),
            status: ActiveValue::Set("draft".to_string()),
            ..Default::default()
        }
        .insert(&txn)
        .await?;

        let scene_version = super::scene_versions::ActiveModel {
            scene_id: ActiveValue::Set(scene.id),
            version_number: ActiveValue::Set(1),
            title: ActiveValue::Set(slugline.to_string()),
            shared_prompt: ActiveValue::Set(String::new()),
            default_adapter_key: ActiveValue::Set(Some(defaults.adapter_key.clone())),
            default_workflow_profile_key: ActiveValue::Set(defaults.workflow_profile_key.clone()),
            ..Default::default()
        }
        .insert(&txn)
        .await?;

        let shot = super::shots::ActiveModel {
            project_id: ActiveValue::Set(project.id),
            scene_id: ActiveValue::Set(Some(scene.id)),
            code: ActiveValue::Set(format!("SH-{scene_number:03}")),
            title: ActiveValue::Set(slugline.to_string()),
            call_order: ActiveValue::Set(scene_number),
            status: ActiveValue::Set("draft".to_string()),
            ..Default::default()
        }
        .insert(&txn)
        .await?;

        let version = super::shot_versions::ActiveModel {
            shot_id: ActiveValue::Set(shot.id),
            scene_version_id: ActiveValue::Set(Some(scene_version.id)),
            version_number: ActiveValue::Set(1),
            adapter_key: ActiveValue::Set(Some(defaults.adapter_key.clone())),
            workflow_profile_key: ActiveValue::Set(defaults.workflow_profile_key.clone()),
            director_prompt: ActiveValue::Set(defaults.director_prompt.clone()),
            status: ActiveValue::Set(super::shot_versions::STATUS_PENDING.to_string()),
            ..Default::default()
        }
        .insert(&txn)
        .await?;

        txn.commit().await?;
        Ok((scene, shot, version))
    }
}

impl ActiveModel {}

impl Entity {}
