use std::path::Path;

use loco_rs::prelude::*;
use loco_rs::storage::Storage;
use serde::Deserialize;
use ts_rs::TS;

pub use super::_entities::projects::{ActiveModel, Column, Entity, Model};

/// The request body for creating and updating a project.
#[derive(Debug, Deserialize, Validate, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ProjectParams {
    #[validate(length(
        min = 1,
        max = 120,
        message = "Project name must be between 1 and 120 characters."
    ))]
    pub name: String,
    pub logline: Option<String>,
    pub status: Option<String>,
}

fn validate_status(status: &str) -> Result<(), ModelError> {
    if matches!(status, "draft" | "active" | "archived") {
        Ok(())
    } else {
        Err(crate::models::field_error("status", "invalid"))
    }
}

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

    /// Create the project's root folder as part of the same insert.
    ///
    /// `SeaORM` runs this inside the transaction used by `create_for_user`, so
    /// a project can never commit without its folder. The unique index on
    /// `folders.project_id` backs the same invariant in the database.
    async fn after_save<C>(model: Model, db: &C, insert: bool) -> std::result::Result<Model, DbErr>
    where
        C: ConnectionTrait,
    {
        if insert {
            super::folders::ActiveModel {
                project_id: ActiveValue::Set(model.id),
                name: ActiveValue::Set(super::folders::DEFAULT_NAME.to_string()),
                ..Default::default()
            }
            .insert(db)
            .await?;
        }
        Ok(model)
    }
}

