use loco_rs::prelude::*;

pub use super::_entities::assets_shots_link::{ActiveModel, Column, Entity, Model};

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
    /// Cast an asset in a shot.
    ///
    /// # Errors
    /// Returns a database error when the pair already exists or a foreign key
    /// is invalid.
    pub async fn link(
        db: &DatabaseConnection,
        asset_id: i64,
        shot_id: i64,
        cast_role: Option<String>,
        notes: Option<String>,
    ) -> ModelResult<Self> {
        ActiveModel {
            asset_id: ActiveValue::Set(asset_id),
            shot_id: ActiveValue::Set(shot_id),
            cast_role: ActiveValue::Set(cast_role),
            notes: ActiveValue::Set(notes),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }

    /// The asset side of this link.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn asset(&self, db: &DatabaseConnection) -> ModelResult<super::assets::Model> {
        self.find_related(super::assets::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// The shot side of this link.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn shot(&self, db: &DatabaseConnection) -> ModelResult<super::shots::Model> {
        self.find_related(super::shots::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }
}

impl ActiveModel {}

impl Entity {}
