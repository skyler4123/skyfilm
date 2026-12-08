use loco_rs::prelude::*;
use serde::Deserialize;
use serde_json::Value;

pub use super::_entities::scene_versions::{ActiveModel, Column, Entity, Model};

/// The form body for creating or updating a scene version.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SceneVersionParams {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub shared_prompt: Option<String>,
    #[serde(default)]
    pub default_adapter_key: Option<String>,
    #[serde(default)]
    pub default_workflow_profile_key: Option<String>,
    #[serde(default)]
    pub default_ui_workflow_json: Option<Value>,
    #[serde(default)]
    pub default_api_workflow_json: Option<Value>,
    #[serde(default)]
    pub default_bindings_json: Option<Value>,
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
    /// Find a scene version by its public UID.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when no scene version has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        Entity::find()
            .filter(Column::Uid.eq(uid))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Find a scene version by UID inside one project.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when the version is missing or belongs to a
    /// scene in another project.
    pub async fn find_in_project(
        db: &DatabaseConnection,
        project_id: i64,
        uid: Uuid,
    ) -> ModelResult<Self> {
        let version = Self::find_by_uid(db, uid).await?;
        let scene = super::scenes::Entity::find_by_id(version.scene_id)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        if scene.project_id != project_id {
            return Err(ModelError::EntityNotFound);
        }
        Ok(version)
    }

    /// The scene this version belongs to.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn scene(&self, db: &DatabaseConnection) -> ModelResult<super::scenes::Model> {
        self.find_related(super::scenes::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// The latest scene version for a scene.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when the scene has no versions.
    pub async fn latest_for_scene(db: &DatabaseConnection, scene_id: i64) -> ModelResult<Self> {
        Entity::find()
            .filter(Column::SceneId.eq(scene_id))
            .order_by_desc(Column::VersionNumber)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// All versions of a scene, newest first.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn for_scene(db: &DatabaseConnection, scene_id: i64) -> ModelResult<Vec<Self>> {
        Ok(Entity::find()
            .filter(Column::SceneId.eq(scene_id))
            .order_by_desc(Column::VersionNumber)
            .all(db)
            .await?)
    }

    /// Create the next version of a scene.
    ///
    /// # Errors
    /// Returns a database error when the transaction fails.
    pub async fn create_next(
        db: &DatabaseConnection,
        scene: &super::scenes::Model,
        params: &SceneVersionParams,
    ) -> ModelResult<Self> {
        let txn = db.begin().await?;
        let latest = Entity::find()
            .filter(Column::SceneId.eq(scene.id))
            .order_by_desc(Column::VersionNumber)
            .one(&txn)
            .await?;
        let version_number = latest
            .as_ref()
            .map_or(1, |version| version.version_number + 1);
        let title = params.title.clone().unwrap_or_else(|| {
            latest
                .as_ref()
                .map_or_else(|| scene.slugline.clone(), |version| version.title.clone())
        });
        let shared_prompt = params.shared_prompt.clone().unwrap_or_else(|| {
            latest
                .as_ref()
                .map_or_else(String::new, |version| version.shared_prompt.clone())
        });
        let default_adapter_key = params.default_adapter_key.clone().or_else(|| {
            latest
                .as_ref()
                .and_then(|version| version.default_adapter_key.clone())
        });
        let default_workflow_profile_key =
            params.default_workflow_profile_key.clone().or_else(|| {
                latest
                    .as_ref()
                    .and_then(|version| version.default_workflow_profile_key.clone())
            });
        let default_ui_workflow_json = params.default_ui_workflow_json.clone().or_else(|| {
            latest
                .as_ref()
                .and_then(|version| version.default_ui_workflow_json.clone())
        });
        let default_api_workflow_json = params.default_api_workflow_json.clone().or_else(|| {
            latest
                .as_ref()
                .and_then(|version| version.default_api_workflow_json.clone())
        });
        let default_bindings_json = params.default_bindings_json.clone().or_else(|| {
            latest
                .as_ref()
                .and_then(|version| version.default_bindings_json.clone())
        });

        let version = ActiveModel {
            scene_id: ActiveValue::Set(scene.id),
            version_number: ActiveValue::Set(version_number),
            title: ActiveValue::Set(title),
            shared_prompt: ActiveValue::Set(shared_prompt),
            default_adapter_key: ActiveValue::Set(default_adapter_key),
            default_workflow_profile_key: ActiveValue::Set(default_workflow_profile_key),
            default_ui_workflow_json: ActiveValue::Set(default_ui_workflow_json),
            default_api_workflow_json: ActiveValue::Set(default_api_workflow_json),
            default_bindings_json: ActiveValue::Set(default_bindings_json),
            ..Default::default()
        }
        .insert(&txn)
        .await?;

        if let Some(latest) = &latest {
            for row in super::scene_version_characters::Entity::find()
                .filter(super::scene_version_characters::Column::SceneVersionId.eq(latest.id))
                .all(&txn)
                .await?
            {
                super::scene_version_characters::ActiveModel {
                    scene_version_id: ActiveValue::Set(version.id),
                    character_id: ActiveValue::Set(row.character_id),
                    alias: ActiveValue::Set(row.alias),
                    prompt_override: ActiveValue::Set(row.prompt_override),
                    sort_order: ActiveValue::Set(row.sort_order),
                    ..Default::default()
                }
                .insert(&txn)
                .await?;
            }
            for row in super::scene_version_locations::Entity::find()
                .filter(super::scene_version_locations::Column::SceneVersionId.eq(latest.id))
                .all(&txn)
                .await?
            {
                super::scene_version_locations::ActiveModel {
                    scene_version_id: ActiveValue::Set(version.id),
                    location_id: ActiveValue::Set(row.location_id),
                    prompt_override: ActiveValue::Set(row.prompt_override),
                    is_primary: ActiveValue::Set(row.is_primary),
                    sort_order: ActiveValue::Set(row.sort_order),
                    ..Default::default()
                }
                .insert(&txn)
                .await?;
            }
            for row in super::scene_version_images::Entity::find()
                .filter(super::scene_version_images::Column::SceneVersionId.eq(latest.id))
                .all(&txn)
                .await?
            {
                super::scene_version_images::ActiveModel {
                    scene_version_id: ActiveValue::Set(version.id),
                    image_id: ActiveValue::Set(row.image_id),
                    role_label: ActiveValue::Set(row.role_label),
                    sort_order: ActiveValue::Set(row.sort_order),
                    ..Default::default()
                }
                .insert(&txn)
                .await?;
            }
            for row in super::scene_version_audio_tracks::Entity::find()
                .filter(super::scene_version_audio_tracks::Column::SceneVersionId.eq(latest.id))
                .all(&txn)
                .await?
            {
                super::scene_version_audio_tracks::ActiveModel {
                    scene_version_id: ActiveValue::Set(version.id),
                    audio_track_id: ActiveValue::Set(row.audio_track_id),
                    role_label: ActiveValue::Set(row.role_label),
                    sort_order: ActiveValue::Set(row.sort_order),
                    ..Default::default()
                }
                .insert(&txn)
                .await?;
            }
        }

        txn.commit().await?;
        Ok(version)
    }

    /// Update a scene version's editable template fields.
    ///
    /// # Errors
    /// Returns a database error when the update fails.
    pub async fn update_template(
        self,
        db: &DatabaseConnection,
        params: &SceneVersionParams,
    ) -> ModelResult<Self> {
        let mut active = self.into_active_model();
        if let Some(title) = &params.title {
            active.title = ActiveValue::Set(title.clone());
        }
        if let Some(shared_prompt) = &params.shared_prompt {
            active.shared_prompt = ActiveValue::Set(shared_prompt.clone());
        }
        if let Some(adapter_key) = &params.default_adapter_key {
            active.default_adapter_key = ActiveValue::Set(Some(adapter_key.clone()));
        }
        if let Some(profile_key) = &params.default_workflow_profile_key {
            active.default_workflow_profile_key = ActiveValue::Set(Some(profile_key.clone()));
        }
        if let Some(value) = &params.default_ui_workflow_json {
            active.default_ui_workflow_json = ActiveValue::Set(Some(value.clone()));
        }
        if let Some(value) = &params.default_api_workflow_json {
            active.default_api_workflow_json = ActiveValue::Set(Some(value.clone()));
        }
        if let Some(value) = &params.default_bindings_json {
            active.default_bindings_json = ActiveValue::Set(Some(value.clone()));
        }
        Ok(active.update(db).await?)
    }

    /// Ensure this shot version has a binding for every scene-pool member of
    /// each kind. Existing bindings are preserved; a kind with at least one
    /// binding is left untouched so an artist can deliberately narrow a shot.
    ///
    /// # Errors
    /// Returns a database error when a binding cannot be created.
    pub async fn ensure_shot_bindings(
        &self,
        db: &DatabaseConnection,
        shot_version: &super::shot_versions::Model,
    ) -> ModelResult<()> {
        if shot_version.character_bindings(db).await?.is_empty() {
            for (pool, _) in self.character_pool(db).await? {
                super::shot_version_characters::Model::add(
                    db,
                    shot_version,
                    &pool,
                    None,
                    None,
                    None,
                )
                .await?;
            }
        }
        if shot_version.location_bindings(db).await?.is_empty() {
            for (pool, _) in self.location_pool(db).await? {
                super::shot_version_locations::Model::add(
                    db,
                    shot_version,
                    &pool,
                    None,
                    None,
                    None,
                )
                .await?;
            }
        }
        if shot_version.image_bindings(db).await?.is_empty() {
            for (pool, _) in self.image_pool(db).await? {
                super::shot_version_images::Model::add(db, shot_version, &pool, None, None).await?;
            }
        }
        if shot_version.audio_bindings(db).await?.is_empty() {
            for (pool, _) in self.audio_pool(db).await? {
                super::shot_version_audio_tracks::Model::add(db, shot_version, &pool, None, None)
                    .await?;
            }
        }
        Ok(())
    }

    /// Characters in this scene pool, with their aliases and overrides.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn character_pool(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<
        Vec<(
            super::scene_version_characters::Model,
            super::characters::Model,
        )>,
    > {
        Ok(super::scene_version_characters::Entity::find()
            .filter(super::scene_version_characters::Column::SceneVersionId.eq(self.id))
            .order_by_asc(super::scene_version_characters::Column::SortOrder)
            .order_by_asc(super::scene_version_characters::Column::Id)
            .find_with_related(super::characters::Entity)
            .all(db)
            .await?
            .into_iter()
            .filter_map(|(binding, mut characters)| {
                characters.pop().map(|character| (binding, character))
            })
            .collect())
    }

    /// Locations in this scene pool.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn location_pool(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<
        Vec<(
            super::scene_version_locations::Model,
            super::locations::Model,
        )>,
    > {
        Ok(super::scene_version_locations::Entity::find()
            .filter(super::scene_version_locations::Column::SceneVersionId.eq(self.id))
            .order_by_asc(super::scene_version_locations::Column::SortOrder)
            .order_by_asc(super::scene_version_locations::Column::Id)
            .find_with_related(super::locations::Entity)
            .all(db)
            .await?
            .into_iter()
            .filter_map(|(binding, mut locations)| {
                locations.pop().map(|location| (binding, location))
            })
            .collect())
    }

    /// Images in this scene pool.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn image_pool(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<(super::scene_version_images::Model, super::images::Model)>> {
        Ok(super::scene_version_images::Entity::find()
            .filter(super::scene_version_images::Column::SceneVersionId.eq(self.id))
            .order_by_asc(super::scene_version_images::Column::SortOrder)
            .order_by_asc(super::scene_version_images::Column::Id)
            .find_with_related(super::images::Entity)
            .all(db)
            .await?
            .into_iter()
            .filter_map(|(binding, mut images)| images.pop().map(|image| (binding, image)))
            .collect())
    }

    /// Audio tracks in this scene pool.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn audio_pool(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<
        Vec<(
            super::scene_version_audio_tracks::Model,
            super::audio_tracks::Model,
        )>,
    > {
        Ok(super::scene_version_audio_tracks::Entity::find()
            .filter(super::scene_version_audio_tracks::Column::SceneVersionId.eq(self.id))
            .order_by_asc(super::scene_version_audio_tracks::Column::SortOrder)
            .order_by_asc(super::scene_version_audio_tracks::Column::Id)
            .find_with_related(super::audio_tracks::Entity)
            .all(db)
            .await?
            .into_iter()
            .filter_map(|(binding, mut tracks)| tracks.pop().map(|track| (binding, track)))
            .collect())
    }

    /// Shot versions pinned to this scene version.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn shot_versions(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::shot_versions::Model>> {
        Ok(super::shot_versions::Entity::find()
            .filter(super::shot_versions::Column::SceneVersionId.eq(self.id))
            .order_by_asc(super::shot_versions::Column::ShotId)
            .order_by_asc(super::shot_versions::Column::VersionNumber)
            .all(db)
            .await?)
    }
}

impl ActiveModel {}

impl Entity {}
