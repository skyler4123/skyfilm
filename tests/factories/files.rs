use loco_rs::prelude::*;
use skyfilm::models::{files, folders, projects};

use super::{unique_suffix, Factory};

/// Build a persisted file metadata row.
///
/// This factory records metadata only; it does not upload a blob. Use the
/// upload endpoint or `files::Model::create_from_upload` when the test also
/// needs stored bytes.
#[derive(Clone, Default)]
pub struct FileFactory {
    folder_id: Option<i64>,
    project_id: Option<i64>,
    original_name: Option<String>,
    content_type: Option<String>,
    kind: Option<String>,
    byte_size: Option<i64>,
}

impl FileFactory {
    #[must_use]
    pub fn for_folder(mut self, folder: &folders::Model) -> Self {
        self.folder_id = Some(folder.id);
        self
    }

    #[must_use]
    pub fn for_project(mut self, project: &projects::Model) -> Self {
        self.project_id = Some(project.id);
        self
    }

    #[must_use]
    pub fn original_name(mut self, name: impl Into<String>) -> Self {
        self.original_name = Some(name.into());
        self
    }

    #[must_use]
    pub fn content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
        self
    }

    #[must_use]
    pub fn kind(mut self, kind: impl Into<String>) -> Self {
        self.kind = Some(kind.into());
        self
    }

    #[must_use]
    pub fn byte_size(mut self, byte_size: i64) -> Self {
        self.byte_size = Some(byte_size);
        self
    }
}

#[async_trait::async_trait]
impl Factory for FileFactory {
    type Model = files::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let folder_id = match (self.folder_id, self.project_id) {
            (Some(folder_id), _) => folder_id,
            (None, Some(project_id)) => folders::Model::find_for_project(db, project_id).await?.id,
            (None, None) => {
                let project = super::projects::project().create(db).await?;
                project
                    .folder(db)
                    .await?
                    .ok_or(ModelError::EntityNotFound)?
                    .id
            }
        };

        let unique = unique_suffix();
        files::ActiveModel {
            folder_id: ActiveValue::Set(folder_id),
            original_name: ActiveValue::Set(
                self.original_name
                    .unwrap_or_else(|| format!("sample-{unique}.png")),
            ),
            storage_key: ActiveValue::Set(format!("test/{unique}.png")),
            content_type: ActiveValue::Set(
                self.content_type.unwrap_or_else(|| "image/png".to_string()),
            ),
            kind: ActiveValue::Set(self.kind.unwrap_or_else(|| "image".to_string())),
            byte_size: ActiveValue::Set(self.byte_size.unwrap_or(1)),
            checksum: ActiveValue::Set("0".repeat(64)),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

#[must_use]
pub fn file() -> FileFactory {
    FileFactory::default()
}
