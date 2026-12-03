use loco_rs::prelude::*;

pub use super::_entities::storage_usage_snapshots::{ActiveModel, Entity, Model};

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
    /// The organization this snapshot is scoped to, when set.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn organization(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Option<super::organizations::Model>> {
        Ok(self
            .find_related(super::organizations::Entity)
            .one(db)
            .await?)
    }

    /// The project this snapshot is scoped to, when set.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn project(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Option<super::projects::Model>> {
        Ok(self.find_related(super::projects::Entity).one(db).await?)
    }
}

impl ActiveModel {}

impl Entity {}
