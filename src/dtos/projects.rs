use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::dtos::shot_versions::ShotVersionOutputSummary;
use crate::models::projects::{self, ProjectDashboard, ProjectStatusCounts, ProjectWithCounts};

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

/// The page data for the Shell-First project dashboard.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ProjectEnvelope {
    pub project: ProjectSummary,
    pub scenes: Vec<SceneDashboardSummary>,
    pub renderer_keys: Vec<String>,
    pub has_active_render: bool,
}

/// One scene in the project dashboard.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct SceneDashboardSummary {
    pub uid: String,
    #[ts(type = "number")]
    pub scene_number: i64,
    pub slugline: String,
    pub summary: Option<String>,
    pub status: String,
    pub scene_version_uid: Option<String>,
    pub shots: Vec<ShotDashboardSummary>,
}

/// One shot inside a scene.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ShotDashboardSummary {
    pub uid: String,
    pub code: String,
    pub title: String,
    pub status: String,
    pub versions: Vec<ShotVersionDashboardSummary>,
}

/// One shot version with its prompt, render state, and outputs.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ShotVersionDashboardSummary {
    pub uid: String,
    #[ts(type = "number")]
    pub version_number: i64,
    pub adapter_key: Option<String>,
    pub status: String,
    #[ts(type = "number")]
    pub progress: i64,
    pub director_prompt: Option<String>,
    pub error_message: Option<String>,
    pub outputs: Vec<ShotVersionOutputSummary>,
}

impl ProjectEnvelope {
    #[must_use]
    pub fn from_dashboard(dashboard: &ProjectDashboard, renderer_keys: Vec<String>) -> Self {
        Self {
            project: ProjectSummary::from(&dashboard.project),
            scenes: dashboard
                .scenes
                .iter()
                .map(|scene_dashboard| SceneDashboardSummary {
                    uid: scene_dashboard.scene.uid.to_string(),
                    scene_number: scene_dashboard.scene.scene_number,
                    slugline: scene_dashboard.scene.slugline.clone(),
                    summary: scene_dashboard.scene.summary.clone(),
                    status: scene_dashboard.scene.status.clone(),
                    scene_version_uid: scene_dashboard
                        .scene_version
                        .as_ref()
                        .map(|version| version.uid.to_string()),
                    shots: scene_dashboard
                        .shots
                        .iter()
                        .map(|shot_dashboard| ShotDashboardSummary {
                            uid: shot_dashboard.shot.uid.to_string(),
                            code: shot_dashboard.shot.code.clone(),
                            title: shot_dashboard.shot.title.clone(),
                            status: shot_dashboard.shot.status.clone(),
                            versions: shot_dashboard
                                .versions
                                .iter()
                                .map(|version_dashboard| ShotVersionDashboardSummary {
                                    uid: version_dashboard.version.uid.to_string(),
                                    version_number: version_dashboard.version.version_number,
                                    adapter_key: version_dashboard.version.adapter_key.clone(),
                                    status: version_dashboard.version.status.clone(),
                                    progress: version_dashboard.version.progress,
                                    director_prompt: version_dashboard
                                        .version
                                        .director_prompt
                                        .clone(),
                                    error_message: version_dashboard.version.error_message.clone(),
                                    outputs: version_dashboard
                                        .outputs
                                        .iter()
                                        .map(|output_dashboard| {
                                            ShotVersionOutputSummary::from_model(
                                                &output_dashboard.output,
                                                output_dashboard.file.as_ref(),
                                            )
                                        })
                                        .collect(),
                                })
                                .collect(),
                        })
                        .collect(),
                })
                .collect(),
            renderer_keys,
            has_active_render: dashboard.has_active_render,
        }
    }
}

/// A successful mutation. `message` is a translation key the client resolves.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ProjectMutationResponse {
    pub message: String,
    pub project: ProjectSummary,
}
