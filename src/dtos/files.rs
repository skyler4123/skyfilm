use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::dtos::common::Pagination;
use crate::models::{files, folders};

/// The wire representation of a project's root folder.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct FolderSummary {
    pub uid: String,
    pub name: String,
    pub created_at: String,
}

impl From<&folders::Model> for FolderSummary {
    fn from(folder: &folders::Model) -> Self {
        Self {
            uid: folder.uid.to_string(),
            name: folder.name.clone(),
            created_at: folder.created_at.to_rfc3339(),
        }
    }
}

/// The wire representation of one stored file attachment.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct FileSummary {
    pub uid: String,
    pub original_name: String,
    pub content_type: String,
    pub kind: String,
    #[ts(type = "number")]
    pub byte_size: i64,
    pub checksum: String,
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
            content_url: format!("/files/{}/content", file.uid),
            created_at: file.created_at.to_rfc3339(),
        }
    }
}

/// The project folder plus one page of its files.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct FolderResponse {
    pub folder: FolderSummary,
    pub files: Vec<FileSummary>,
    pub pagination: Pagination,
}

/// The single-file envelope for `GET /files/{uid}`.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct FileEnvelope {
    pub file: FileSummary,
}

/// A successful upload. `message` is a translation key the client resolves.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct FileMutationResponse {
    pub message: String,
    pub file: FileSummary,
}
