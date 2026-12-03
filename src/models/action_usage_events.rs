use loco_rs::prelude::*;

pub use super::_entities::action_usage_events::{ActiveModel, Column, Entity, Model};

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
    /// Find an action usage event by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no event has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        let model = Entity::find().filter(Column::Uid.eq(uid)).one(db).await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// The organization this event is scoped to, when set.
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

    /// The project this event is scoped to, when set.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn project(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Option<super::projects::Model>> {
        Ok(self.find_related(super::projects::Entity).one(db).await?)
    }

    /// The user this event is scoped to, when set.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn user(&self, db: &DatabaseConnection) -> ModelResult<Option<super::users::Model>> {
        Ok(self.find_related(super::users::Entity).one(db).await?)
    }
}

impl ActiveModel {}

impl Entity {}
