use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::dtos::common::Pagination;
use crate::models::{files, folders, projects};

/// The wire representation of a folder.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct FolderSummary {
    pub uid: String,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&folders::Model> for FolderSummary {
    fn from(folder: &folders::Model) -> Self {
        Self {
            uid: folder.uid.to_string(),
            name: folder.name.clone(),
            created_at: folder.created_at.to_rfc3339(),
            updated_at: folder.updated_at.to_rfc3339(),
        }
    }
}

/// The wire representation of one stored file attachment.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct FileSummary {
    pub uid: String,
    pub original_name: String,
    pub content_type: String,
    pub kind: String,
    #[ts(type = "number")]
    pub byte_size: i64,
    pub checksum: String,
    #[ts(type = "number | null")]
    pub width: Option<i64>,
    #[ts(type = "number | null")]
    pub height: Option<i64>,
    pub content_url: String,
    pub created_at: String,
}

impl From<&files::Model> for FileSummary {
    fn from(file: &files::Model) -> Self {
        Self {
            uid: file.uid.to_string(),
            original_name: file.original_name.clone(),
            content_type: file.content_type.clone(),
            kind: file.kind.clone(),
            byte_size: file.byte_size,
            checksum: file.checksum.clone(),
            width: file.width,
            height: file.height,
            content_url: format!("/files/{}/content", file.uid),
            created_at: file.created_at.to_rfc3339(),
        }
    }
}

/// The project identity shown on an Assets page.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ProjectRef {
    pub uid: String,
    pub name: String,
}

impl From<&projects::Model> for ProjectRef {
    fn from(project: &projects::Model) -> Self {
        Self {
            uid: project.uid.to_string(),
            name: project.name.clone(),
        }
    }
}

/// A folder plus its breadcrumb, child folders, and one page of files.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct FolderContentsResponse {
    pub project: ProjectRef,
    pub folder: FolderSummary,
    pub breadcrumb: Vec<FolderSummary>,
    pub folders: Vec<FolderSummary>,
    pub files: Vec<FileSummary>,
    pub pagination: Pagination,
}

/// The single-file envelope for `GET /files/{uid}`.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct FileEnvelope {
    pub file: FileSummary,
}

/// A successful folder creation. `message` is a translation key.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct FolderMutationResponse {
    pub message: String,
    pub folder: FolderSummary,
}

/// A successful upload. `message` is a translation key the client resolves.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct FilesMutationResponse {
    pub message: String,
    pub files: Vec<FileSummary>,
}
