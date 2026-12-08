use loco_rs::prelude::*;
use sea_orm::sea_query::Expr;

pub use super::_entities::scene_version_locations::{ActiveModel, Column, Entity, Model};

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
    /// Add a location to a scene pool.
    ///
    /// # Errors
    /// Returns a database error when the insert fails.
    pub async fn add(
        db: &DatabaseConnection,
        scene_version: &super::scene_versions::Model,
        location: &super::locations::Model,
        prompt_override: Option<String>,
        is_primary: bool,
        sort_order: Option<i64>,
    ) -> ModelResult<Self> {
        if let Some(existing) = Entity::find()
            .filter(Column::SceneVersionId.eq(scene_version.id))
            .filter(Column::LocationId.eq(location.id))
            .one(db)
            .await?
        {
            return Ok(existing);
        }
        let count = Entity::find()
            .filter(Column::SceneVersionId.eq(scene_version.id))
            .count(db)
            .await?;
        if is_primary {
            let _ = Entity::update_many()
                .col_expr(Column::IsPrimary, Expr::value(false))
                .filter(Column::SceneVersionId.eq(scene_version.id))
                .exec(db)
                .await?;
        }
        ActiveModel {
            scene_version_id: ActiveValue::Set(scene_version.id),
            location_id: ActiveValue::Set(location.id),
            prompt_override: ActiveValue::Set(prompt_override),
            is_primary: ActiveValue::Set(is_primary),
            sort_order: ActiveValue::Set(sort_order.unwrap_or(i64::try_from(count).unwrap_or(0))),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }

    /// Update a pool member's override, primary flag, or order.
    ///
    /// # Errors
    /// Returns a database error when the update fails.
    pub async fn update_member(
        self,
        db: &DatabaseConnection,
        prompt_override: Option<String>,
        is_primary: Option<bool>,
        sort_order: Option<i64>,
    ) -> ModelResult<Self> {
        let scene_version_id = self.scene_version_id;
        let mut active = self.into_active_model();
        if let Some(prompt_override) = prompt_override {
            active.prompt_override = ActiveValue::Set(Some(prompt_override));
        }
        if let Some(is_primary) = is_primary {
            if is_primary {
                let _ = Entity::update_many()
                    .col_expr(Column::IsPrimary, Expr::value(false))
                    .filter(Column::SceneVersionId.eq(scene_version_id))
                    .exec(db)
                    .await?;
            }
            active.is_primary = ActiveValue::Set(is_primary);
        }
        if let Some(sort_order) = sort_order {
            active.sort_order = ActiveValue::Set(sort_order);
        }
        Ok(active.update(db).await?)
    }

    /// Remove a location from a scene pool when no shot uses it.
    ///
    /// # Errors
    /// Returns a validation error when a shot binding still references this
    /// pool row, or a database error.
    pub async fn remove(self, db: &DatabaseConnection) -> ModelResult<()> {
        let used = super::shot_version_locations::Entity::find()
            .filter(super::shot_version_locations::Column::SceneVersionLocationId.eq(self.id))
            .count(db)
            .await?;
        if used > 0 {
            return Err(crate::models::field_error("pool_location", "in_use"));
        }
        self.into_active_model().delete(db).await?;
        Ok(())
    }
}

impl ActiveModel {}

impl Entity {}
