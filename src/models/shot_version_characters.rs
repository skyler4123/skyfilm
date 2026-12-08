use loco_rs::prelude::*;

pub use super::_entities::shot_version_characters::{ActiveModel, Column, Entity, Model};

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
    /// Bind a scene pool character to a shot-version workflow slot.
    ///
    /// # Errors
    /// Returns a validation error for an empty or duplicate slot, or a
    /// database error.
    pub async fn add(
        db: &DatabaseConnection,
        shot_version: &super::shot_versions::Model,
        pool: &super::scene_version_characters::Model,
        slot_key: Option<String>,
        prompt_override: Option<String>,
        sort_order: Option<i64>,
    ) -> ModelResult<Self> {
        let slot_key = slot_key.unwrap_or_else(|| format!("char.{}", pool.alias));
        let slot_key = validate_slot(&slot_key)?;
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
            scene_version_character_id: ActiveValue::Set(pool.id),
            slot_key: ActiveValue::Set(slot_key),
            prompt_override: ActiveValue::Set(prompt_override),
            sort_order: ActiveValue::Set(sort_order.unwrap_or(pool.sort_order)),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }

    /// Update a shot character binding.
    ///
    /// # Errors
    /// Returns a validation error for an empty slot, or a database error.
    pub async fn update_member(
        self,
        db: &DatabaseConnection,
        slot_key: Option<String>,
        prompt_override: Option<String>,
        sort_order: Option<i64>,
    ) -> ModelResult<Self> {
        let mut active = self.into_active_model();
        if let Some(slot_key) = slot_key {
            active.slot_key = ActiveValue::Set(validate_slot(&slot_key)?);
        }
        if let Some(prompt_override) = prompt_override {
            active.prompt_override = ActiveValue::Set(Some(prompt_override));
        }
        if let Some(sort_order) = sort_order {
            active.sort_order = ActiveValue::Set(sort_order);
        }
        Ok(active.update(db).await?)
    }
}

fn validate_slot(value: &str) -> ModelResult<String> {
    let value = value.trim();
    if value.is_empty() {
        return Err(crate::models::field_error("slot_key", "required"));
    }
    if value.chars().count() > 64 {
        return Err(crate::models::field_error("slot_key", "too_long"));
    }
    Ok(value.to_string())
}

impl ActiveModel {}

impl Entity {}
