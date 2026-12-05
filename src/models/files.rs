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

/// A validated upload with all metadata computed before storage is touched.
struct PreparedUpload {
    uid: Uuid,
    original_name: String,
    content_type: String,
    kind: &'static str,
    byte_size: i64,
    checksum: String,
    extension: String,
    width: Option<i64>,
    height: Option<i64>,
    bytes: Bytes,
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
    /// Pass `kind` as `image`, `audio`, or `video` to filter the folder's
    /// mixed media by type.
    ///
    /// # Errors
    /// Returns a validation error for an unknown kind, or a database error.
    pub async fn list_for_folder(
        db: &DatabaseConnection,
        folder_id: i64,
        kind: Option<&str>,
        pagination: &query::PaginationQuery,
    ) -> ModelResult<query::PageResponse<Self>> {
        let mut query = Entity::find()
            .filter(Column::FolderId.eq(folder_id))
            .order_by_desc(Column::CreatedAt);

        if let Some(kind) = kind {
            if !matches!(kind, "image" | "audio" | "video") {
                return Err(crate::models::field_error("kind", "invalid"));
            }
            query = query.filter(Column::Kind.eq(kind));
        }

        query::paginate(db, query, None, pagination)
            .await
            .map_err(|error| ModelError::msg(&error.to_string()))
    }

