use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::models::projects;

pub use crate::dtos::common::{FieldError, MessageResponse, Pagination, ValidationErrors};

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
