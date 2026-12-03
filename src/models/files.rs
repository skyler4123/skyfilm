use std::fmt::Write as _;
use std::path::Path;

use bytes::Bytes;
use loco_rs::prelude::*;
use loco_rs::storage::Storage;
use sha2::{Digest, Sha256};

pub use super::_entities::files::{ActiveModel, Column, Entity, Model};

/// One attachment arriving from a multipart upload.
pub struct FileUpload {
    pub original_name: String,
    pub content_type: Option<String>,
    pub bytes: Bytes,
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
    /// Find a file by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no file has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        Entity::find()
            .filter(Column::Uid.eq(uid))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Find a file the user can see through its folder's project organization.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the file does not exist or
    /// its project is outside the user's organizations.
    pub async fn find_for_user(
        db: &DatabaseConnection,
        uid: Uuid,
        user: &super::users::Model,
    ) -> ModelResult<Self> {
        let file = Self::find_by_uid(db, uid).await?;
        let folder = super::folders::Entity::find_by_id(file.folder_id)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        let project = super::projects::Entity::find_by_id(folder.project_id)
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)?;

        // Resolving the project for the user is the authorization check.
        super::projects::Model::find_for_user(db, project.uid, user).await?;
        Ok(file)
    }

    /// A page of files in one folder, newest first.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn list_for_folder(
        db: &DatabaseConnection,
        folder_id: i64,
        pagination: &query::PaginationQuery,
    ) -> Result<query::PageResponse<Self>> {
        query::paginate(
            db,
            Entity::find()
                .filter(Column::FolderId.eq(folder_id))
                .order_by_desc(Column::CreatedAt),
            None,
            pagination,
        )
        .await
    }

    /// Store one attachment in a project folder and record its metadata.
    ///
    /// The blob is uploaded through Loco storage and the database row is
    /// inserted afterwards. If the insert fails, the uploaded blob is removed
    /// best-effort so a failed request does not leave a permanent orphan.
    ///
    /// # Errors
    /// Returns a validation error for an empty or unsupported upload, or the
    /// storage/database error that aborted the operation.
    pub async fn create_from_upload(
        db: &DatabaseConnection,
        storage: &Storage,
        project: &super::projects::Model,
        folder: &super::folders::Model,
        upload: FileUpload,
    ) -> ModelResult<Self> {
        if folder.project_id != project.id {
            return Err(ModelError::EntityNotFound);
        }

        let original_name = safe_original_name(&upload.original_name)
            .ok_or_else(|| crate::models::field_error("file", "required"))?;
        if original_name.chars().count() > 255 {
            return Err(crate::models::field_error("file", "too_long"));
        }
        if upload.bytes.is_empty() {
            return Err(crate::models::field_error("file", "empty"));
        }

        let (content_type, kind) =
            resolve_media_type(&original_name, upload.content_type.as_deref())
                .ok_or_else(|| crate::models::field_error("file", "unsupported_type"))?;
        let byte_size = i64::try_from(upload.bytes.len())
            .map_err(|_| crate::models::field_error("file", "too_large"))?;

        let uid = Uuid::new_v4();
        let extension = storage_extension(&original_name, &content_type);
        let storage_key = format!("projects/{}/{}/{uid}.{extension}", project.uid, folder.uid);
        let checksum = sha256_hex(&upload.bytes);

        storage
            .upload(Path::new(&storage_key), &upload.bytes)
            .await
            .map_err(ModelError::wrap)?;

        let inserted = ActiveModel {
            uid: ActiveValue::Set(uid),
            folder_id: ActiveValue::Set(folder.id),
            original_name: ActiveValue::Set(original_name),
            storage_key: ActiveValue::Set(storage_key.clone()),
            content_type: ActiveValue::Set(content_type),
            kind: ActiveValue::Set(kind.to_string()),
            byte_size: ActiveValue::Set(byte_size),
            checksum: ActiveValue::Set(checksum),
            ..Default::default()
        }
        .insert(db)
        .await;

        match inserted {
            Ok(file) => Ok(file),
            Err(error) => {
                let _ = storage.delete(Path::new(&storage_key)).await;
                Err(error.into())
            }
        }
    }

    /// Load a file the user can see together with its stored bytes.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when the file or its blob is missing, or a
    /// storage/database error.
    pub async fn content_for_user(
        db: &DatabaseConnection,
        storage: &Storage,
        uid: Uuid,
        user: &super::users::Model,
    ) -> ModelResult<(Self, Vec<u8>)> {
        let file = Self::find_for_user(db, uid, user).await?;
        let path = Path::new(&file.storage_key);

        if !storage.exists(path).await.map_err(ModelError::wrap)? {
            return Err(ModelError::EntityNotFound);
        }

        let bytes = storage
            .download::<Vec<u8>>(path)
            .await
            .map_err(ModelError::wrap)?;
        Ok((file, bytes))
    }

    /// Delete a file the user can see, including its stored blob.
    ///
    /// # Errors
    /// Returns `EntityNotFound` for an invisible file, or a storage/database
    /// error. A missing blob is treated as already deleted.
    pub async fn delete_for_user(
        db: &DatabaseConnection,
        storage: &Storage,
        uid: Uuid,
        user: &super::users::Model,
    ) -> ModelResult<()> {
        let file = Self::find_for_user(db, uid, user).await?;
        storage
            .delete(Path::new(&file.storage_key))
            .await
            .map_err(ModelError::wrap)?;
        file.into_active_model().delete(db).await?;
        Ok(())
    }
}

