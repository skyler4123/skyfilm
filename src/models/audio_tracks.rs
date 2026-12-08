use loco_rs::prelude::*;
use serde::Deserialize;

pub use super::_entities::audio_tracks::{ActiveModel, Column, Entity, Model};

/// The form body for creating or updating an audio track.
#[derive(Debug, Clone, Deserialize)]
pub struct AudioTrackParams {
    pub name: String,
    #[serde(default)]
    pub file_uid: Option<Uuid>,
    #[serde(default)]
    pub transcript: Option<String>,
    #[serde(default)]
    pub prompt_hint: Option<String>,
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
    /// Find an audio track by its public UID.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when no track has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        Entity::find()
            .filter(Column::Uid.eq(uid))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Find an audio track by UID inside one project.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when the track is missing or belongs to
    /// another project.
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

    /// The project that owns this track.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn project(&self, db: &DatabaseConnection) -> ModelResult<super::projects::Model> {
        self.find_related(super::projects::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// The stored audio blob, when uploaded.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn file(&self, db: &DatabaseConnection) -> ModelResult<Option<super::files::Model>> {
        match self.file_id {
            Some(file_id) => Ok(super::files::Entity::find_by_id(file_id).one(db).await?),
            None => Ok(None),
        }
    }

    /// Create an audio track in a project.
    ///
    /// # Errors
    /// Returns a validation error for a bad name or wrong media kind, or a
    /// database error.
    pub async fn create(
        db: &DatabaseConnection,
        project: &super::projects::Model,
        params: &AudioTrackParams,
    ) -> ModelResult<Self> {
        let name = super::library::validate_name(&params.name)?;
        let file_id =
            super::library::resolve_file_uid(db, project.id, params.file_uid, "audio", "file_id")
                .await?;

        ActiveModel {
            project_id: ActiveValue::Set(project.id),
            name: ActiveValue::Set(name),
            file_id: ActiveValue::Set(file_id),
            transcript: ActiveValue::Set(params.transcript.clone().unwrap_or_default()),
            prompt_hint: ActiveValue::Set(params.prompt_hint.clone().unwrap_or_default()),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }

    /// Update an audio track.
    ///
    /// # Errors
    /// Returns a validation error for a bad name or wrong media kind, or a
    /// database error.
    pub async fn update(
        self,
        db: &DatabaseConnection,
        params: &AudioTrackParams,
    ) -> ModelResult<Self> {
        let name = super::library::validate_name(&params.name)?;
        let file_id = super::library::resolve_file_uid(
            db,
            self.project_id,
            params.file_uid,
            "audio",
            "file_id",
        )
        .await?;

        let mut active = self.into_active_model();
        active.name = ActiveValue::Set(name);
        active.file_id = ActiveValue::Set(file_id);
        active.transcript = ActiveValue::Set(params.transcript.clone().unwrap_or_default());
        active.prompt_hint = ActiveValue::Set(params.prompt_hint.clone().unwrap_or_default());
        Ok(active.update(db).await?)
    }

    /// Delete an audio track that is not used by a scene pool or shot binding.
    ///
    /// # Errors
    /// Returns a validation error when the track is in use, or a database
    /// error.
    pub async fn delete(self, db: &DatabaseConnection) -> ModelResult<()> {
        let (scenes, shots) = self.usage(db).await?;
        if scenes > 0 || shots > 0 {
            return Err(crate::models::field_error("audio_track", "in_use"));
        }
        self.into_active_model().delete(db).await?;
        Ok(())
    }

    /// Count scene pools and shot bindings that use this track.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn usage(&self, db: &DatabaseConnection) -> ModelResult<(u64, u64)> {
        let scene = super::scene_version_audio_tracks::Entity::find()
            .filter(super::scene_version_audio_tracks::Column::AudioTrackId.eq(self.id))
            .count(db)
            .await?;
        let pool_ids = super::scene_version_audio_tracks::Entity::find()
            .filter(super::scene_version_audio_tracks::Column::AudioTrackId.eq(self.id))
            .all(db)
            .await?
            .into_iter()
            .map(|row| row.id)
            .collect::<Vec<_>>();
        let shot = if pool_ids.is_empty() {
            0
        } else {
            super::shot_version_audio_tracks::Entity::find()
                .filter(
                    super::shot_version_audio_tracks::Column::SceneVersionAudioTrackId
                        .is_in(pool_ids),
                )
                .count(db)
                .await?
        };
        Ok((scene, shot))
    }
}

impl ActiveModel {}

impl Entity {}