impl Model {
    /// Find a project by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no project has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        let model = Entity::find().filter(Column::Uid.eq(uid)).one(db).await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// A page of projects owned by organizations the user belongs to.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn list_for_user(
        db: &DatabaseConnection,
        user: &super::users::Model,
        pagination: &query::PaginationQuery,
    ) -> Result<query::PageResponse<Self>> {
        let organization_ids = super::organization_memberships::Entity::find()
            .filter(super::organization_memberships::Column::UserId.eq(user.id))
            .all(db)
            .await?
            .into_iter()
            .map(|membership| membership.organization_id)
            .collect::<Vec<_>>();

        if organization_ids.is_empty() {
            return Ok(query::PageResponse {
                page: Vec::new(),
                meta: PagerMeta {
                    page: pagination.page,
                    page_size: pagination.page_size.max(1),
                    total_pages: 0,
                    total_items: 0,
                },
            });
        }

        let condition = Condition::all().add(Column::OrganizationId.is_in(organization_ids));
        query::paginate(
            db,
            Entity::find().order_by_desc(Column::UpdatedAt),
            Some(condition),
            pagination,
        )
        .await
    }

    /// Finds one project only when the user belongs to its organization.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` for a missing project or a
    /// project outside the user's organizations.
    pub async fn find_for_user(
        db: &DatabaseConnection,
        uid: Uuid,
        user: &super::users::Model,
    ) -> ModelResult<Self> {
        let project = Self::find_by_uid(db, uid).await?;
        let organization_id = project.organization_id.ok_or(ModelError::EntityNotFound)?;

        super::organization_memberships::Model::find_by_pair(db, organization_id, user.id).await?;
        Ok(project)
    }

    /// Creates a project for the user's first organization.
    ///
    /// If the user has no organization yet, this creates a personal one and
    /// makes the user its owner, then creates the project in the same
    /// transaction.
    ///
    /// # Errors
    /// Returns a validation error for invalid params, or a database error.
    pub async fn create_for_user(
        db: &DatabaseConnection,
        user: &super::users::Model,
        params: &ProjectParams,
    ) -> ModelResult<Self> {
        let name = params.name.trim();
        if name.is_empty() {
            return Err(crate::models::field_error("name", "required"));
        }
        validator::Validate::validate(params)
            .map_err(|errors| ModelError::Validation(errors.into()))?;

        let logline = params
            .logline
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        if logline.is_some_and(|value| value.chars().count() > 2000) {
            return Err(crate::models::field_error("logline", "too_long"));
        }
        let status = params.status.as_deref().unwrap_or("draft");
        validate_status(status)?;

        let txn = db.begin().await?;
        let membership = super::organization_memberships::Entity::find()
            .filter(super::organization_memberships::Column::UserId.eq(user.id))
            .order_by_asc(super::organization_memberships::Column::Id)
            .one(&txn)
            .await?;

        let organization_id = if let Some(membership) = membership {
            membership.organization_id
        } else {
            let organization = super::organizations::ActiveModel {
                name: ActiveValue::Set(format!("{}'s studio", user.name)),
                slug: ActiveValue::Set(format!("studio-{}", user.pid.simple())),
                plan_tier: ActiveValue::Set("free".to_string()),
                status: ActiveValue::Set("active".to_string()),
                ..Default::default()
            }
            .insert(&txn)
            .await?;

            super::organization_memberships::ActiveModel {
                organization_id: ActiveValue::Set(organization.id),
                user_id: ActiveValue::Set(user.id),
                role: ActiveValue::Set("owner".to_string()),
                ..Default::default()
            }
            .insert(&txn)
            .await?;

            organization.id
        };

        let project = ActiveModel {
            organization_id: ActiveValue::Set(Some(organization_id)),
            name: ActiveValue::Set(name.to_string()),
            logline: ActiveValue::Set(logline.map(str::to_string)),
            status: ActiveValue::Set(status.to_string()),
            ..Default::default()
        }
        .insert(&txn)
        .await?;

        txn.commit().await?;
        Ok(project)
    }

    /// Updates a project the user owns through organization membership.
    ///
    /// # Errors
    /// Returns a validation error for invalid params, `EntityNotFound` when
    /// the project is not visible to the user, or a database error.
    pub async fn update_for_user(
        db: &DatabaseConnection,
        uid: Uuid,
        user: &super::users::Model,
        params: &ProjectParams,
    ) -> ModelResult<Self> {
        let project = Self::find_for_user(db, uid, user).await?;
        let name = params.name.trim();
        if name.is_empty() {
            return Err(crate::models::field_error("name", "required"));
        }
        validator::Validate::validate(params)
            .map_err(|errors| ModelError::Validation(errors.into()))?;

        let logline = params
            .logline
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        if logline.is_some_and(|value| value.chars().count() > 2000) {
            return Err(crate::models::field_error("logline", "too_long"));
        }
        let status = params
            .status
            .as_deref()
            .unwrap_or(project.status.as_str())
            .to_string();
        validate_status(&status)?;

        let mut active = project.into_active_model();
        active.name = ActiveValue::Set(name.to_string());
        active.logline = ActiveValue::Set(logline.map(str::to_string));
        active.status = ActiveValue::Set(status);
        Ok(active.update(db).await?)
    }

    /// Deletes a project the user owns through organization membership.
    ///
    /// Stored media blobs are removed before the project row. The folder and
    /// file rows are removed by the database foreign-key cascade.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when the project is not visible to the user,
    /// or a storage/database error.
    pub async fn delete_for_user(
        db: &DatabaseConnection,
        storage: &Storage,
        uid: Uuid,
        user: &super::users::Model,
    ) -> ModelResult<()> {
        let project = Self::find_for_user(db, uid, user).await?;

        if let Some(folder) = project.folder(db).await? {
            for file in folder.files(db).await? {
                storage
                    .delete(Path::new(&file.storage_key))
                    .await
                    .map_err(ModelError::wrap)?;
            }
        }

        project.into_active_model().delete(db).await?;
        Ok(())
    }

    /// The root folder that owns this project's media files.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn folder(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Option<super::folders::Model>> {
        Ok(super::folders::Entity::find()
            .filter(super::folders::Column::ProjectId.eq(self.id))
            .one(db)
            .await?)
    }

    /// The organization that owns this project, when scoped to one.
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

    /// Scenes in this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn scenes(&self, db: &DatabaseConnection) -> ModelResult<Vec<super::scenes::Model>> {
        Ok(self.find_related(super::scenes::Entity).all(db).await?)
    }

    /// Script elements in this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn script_elements(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::script_elements::Model>> {
        Ok(self
            .find_related(super::script_elements::Entity)
            .all(db)
            .await?)
    }

    /// Reusable assets in this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn assets(&self, db: &DatabaseConnection) -> ModelResult<Vec<super::assets::Model>> {
        Ok(self.find_related(super::assets::Entity).all(db).await?)
    }

    /// Camera presets available to this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn camera_presets(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::camera_presets::Model>> {
        Ok(self
            .find_related(super::camera_presets::Entity)
            .all(db)
            .await?)
    }

    /// Prompt presets available to this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn prompt_presets(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::prompt_presets::Model>> {
        Ok(self
            .find_related(super::prompt_presets::Entity)
            .all(db)
            .await?)
    }

    /// Shots in this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn shots(&self, db: &DatabaseConnection) -> ModelResult<Vec<super::shots::Model>> {
        Ok(self.find_related(super::shots::Entity).all(db).await?)
    }

    /// Render adapter configurations scoped to this project.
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

    /// Production events recorded for this project.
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

    /// Storage usage snapshots for this project.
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

    /// Action usage events for this project.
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