/// The last path component of an upload, stripped of control characters.
fn safe_original_name(raw: &str) -> Option<String> {
    let normalized = raw.replace('\\', "/");
    let base = normalized.rsplit('/').next().unwrap_or_default().trim();
    let cleaned: String = base.chars().filter(|ch| !ch.is_control()).collect();
    let cleaned = cleaned.trim();
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned.to_string())
    }
}

/// Resolve the canonical MIME type and its media kind.
///
/// The filename extension wins when it is known: that keeps a client from
/// labelling a `.txt` as `image/png`. An unknown extension may still fall back
/// to the declared type, which covers uncommon formats browsers know about but
/// `mime_guess` does not.
fn resolve_media_type(
    original_name: &str,
    declared: Option<&str>,
) -> Option<(String, &'static str)> {
    if let Some(mime) = mime_guess::from_path(original_name).first() {
        let essence = mime.essence_str().to_string();
        return media_kind(&essence).map(|kind| (essence, kind));
    }

    let declared = declared
        .map(|value| {
            value
                .split(';')
                .next()
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase()
        })
        .filter(|value| !value.is_empty())?;

    media_kind(&declared).map(|kind| (declared, kind))
}

fn media_kind(content_type: &str) -> Option<&'static str> {
    if content_type == "image/svg+xml" {
        // SVG is an active document, not a passive image. Serving it inline
        // would create an avoidable same-origin script risk.
        return None;
    }

    if content_type.starts_with("image/") {
        Some("image")
    } else if content_type.starts_with("audio/") {
        Some("audio")
    } else if content_type.starts_with("video/") {
        Some("video")
    } else {
        None
    }
}

fn storage_extension(original_name: &str, content_type: &str) -> String {
    Path::new(original_name)
        .extension()
        .and_then(|extension| extension.to_str())
        .filter(|extension| {
            !extension.is_empty()
                && extension.len() <= 10
                && extension.chars().all(|ch| ch.is_ascii_alphanumeric())
        })
        .map(str::to_ascii_lowercase)
        .or_else(|| {
            mime_guess::get_mime_extensions_str(content_type)
                .and_then(|extensions| extensions.first())
                .map(|extension| (*extension).to_string())
        })
        .unwrap_or_else(|| "bin".to_string())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in &digest {
        write!(hex, "{byte:02x}").expect("writing to a String cannot fail");
    }
    hex
}

impl ActiveModel {}

impl Entity {}
