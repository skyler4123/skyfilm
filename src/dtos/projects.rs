use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::models::projects::{self, ProjectStatusCounts, ProjectWithCounts};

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

/// One project card in the Shell-First list.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ProjectListItem {
    pub uid: String,
    pub name: String,
    pub logline: Option<String>,
    pub status: String,
    pub updated_at: String,
    #[ts(type = "number")]
    pub default_fps: i64,
    #[ts(type = "number")]
    pub default_width: i64,
    #[ts(type = "number")]
    pub default_height: i64,
    #[ts(type = "number")]
    pub scene_count: u64,
    #[ts(type = "number")]
    pub shot_count: u64,
    #[ts(type = "number")]
    pub completed_shot_count: u64,
}

impl From<&ProjectWithCounts> for ProjectListItem {
    fn from(card: &ProjectWithCounts) -> Self {
        Self {
            uid: card.project.uid.to_string(),
            name: card.project.name.clone(),
            logline: card.project.logline.clone(),
            status: card.project.status.clone(),
            updated_at: card.project.updated_at.to_rfc3339(),
            default_fps: card.project.default_fps,
            default_width: card.project.default_width,
            default_height: card.project.default_height,
            scene_count: card.scene_count,
            shot_count: card.shot_count,
            completed_shot_count: card.completed_shot_count,
        }
    }
}

/// Per-status totals used by the filter tabs.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ProjectCounts {
    #[ts(type = "number")]
    pub all: u64,
    #[ts(type = "number")]
    pub draft: u64,
    #[ts(type = "number")]
    pub active: u64,
    #[ts(type = "number")]
    pub archived: u64,
}

impl From<ProjectStatusCounts> for ProjectCounts {
    fn from(counts: ProjectStatusCounts) -> Self {
        Self {
            all: counts.all,
            draft: counts.draft,
            active: counts.active,
            archived: counts.archived,
        }
    }
}

/// The list envelope for `GET /projects.json`.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ProjectsResponse {
    pub projects: Vec<ProjectListItem>,
    pub pagination: Pagination,
    pub counts: ProjectCounts,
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
