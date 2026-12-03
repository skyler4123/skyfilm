use loco_rs::controller::views::pagination::PagerMeta;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::models::projects;

/// The wire representation of one project.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ProjectSummary {
    pub uid: String,
    pub name: String,
    pub logline: Option<String>,
    pub status: String,
    pub updated_at: String,
}

impl From<&projects::Model> for ProjectSummary {
    fn from(project: &projects::Model) -> Self {
        Self {
            uid: project.uid.to_string(),
            name: project.name.clone(),
            logline: project.logline.clone(),
            status: project.status.clone(),
            updated_at: project.updated_at.to_rfc3339(),
        }
    }
}

/// Pagination metadata shared by Shell-First list responses.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct Pagination {
    #[ts(type = "number")]
    pub page: u64,
    #[ts(type = "number")]
    pub page_size: u64,
    #[ts(type = "number")]
    pub total_pages: u64,
    #[ts(type = "number")]
    pub total_items: u64,
}

impl From<PagerMeta> for Pagination {
    fn from(meta: PagerMeta) -> Self {
        Self {
            page: meta.page,
            page_size: meta.page_size,
            total_pages: meta.total_pages,
            total_items: meta.total_items,
        }
    }
}

/// The list envelope for `GET /projects.json`.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ProjectsResponse {
    pub projects: Vec<ProjectSummary>,
    pub pagination: Pagination,
}

/// The single-project envelope for `GET /projects/{uid}.json`.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ProjectEnvelope {
    pub project: ProjectSummary,
}

/// A successful mutation. `message` is a translation key the client resolves.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ProjectMutationResponse {
    pub message: String,
    pub project: ProjectSummary,
}

/// A successful mutation without a resource.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct MessageResponse {
    pub message: String,
}

/// One field-level validation error. The client maps `code` to Fluent copy.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct FieldError {
    pub field: String,
    pub code: String,
}

/// The error envelope for 422 and 404 responses.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ValidationErrors {
    pub errors: Vec<FieldError>,
}
