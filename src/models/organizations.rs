use loco_rs::prelude::*;

pub use super::_entities::organizations::{ActiveModel, Column, Entity, Model};

/// Display name of the organization created by Init.
pub const DEFAULT_NAME: &str = "Skyfilm Studio";

/// Stable slug used to find (or create) the organization created by Init.
pub const DEFAULT_SLUG: &str = "skyfilm-studio";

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
    /// Find an organization by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no organization has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        let model = Entity::find().filter(Column::Uid.eq(uid)).one(db).await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// Find an organization by its URL slug.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no organization has the slug.
    pub async fn find_by_slug(db: &DatabaseConnection, slug: &str) -> ModelResult<Self> {
        let model = Entity::find().filter(Column::Slug.eq(slug)).one(db).await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// Memberships for this organization.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn memberships(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::organization_memberships::Model>> {
        Ok(self
            .find_related(super::organization_memberships::Entity)
            .all(db)
            .await?)
    }

    /// Users that belong to this organization through memberships.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn users(&self, db: &DatabaseConnection) -> ModelResult<Vec<super::users::Model>> {
        let rows = super::organization_memberships::Entity::find()
            .filter(super::organization_memberships::Column::OrganizationId.eq(self.id))
            .find_with_related(super::users::Entity)
            .all(db)
            .await?;
        Ok(rows
            .into_iter()
            .flat_map(|(_, users)| users)
            .collect::<Vec<_>>())
    }

    /// Projects owned by this organization.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn projects(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::projects::Model>> {
        Ok(self.find_related(super::projects::Entity).all(db).await?)
    }

    /// Render adapter configurations scoped to this organization.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn render_adapter_configs(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::render_adapter_configs::Model>> {
        Ok(self
            .find_related(super::render_adapter_configs::Entity)
            .all(db)
            .await?)
    }

    /// Production events recorded for this organization.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn production_events(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::production_events::Model>> {
        Ok(self
            .find_related(super::production_events::Entity)
            .all(db)
            .await?)
    }

    /// Storage usage snapshots for this organization.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn storage_usage_snapshots(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::storage_usage_snapshots::Model>> {
        Ok(self
            .find_related(super::storage_usage_snapshots::Entity)
            .all(db)
            .await?)
    }

    /// Action usage events for this organization.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn action_usage_events(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::action_usage_events::Model>> {
        Ok(self
            .find_related(super::action_usage_events::Entity)
            .all(db)
            .await?)
    }
}

impl ActiveModel {}

impl Entity {}
