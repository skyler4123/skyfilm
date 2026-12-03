use loco_rs::prelude::*;

pub use super::_entities::organization_memberships::{ActiveModel, Column, Entity, Model};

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
    /// Find the membership for an organization/user pair.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the pair is not a member.
    pub async fn find_by_pair(
        db: &DatabaseConnection,
        organization_id: i64,
        user_id: i64,
    ) -> ModelResult<Self> {
        let model = Entity::find()
            .filter(Column::OrganizationId.eq(organization_id))
            .filter(Column::UserId.eq(user_id))
            .one(db)
            .await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// The organization this membership belongs to.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn organization(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<super::organizations::Model> {
        self.find_related(super::organizations::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// The user this membership belongs to.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn user(&self, db: &DatabaseConnection) -> ModelResult<super::users::Model> {
        self.find_related(super::users::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }
}

impl ActiveModel {}

impl Entity {}
