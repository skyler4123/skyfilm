use loco_rs::prelude::*;
use serde::Deserialize;

pub use super::_entities::locations::{ActiveModel, Column, Entity, Model};

/// The form body for creating or updating a location.
#[derive(Debug, Clone, Deserialize)]
pub struct LocationParams {
    pub name: String,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub prompt: Option<String>,
    #[serde(default)]
    pub lighting_notes: Option<String>,
    #[serde(default)]
    pub ref_file_uid: Option<Uuid>,
    #[serde(default)]
    pub ambience_file_uid: Option<Uuid>,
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
}

impl Model {
    /// Find a location by its public UID.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when no location has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        Entity::find()
            .filter(Column::Uid.eq(uid))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Find a location by UID inside one project.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when the location is missing or belongs to
    /// another project.
    pub async fn find_in_project(
        db: &DatabaseConnection,
        project_id: i64,
        uid: Uuid,
    ) -> ModelResult<Self> {
        Entity::find()
            .filter(Column::ProjectId.eq(project_id))
            .filter(Column::Uid.eq(uid))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// The project that owns this location.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn project(&self, db: &DatabaseConnection) -> ModelResult<super::projects::Model> {
        self.find_related(super::projects::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// The location reference image, when uploaded.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn ref_file(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Option<super::files::Model>> {
        match self.ref_file_id {
            Some(file_id) => Ok(super::files::Entity::find_by_id(file_id).one(db).await?),
            None => Ok(None),
        }
    }

    /// The location ambience audio, when uploaded.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn ambience_file(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Option<super::files::Model>> {
        match self.ambience_file_id {
            Some(file_id) => Ok(super::files::Entity::find_by_id(file_id).one(db).await?),
            None => Ok(None),
        }
    }

    /// Create a location in a project.
    ///
    /// # Errors
    /// Returns a validation error for a bad name, slug, duplicate slug, or
    /// wrong media kind, or a database error.
    pub async fn create(
        db: &DatabaseConnection,
        project: &super::projects::Model,
        params: &LocationParams,
    ) -> ModelResult<Self> {
        let name = super::library::validate_name(&params.name)?;
        let slug = super::library::resolve_slug(&name, params.slug.as_deref())?;
        Self::ensure_slug_available(db, project.id, &slug, None).await?;
        let ref_file_id = super::library::resolve_file_uid(
            db,
            project.id,
            params.ref_file_uid,
            "image",
            "ref_file_id",
        )
        .await?;
        let ambience_file_id = super::library::resolve_file_uid(
            db,
            project.id,
            params.ambience_file_uid,
            "audio",
            "ambience_file_id",
        )
        .await?;

        ActiveModel {
            project_id: ActiveValue::Set(project.id),
            name: ActiveValue::Set(name),
            slug: ActiveValue::Set(slug),
            prompt: ActiveValue::Set(params.prompt.clone().unwrap_or_default()),
            lighting_notes: ActiveValue::Set(params.lighting_notes.clone().unwrap_or_default()),
            ref_file_id: ActiveValue::Set(ref_file_id),
            ambience_file_id: ActiveValue::Set(ambience_file_id),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }

    /// Update a location's editable fields.
    ///
    /// # Errors
    /// Returns a validation error for a bad name, slug, duplicate slug, or
    /// wrong media kind, or a database error.
    pub async fn update(
        self,
        db: &DatabaseConnection,
        params: &LocationParams,
    ) -> ModelResult<Self> {
        let name = super::library::validate_name(&params.name)?;
        let slug = super::library::resolve_slug(&name, params.slug.as_deref())?;
        Self::ensure_slug_available(db, self.project_id, &slug, Some(self.id)).await?;
        let ref_file_id = super::library::resolve_file_uid(
            db,
            self.project_id,
            params.ref_file_uid,
            "image",
            "ref_file_id",
        )
        .await?;
        let ambience_file_id = super::library::resolve_file_uid(
            db,
            self.project_id,
            params.ambience_file_uid,
            "audio",
            "ambience_file_id",
        )
        .await?;

        let mut active = self.into_active_model();
        active.name = ActiveValue::Set(name);
        active.slug = ActiveValue::Set(slug);
        active.prompt = ActiveValue::Set(params.prompt.clone().unwrap_or_default());
        active.lighting_notes = ActiveValue::Set(params.lighting_notes.clone().unwrap_or_default());
        active.ref_file_id = ActiveValue::Set(ref_file_id);
        active.ambience_file_id = ActiveValue::Set(ambience_file_id);
        Ok(active.update(db).await?)
    }

    /// Delete a location that is not used by a scene pool or shot binding.
    ///
    /// # Errors
    /// Returns a validation error when the location is in use, or a database
    /// error.
    pub async fn delete(self, db: &DatabaseConnection) -> ModelResult<()> {
        let (scenes, shots) = self.usage(db).await?;
        if scenes > 0 || shots > 0 {
            return Err(crate::models::field_error("location", "in_use"));
        }
        self.into_active_model().delete(db).await?;
        Ok(())
    }

    /// Count scene pools and shot bindings that use this location.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn usage(&self, db: &DatabaseConnection) -> ModelResult<(u64, u64)> {
        let scene = super::scene_version_locations::Entity::find()
            .filter(super::scene_version_locations::Column::LocationId.eq(self.id))
            .count(db)
            .await?;
        let pool_ids = super::scene_version_locations::Entity::find()
            .filter(super::scene_version_locations::Column::LocationId.eq(self.id))
            .all(db)
            .await?
            .into_iter()
            .map(|row| row.id)
            .collect::<Vec<_>>();
        let shot = if pool_ids.is_empty() {
            0
        } else {
            super::shot_version_locations::Entity::find()
                .filter(
                    super::shot_version_locations::Column::SceneVersionLocationId.is_in(pool_ids),
                )
                .count(db)
                .await?
        };
        Ok((scene, shot))
    }

    async fn ensure_slug_available(
        db: &DatabaseConnection,
        project_id: i64,
        slug: &str,
        except_id: Option<i64>,
    ) -> ModelResult<()> {
        let mut query = Entity::find()
            .filter(Column::ProjectId.eq(project_id))
            .filter(Column::Slug.eq(slug));
        if let Some(except_id) = except_id {
            query = query.filter(Column::Id.ne(except_id));
        }
        if query.one(db).await?.is_some() {
            return Err(crate::models::field_error("slug", "taken"));
        }
        Ok(())
    }
}

impl ActiveModel {}

impl Entity {}
