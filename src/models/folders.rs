use std::collections::HashSet;

use loco_rs::prelude::*;
use serde::Deserialize;
use ts_rs::TS;

pub use super::_entities::folders::{ActiveModel, Column, Entity, Model};

/// The display name of the root folder created for every project.
pub const DEFAULT_NAME: &str = "Files";

/// The system folder under the project root that groups shot folders.
pub const SHOTS_NAME: &str = "Shots";

/// The system folder under the project root that groups reusable creative
/// media: character references, location references, images, and audio.
pub const LIBRARY_NAME: &str = "Library";
/// Library subfolder for character reference images.
pub const CHARACTERS_NAME: &str = "Characters";
/// Library subfolder for location references and ambience.
pub const LOCATIONS_NAME: &str = "Locations";
/// Library subfolder for reusable reference images.
pub const IMAGES_NAME: &str = "Images";
/// Library subfolder for reusable audio tracks.
pub const AUDIO_NAME: &str = "Audio";

/// The request body for creating a child folder.
#[derive(Debug, Deserialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct FolderParams {
    pub name: String,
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
    /// Find a folder by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no folder has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        Entity::find()
            .filter(Column::Uid.eq(uid))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Find the single root folder owned by a project.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the project has no root folder.
    pub async fn find_for_project<C>(db: &C, project_id: i64) -> ModelResult<Self>
    where
        C: ConnectionTrait,
    {
        Entity::find()
            .filter(Column::ProjectId.eq(project_id))
            .filter(Column::ParentId.is_null())
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Find a folder by UID only when it belongs to the given project.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the folder is missing or
    /// belongs to another project.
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

    /// The project that owns this folder.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn project(&self, db: &DatabaseConnection) -> ModelResult<super::projects::Model> {
        self.find_related(super::projects::Entity)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// The parent folder, or `None` for a project root folder.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn parent(&self, db: &DatabaseConnection) -> ModelResult<Option<Self>> {
        let Some(parent_id) = self.parent_id else {
            return Ok(None);
        };
        Entity::find_by_id(parent_id)
            .one(db)
            .await
            .map_err(Into::into)
    }

    /// Child folders, sorted by name.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn children(&self, db: &DatabaseConnection) -> ModelResult<Vec<Self>> {
        Ok(Entity::find()
            .filter(Column::ParentId.eq(self.id))
            .order_by_asc(Column::Name)
            .all(db)
            .await?)
    }

    /// Files directly in this folder, newest first.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn files(&self, db: &DatabaseConnection) -> ModelResult<Vec<super::files::Model>> {
        Ok(super::files::Entity::find()
            .filter(super::files::Column::FolderId.eq(self.id))
            .order_by_desc(super::files::Column::CreatedAt)
            .all(db)
            .await?)
    }

    /// The root-to-current folder chain, used by the Assets breadcrumb.
    ///
    /// # Errors
    /// Returns a database error when an ancestor query fails.
    pub async fn breadcrumb(&self, db: &DatabaseConnection) -> ModelResult<Vec<Self>> {
        let mut chain = vec![self.clone()];
        let mut parent_id = self.parent_id;
        let mut visited = HashSet::new();
        visited.insert(self.id);

        while let Some(id) = parent_id {
            if !visited.insert(id) {
                break;
            }
            let Some(parent) = Entity::find_by_id(id).one(db).await? else {
                break;
            };
            parent_id = parent.parent_id;
            chain.push(parent);
        }

        chain.reverse();
        Ok(chain)
    }

    /// Create a child folder inside a project folder.
    ///
    /// # Errors
    /// Returns a validation error for an invalid or duplicate name, or a
    /// database error.
    pub async fn create_child(
        db: &DatabaseConnection,
        project: &super::projects::Model,
        parent: &Self,
        params: &FolderParams,
    ) -> ModelResult<Self> {
        if parent.project_id != project.id {
            return Err(ModelError::EntityNotFound);
        }

        let name = params.name.trim();
        if name.is_empty() {
            return Err(crate::models::field_error("name", "required"));
        }
        if name.chars().count() > 120 {
            return Err(crate::models::field_error("name", "too_long"));
        }
        if parent.parent_id.is_none() && matches!(name, SHOTS_NAME | LIBRARY_NAME) {
            return Err(crate::models::field_error("name", "reserved"));
        }

        let duplicate = Entity::find()
            .filter(Column::ProjectId.eq(project.id))
            .filter(Column::ParentId.eq(parent.id))
            .filter(Column::Name.eq(name))
            .one(db)
            .await?;
        if duplicate.is_some() {
            return Err(crate::models::field_error("name", "taken"));
        }

        ActiveModel {
            project_id: ActiveValue::Set(project.id),
            parent_id: ActiveValue::Set(Some(parent.id)),
            name: ActiveValue::Set(name.to_string()),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(Into::into)
    }

    /// The system `Shots` folder under a project root.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when the project has no root folder or the
    /// shots folder has not been created yet.
    pub async fn find_shots_for_project<C>(db: &C, project_id: i64) -> ModelResult<Self>
    where
        C: ConnectionTrait,
    {
        let root = Self::find_for_project(db, project_id).await?;
        Entity::find()
            .filter(Column::ProjectId.eq(project_id))
            .filter(Column::ParentId.eq(root.id))
            .filter(Column::Name.eq(SHOTS_NAME))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Find or create the system `Shots` folder under a project root.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when the project has no root folder, or a
    /// database error.
    pub async fn ensure_shots_for_project<C>(db: &C, project_id: i64) -> ModelResult<Self>
    where
        C: ConnectionTrait,
    {
        match Self::find_shots_for_project(db, project_id).await {
            Ok(folder) => Ok(folder),
            Err(ModelError::EntityNotFound) => {
                let root = Self::find_for_project(db, project_id).await?;
                ActiveModel {
                    project_id: ActiveValue::Set(project_id),
                    parent_id: ActiveValue::Set(Some(root.id)),
                    name: ActiveValue::Set(SHOTS_NAME.to_string()),
                    ..Default::default()
                }
                .insert(db)
                .await
                .map_err(Into::into)
            }
            Err(error) => Err(error),
        }
    }

    /// The system `Library` folder under a project root.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when the project has no root folder or the
    /// library folder has not been created yet.
    pub async fn find_library_for_project<C>(db: &C, project_id: i64) -> ModelResult<Self>
    where
        C: ConnectionTrait,
    {
        let root = Self::find_for_project(db, project_id).await?;
        Entity::find()
            .filter(Column::ProjectId.eq(project_id))
            .filter(Column::ParentId.eq(root.id))
            .filter(Column::Name.eq(LIBRARY_NAME))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Find or create the system `Library` folder under a project root.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when the project has no root folder, or a
    /// database error.
    pub async fn ensure_library_for_project<C>(db: &C, project_id: i64) -> ModelResult<Self>
    where
        C: ConnectionTrait,
    {
        match Self::find_library_for_project(db, project_id).await {
            Ok(folder) => Ok(folder),
            Err(ModelError::EntityNotFound) => {
                let root = Self::find_for_project(db, project_id).await?;
                ActiveModel {
                    project_id: ActiveValue::Set(project_id),
                    parent_id: ActiveValue::Set(Some(root.id)),
                    name: ActiveValue::Set(LIBRARY_NAME.to_string()),
                    ..Default::default()
                }
                .insert(db)
                .await
                .map_err(Into::into)
            }
            Err(error) => Err(error),
        }
    }

    /// Find or create one of the library's system subfolders.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when the project has no root folder, or a
    /// database error.
    pub async fn ensure_library_child<C>(db: &C, project_id: i64, name: &str) -> ModelResult<Self>
    where
        C: ConnectionTrait,
    {
        let library = Self::ensure_library_for_project(db, project_id).await?;
        if let Some(folder) = Entity::find()
            .filter(Column::ProjectId.eq(project_id))
            .filter(Column::ParentId.eq(library.id))
            .filter(Column::Name.eq(name))
            .one(db)
            .await?
        {
            return Ok(folder);
        }
        ActiveModel {
            project_id: ActiveValue::Set(project_id),
            parent_id: ActiveValue::Set(Some(library.id)),
            name: ActiveValue::Set(name.to_string()),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(Into::into)
    }

    /// The folder that owns one shot.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when the shot has no folder.
    pub async fn find_for_shot<C>(db: &C, shot_id: i64) -> ModelResult<Self>
    where
        C: ConnectionTrait,
    {
        Entity::find()
            .filter(Column::ShotId.eq(shot_id))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Find or create the folder that owns one shot.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when the shot's project has no root folder,
    /// or a database error.
    pub async fn ensure_for_shot<C>(db: &C, shot: &super::shots::Model) -> ModelResult<Self>
    where
        C: ConnectionTrait,
    {
        match Self::find_for_shot(db, shot.id).await {
            Ok(folder) => Ok(folder),
            Err(ModelError::EntityNotFound) => {
                let shots = Self::ensure_shots_for_project(db, shot.project_id).await?;
                ActiveModel {
                    project_id: ActiveValue::Set(shot.project_id),
                    parent_id: ActiveValue::Set(Some(shots.id)),
                    name: ActiveValue::Set(folder_name(&shot.code)),
                    shot_id: ActiveValue::Set(Some(shot.id)),
                    ..Default::default()
                }
                .insert(db)
                .await
                .map_err(Into::into)
            }
            Err(error) => Err(error),
        }
    }

    /// The folder that owns one shot version.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when the version has no folder.
    pub async fn find_for_shot_version<C>(db: &C, shot_version_id: i64) -> ModelResult<Self>
    where
        C: ConnectionTrait,
    {
        Entity::find()
            .filter(Column::ShotVersionId.eq(shot_version_id))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Find or create the folder that owns one shot version.
    ///
    /// The folder sits below the shot folder and is named `v{number}`. It is
    /// created with the version by the model hook; this helper also repairs a
    /// missing folder before render outputs are written.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when the version's shot is missing, or a
    /// database error.
    pub async fn ensure_for_shot_version<C>(
        db: &C,
        version: &super::shot_versions::Model,
    ) -> ModelResult<Self>
    where
        C: ConnectionTrait,
    {
        match Self::find_for_shot_version(db, version.id).await {
            Ok(folder) => Ok(folder),
            Err(ModelError::EntityNotFound) => {
                let shot = super::shots::Entity::find_by_id(version.shot_id)
                    .one(db)
                    .await?
                    .ok_or(ModelError::EntityNotFound)?;
                let shot_folder = Self::ensure_for_shot(db, &shot).await?;
                ActiveModel {
                    project_id: ActiveValue::Set(shot.project_id),
                    parent_id: ActiveValue::Set(Some(shot_folder.id)),
                    name: ActiveValue::Set(folder_name(&format!("v{}", version.version_number))),
                    shot_version_id: ActiveValue::Set(Some(version.id)),
                    ..Default::default()
                }
                .insert(db)
                .await
                .map_err(Into::into)
            }
            Err(error) => Err(error),
        }
    }
}

/// Trim a generated folder name to the same limit as a user-created folder.
fn folder_name(raw: &str) -> String {
    let name: String = raw.trim().chars().take(120).collect();
    if name.is_empty() {
        "Untitled".to_string()
    } else {
        name
    }
}

impl ActiveModel {}

impl Entity {}
