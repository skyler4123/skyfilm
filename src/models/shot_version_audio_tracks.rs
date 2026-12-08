use loco_rs::prelude::*;

pub use super::_entities::shot_version_audio_tracks::{ActiveModel, Column, Entity, Model};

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
    /// Bind a scene pool audio track to a shot-version workflow slot.
    ///
    /// # Errors
    /// Returns a validation error for an empty or duplicate slot, or a
    /// database error.
    pub async fn add(
        db: &DatabaseConnection,
        shot_version: &super::shot_versions::Model,
        pool: &super::scene_version_audio_tracks::Model,
        slot_key: Option<String>,
        sort_order: Option<i64>,
    ) -> ModelResult<Self> {
        let slot_key = slot_key.unwrap_or_else(|| format!("audio.{}", pool.id));
        if slot_key.trim().is_empty() {
            return Err(crate::models::field_error("slot_key", "required"));
        }
        if Entity::find()
            .filter(Column::ShotVersionId.eq(shot_version.id))
            .filter(Column::SlotKey.eq(&slot_key))
            .one(db)
            .await?
            .is_some()
        {
            return Err(crate::models::field_error("slot_key", "taken"));
        }
        ActiveModel {
            shot_version_id: ActiveValue::Set(shot_version.id),
            scene_version_audio_track_id: ActiveValue::Set(pool.id),
            slot_key: ActiveValue::Set(slot_key),
            sort_order: ActiveValue::Set(sort_order.unwrap_or(pool.sort_order)),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }

    /// Update a shot audio binding.
    ///
    /// # Errors
    /// Returns a database error when the update fails.
    pub async fn update_member(
        self,
        db: &DatabaseConnection,
        slot_key: Option<String>,
        sort_order: Option<i64>,
    ) -> ModelResult<Self> {
        let mut active = self.into_active_model();
        if let Some(slot_key) = slot_key {
            if slot_key.trim().is_empty() {
                return Err(crate::models::field_error("slot_key", "required"));
            }
            active.slot_key = ActiveValue::Set(slot_key);
        }
        if let Some(sort_order) = sort_order {
            active.sort_order = ActiveValue::Set(sort_order);
        }
        Ok(active.update(db).await?)
    }
}

impl ActiveModel {}

impl Entity {}