    /// Every file in a project, including files in nested folders.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn list_for_project(
        db: &DatabaseConnection,
        project_id: i64,
    ) -> ModelResult<Vec<Self>> {
        Ok(Entity::find()
            .inner_join(super::folders::Entity)
            .filter(super::folders::Column::ProjectId.eq(project_id))
            .all(db)
            .await?)
    }

    /// Store one attachment in a project folder and record its metadata.
    ///
    /// # Errors
    /// Returns the validation or storage/database error that aborted the
    /// operation.
    pub async fn create_from_upload(
        db: &DatabaseConnection,
        storage: &Storage,
        project: &super::projects::Model,
        folder: &super::folders::Model,
        upload: FileUpload,
    ) -> ModelResult<Self> {
        let mut files =
            Self::create_from_uploads(db, storage, project, folder, vec![upload]).await?;
        files
            .pop()
            .ok_or_else(|| ModelError::msg("upload produced no file"))
    }

    /// Store one or more attachments in a project folder.
    ///
    /// All uploads are validated before any bytes are written. Blobs are
    /// uploaded first, then all metadata rows are inserted in one transaction.
    /// A failure removes any blobs already written so a request does not leave
    /// permanent orphans.
    ///
    /// # Errors
    /// Returns a validation error for an empty, unsupported, or oversized
    /// upload, or the storage/database error that aborted the operation.
    pub async fn create_from_uploads(
        db: &DatabaseConnection,
        storage: &Storage,
        project: &super::projects::Model,
        folder: &super::folders::Model,
        uploads: Vec<FileUpload>,
    ) -> ModelResult<Vec<Self>> {
        if folder.project_id != project.id {
            return Err(ModelError::EntityNotFound);
        }
        if uploads.is_empty() {
            return Err(crate::models::field_error("file", "required"));
        }

        let prepared = uploads
            .into_iter()
            .map(prepare_upload)
            .collect::<ModelResult<Vec<_>>>()?;

        let mut storage_keys = Vec::with_capacity(prepared.len());
        for upload in &prepared {
            let storage_key = format!(
                "projects/{}/{}/{}.{}",
                project.uid, folder.uid, upload.uid, upload.extension
            );
            if let Err(error) = storage.upload(Path::new(&storage_key), &upload.bytes).await {
                cleanup_blobs(storage, &storage_keys).await;
                return Err(ModelError::wrap(error));
            }
            storage_keys.push(storage_key);
        }

        let inserted = async {
            let txn = db.begin().await?;
            let mut inserted = Vec::with_capacity(prepared.len());

            for (upload, storage_key) in prepared.iter().zip(storage_keys.iter()) {
                let file = ActiveModel {
                    uid: ActiveValue::Set(upload.uid),
                    folder_id: ActiveValue::Set(folder.id),
                    original_name: ActiveValue::Set(upload.original_name.clone()),
                    storage_key: ActiveValue::Set(storage_key.clone()),
                    content_type: ActiveValue::Set(upload.content_type.clone()),
                    kind: ActiveValue::Set(upload.kind.to_string()),
                    byte_size: ActiveValue::Set(upload.byte_size),
                    checksum: ActiveValue::Set(upload.checksum.clone()),
                    width: ActiveValue::Set(upload.width),
                    height: ActiveValue::Set(upload.height),
                    ..Default::default()
                }
                .insert(&txn)
                .await?;
                inserted.push(file);
            }

            txn.commit().await?;
            Ok(inserted)
        }
        .await;

        match inserted {
            Ok(files) => Ok(files),
            Err(error) => {
                cleanup_blobs(storage, &storage_keys).await;
                Err(error)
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

async fn cleanup_blobs(storage: &Storage, storage_keys: &[String]) {
    for storage_key in storage_keys {
        let _ = storage.delete(Path::new(storage_key)).await;
    }
}

fn prepare_upload(upload: FileUpload) -> ModelResult<PreparedUpload> {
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
    let extension = storage_extension(&original_name, &content_type);
    let checksum = sha256_hex(&upload.bytes);
    let (width, height) = media_dimensions(kind, &upload.bytes);

    Ok(PreparedUpload {
        uid: Uuid::new_v4(),
        original_name,
        content_type,
        kind,
        byte_size,
        checksum,
        extension,
        width,
        height,
        bytes: upload.bytes,
    })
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

/// Pixel dimensions for images and common ISO-BMFF video containers.
///
/// Audio and unsupported video containers keep their metadata columns null;
/// the client renders those as an em dash.
fn media_dimensions(kind: &str, bytes: &[u8]) -> (Option<i64>, Option<i64>) {
    let dimensions = match kind {
        "image" => imagesize::blob_size(bytes).ok().and_then(|size| {
            Some((
                i64::try_from(size.width).ok()?,
                i64::try_from(size.height).ok()?,
            ))
        }),
        "video" => mp4_dimensions(bytes),
        _ => None,
    };

    match dimensions {
        Some((width, height)) if width > 0 && height > 0 => (Some(width), Some(height)),
        _ => (None, None),
    }
}

/// Read the first non-zero `tkhd` track dimensions from an MP4/MOV file.
///
/// Only the box headers needed for `moov/trak/tkhd` are inspected. Invalid or
/// unsupported files simply return `None`; they have already passed the
/// extension-based media validation.
fn mp4_dimensions(bytes: &[u8]) -> Option<(i64, i64)> {
    find_tkhd_dimensions(bytes)
}

fn find_tkhd_dimensions(data: &[u8]) -> Option<(i64, i64)> {
    let mut offset = 0usize;

    while offset.checked_add(8)? <= data.len() {
        let size32 = u32::from_be_bytes(data.get(offset..offset + 4)?.try_into().ok()?);
        let kind = data.get(offset + 4..offset + 8)?;
        let (header_size, box_size) = match size32 {
            1 => {
                if offset.checked_add(16)? > data.len() {
                    return None;
                }
                let size64 =
                    u64::from_be_bytes(data.get(offset + 8..offset + 16)?.try_into().ok()?);
                (16usize, usize::try_from(size64).ok()?)
            }
            0 => (8usize, data.len().saturating_sub(offset)),
            size => (8usize, usize::try_from(size).ok()?),
        };

        if box_size < header_size || offset.checked_add(box_size)? > data.len() {
            return None;
        }

        let body = data.get(offset + header_size..offset + box_size)?;
        if kind == b"tkhd" {
            if let Some(dimensions) = tkhd_dimensions(body) {
                return Some(dimensions);
            }
        } else if matches!(kind, b"moov" | b"trak" | b"mdia") {
            if let Some(dimensions) = find_tkhd_dimensions(body) {
                return Some(dimensions);
            }
        }

        offset = offset.checked_add(box_size)?;
    }

    None
}

fn tkhd_dimensions(body: &[u8]) -> Option<(i64, i64)> {
    let version = *body.first()?;
    let width_offset = if version == 1 { 88 } else { 76 };
    let width = u32::from_be_bytes(body.get(width_offset..width_offset + 4)?.try_into().ok()?);
    let height = u32::from_be_bytes(
        body.get(width_offset + 4..width_offset + 8)?
            .try_into()
            .ok()?,
    );

    let width = i64::from(width / 65_536);
    let height = i64::from(height / 65_536);
    (width > 0 && height > 0).then_some((width, height))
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
