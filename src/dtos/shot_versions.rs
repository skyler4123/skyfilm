use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::dtos::files::{FileSummary, FolderSummary};
use crate::models::{shot_version_outputs, shot_versions};

/// The wire representation of one shot version and its render state.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ShotVersionSummary {
    pub uid: String,
    pub shot_uid: String,
    pub shot_code: String,
    #[ts(type = "number")]
    pub version_number: i64,
    pub adapter_key: Option<String>,
    pub workflow_profile_key: Option<String>,
    pub status: String,
    #[ts(type = "number")]
    pub progress: i64,
    pub external_job_id: Option<String>,
    pub error_message: Option<String>,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub folder: Option<FolderSummary>,
    pub outputs: Vec<ShotVersionOutputSummary>,
}

/// One rendered asset, linked to its stored file.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ShotVersionOutputSummary {
    pub uid: String,
    pub media_type: String,
    pub output_role: String,
    pub has_audio: bool,
    #[ts(type = "number | null")]
    pub width: Option<i64>,
    #[ts(type = "number | null")]
    pub height: Option<i64>,
    #[ts(type = "number | null")]
    pub byte_size: Option<i64>,
    pub mime_type: Option<String>,
    pub file: Option<FileSummary>,
    pub created_at: String,
}

impl ShotVersionOutputSummary {
    #[must_use]
    pub fn from_model(
        output: &shot_version_outputs::Model,
        file: Option<&crate::models::files::Model>,
    ) -> Self {
        Self {
            uid: output.uid.to_string(),
            media_type: output.media_type.clone(),
            output_role: output.output_role.clone(),
            has_audio: output.has_audio,
            width: output.width,
            height: output.height,
            byte_size: output.byte_size,
            mime_type: output.mime_type.clone(),
            file: file.map(FileSummary::from),
            created_at: output.created_at.to_rfc3339(),
        }
    }
}

impl ShotVersionSummary {
    #[must_use]
    pub fn from_parts(
        version: &shot_versions::Model,
        shot_uid: &str,
        shot_code: &str,
        folder: Option<FolderSummary>,
        outputs: Vec<ShotVersionOutputSummary>,
    ) -> Self {
        Self {
            uid: version.uid.to_string(),
            shot_uid: shot_uid.to_string(),
            shot_code: shot_code.to_string(),
            version_number: version.version_number,
            adapter_key: version.adapter_key.clone(),
            workflow_profile_key: version.workflow_profile_key.clone(),
            status: version.status.clone(),
            progress: version.progress,
            external_job_id: version.external_job_id.clone(),
            error_message: version.error_message.clone(),
            started_at: version.started_at.map(|value| value.to_rfc3339()),
            completed_at: version.completed_at.map(|value| value.to_rfc3339()),
            folder,
            outputs,
        }
    }
}

/// The single-version envelope for `GET .../versions/{uid}`.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ShotVersionEnvelope {
    pub shot_version: ShotVersionSummary,
}

/// A successful render request. `message` is a translation key.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct RenderMutationResponse {
    pub message: String,
    pub shot_version: ShotVersionSummary,
}
