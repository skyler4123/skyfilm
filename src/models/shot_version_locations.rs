use loco_rs::prelude::*;

pub use super::_entities::shot_version_locations::{ActiveModel, Column, Entity, Model};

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
    /// Bind a scene pool location to a shot version.
    ///
    /// # Errors
    /// Returns a validation error for a duplicate pool member, or a database
    /// error.
    pub async fn add(
        db: &DatabaseConnection,
        shot_version: &super::shot_versions::Model,
        pool: &super::scene_version_locations::Model,
        slot_key: Option<String>,
        prompt_override: Option<String>,
        sort_order: Option<i64>,
    ) -> ModelResult<Self> {
        if let Some(existing) = Entity::find()
            .filter(Column::ShotVersionId.eq(shot_version.id))
            .filter(Column::SceneVersionLocationId.eq(pool.id))
            .one(db)
            .await?
        {
            return Ok(existing);
        }
        let slot_key = slot_key.or_else(|| {
            if pool.is_primary {
                Some("location".to_string())
            } else {
                Some(format!("location.{}", pool.id))
            }
        });
        ActiveModel {
            shot_version_id: ActiveValue::Set(shot_version.id),
            scene_version_location_id: ActiveValue::Set(pool.id),
            slot_key: ActiveValue::Set(slot_key),
            prompt_override: ActiveValue::Set(prompt_override),
            sort_order: ActiveValue::Set(sort_order.unwrap_or(pool.sort_order)),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }

    /// Update a shot location binding.
    ///
    /// # Errors
    /// Returns a database error when the update fails.
    pub async fn update_member(
        self,
        db: &DatabaseConnection,
        prompt_override: Option<String>,
        sort_order: Option<i64>,
    ) -> ModelResult<Self> {
        let mut active = self.into_active_model();
        if let Some(prompt_override) = prompt_override {
            active.prompt_override = ActiveValue::Set(Some(prompt_override));
        }
        if let Some(sort_order) = sort_order {
            active.sort_order = ActiveValue::Set(sort_order);
        }
        Ok(active.update(db).await?)
    }
}

impl ActiveModel {}

impl Entity {}
