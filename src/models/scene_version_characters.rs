use loco_rs::prelude::*;

pub use super::_entities::scene_version_characters::{ActiveModel, Column, Entity, Model};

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
    /// Add a character to a scene pool.
    ///
    /// # Errors
    /// Returns a validation error for a duplicate character, alias, or bad
    /// alias, or a database error.
    pub async fn add(
        db: &DatabaseConnection,
        scene_version: &super::scene_versions::Model,
        character: &super::characters::Model,
        alias: Option<&str>,
        prompt_override: Option<String>,
        sort_order: Option<i64>,
    ) -> ModelResult<Self> {
        if let Some(existing) = Entity::find()
            .filter(Column::SceneVersionId.eq(scene_version.id))
            .filter(Column::CharacterId.eq(character.id))
            .one(db)
            .await?
        {
            return Ok(existing);
        }
        let count = Entity::find()
            .filter(Column::SceneVersionId.eq(scene_version.id))
            .count(db)
            .await?;
        let alias = match alias {
            Some(alias) => super::library::validate_alias(alias)?,
            None => super::library::default_alias(usize::try_from(count).unwrap_or(0)),
        };
        if Entity::find()
            .filter(Column::SceneVersionId.eq(scene_version.id))
            .filter(Column::Alias.eq(&alias))
            .one(db)
            .await?
            .is_some()
        {
            return Err(crate::models::field_error("alias", "taken"));
        }

        ActiveModel {
            scene_version_id: ActiveValue::Set(scene_version.id),
            character_id: ActiveValue::Set(character.id),
            alias: ActiveValue::Set(alias),
            prompt_override: ActiveValue::Set(prompt_override),
            sort_order: ActiveValue::Set(
                sort_order.unwrap_or_else(|| i64::try_from(count).unwrap_or(0)),
            ),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }

    /// Update a pool member's alias, override, or order.
    ///
    /// # Errors
    /// Returns a validation error for a bad or duplicate alias, or a database
    /// error.
    pub async fn update_member(
        self,
        db: &DatabaseConnection,
        alias: Option<&str>,
        prompt_override: Option<String>,
        sort_order: Option<i64>,
    ) -> ModelResult<Self> {
        let scene_version_id = self.scene_version_id;
        let id = self.id;
        let mut active = self.into_active_model();
        if let Some(alias) = alias {
            let alias = super::library::validate_alias(alias)?;
            let duplicate = Entity::find()
                .filter(Column::SceneVersionId.eq(scene_version_id))
                .filter(Column::Alias.eq(&alias))
                .filter(Column::Id.ne(id))
                .one(db)
                .await?;
            if duplicate.is_some() {
                return Err(crate::models::field_error("alias", "taken"));
            }
            active.alias = ActiveValue::Set(alias);
        }
        if let Some(prompt_override) = prompt_override {
            active.prompt_override = ActiveValue::Set(Some(prompt_override));
        }
        if let Some(sort_order) = sort_order {
            active.sort_order = ActiveValue::Set(sort_order);
        }
        Ok(active.update(db).await?)
    }

    /// Remove a character from a scene pool when no shot uses it.
    ///
    /// # Errors
    /// Returns a validation error when a shot binding still references this
    /// pool row, or a database error.
    pub async fn remove(self, db: &DatabaseConnection) -> ModelResult<()> {
        let used = super::shot_version_characters::Entity::find()
            .filter(super::shot_version_characters::Column::SceneVersionCharacterId.eq(self.id))
            .count(db)
            .await?;
        if used > 0 {
            return Err(crate::models::field_error("pool_character", "in_use"));
        }
        self.into_active_model().delete(db).await?;
        Ok(())
    }
}

impl ActiveModel {}

impl Entity {}
