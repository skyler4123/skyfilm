use loco_rs::prelude::*;

pub use super::_entities::scene_version_audio_tracks::{ActiveModel, Column, Entity, Model};

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        let mut this = self;
        if !insert && this.updated_at.is_unchanged() {
            this.updated_at = ActiveValue::Set(chrono::Utc::now().into());
        }
        Ok(this)
    }
}

impl Model {
    /// Add an audio track to a scene pool.
    ///
    /// # Errors
    /// Returns a database error when the insert fails.
    pub async fn add(
        db: &DatabaseConnection,
        scene_version: &super::scene_versions::Model,
        track: &super::audio_tracks::Model,
        role_label: Option<String>,
        sort_order: Option<i64>,
    ) -> ModelResult<Self> {
        if let Some(existing) = Entity::find()
            .filter(Column::SceneVersionId.eq(scene_version.id))
            .filter(Column::AudioTrackId.eq(track.id))
            .one(db)
            .await?
        {
            return Ok(existing);
        }
        let count = Entity::find()
            .filter(Column::SceneVersionId.eq(scene_version.id))
            .count(db)
            .await?;
        ActiveModel {
            scene_version_id: ActiveValue::Set(scene_version.id),
            audio_track_id: ActiveValue::Set(track.id),
            role_label: ActiveValue::Set(role_label.unwrap_or_else(|| "ambience".to_string())),
            sort_order: ActiveValue::Set(sort_order.unwrap_or(i64::try_from(count).unwrap_or(0))),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }

    /// Update a pool member's role or order.
    ///
    /// # Errors
    /// Returns a database error when the update fails.
    pub async fn update_member(
        self,
        db: &DatabaseConnection,
        role_label: Option<String>,
        sort_order: Option<i64>,
    ) -> ModelResult<Self> {
        let mut active = self.into_active_model();
        if let Some(role_label) = role_label {
            active.role_label = ActiveValue::Set(role_label);
        }
        if let Some(sort_order) = sort_order {
            active.sort_order = ActiveValue::Set(sort_order);
        }
        Ok(active.update(db).await?)
    }

    /// Remove an audio track from a scene pool when no shot uses it.
    ///
    /// # Errors
    /// Returns a validation error when a shot binding still references this
    /// pool row, or a database error.
    pub async fn remove(self, db: &DatabaseConnection) -> ModelResult<()> {
        let used = super::shot_version_audio_tracks::Entity::find()
            .filter(super::shot_version_audio_tracks::Column::SceneVersionAudioTrackId.eq(self.id))
            .count(db)
            .await?;
        if used > 0 {
            return Err(crate::models::field_error("pool_audio_track", "in_use"));
        }
        self.into_active_model().delete(db).await?;
        Ok(())
    }
}

impl ActiveModel {}

impl Entity {}
