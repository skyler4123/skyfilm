use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::dtos::files::FileSummary;

/// One character in a scene pool.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct PoolCharacterSummary {
    pub character_uid: String,
    pub name: String,
    pub slug: String,
    pub alias: String,
    pub prompt_override: Option<String>,
    #[ts(type = "number")]
    pub sort_order: i64,
    pub ref_file: Option<FileSummary>,
}

/// One location in a scene pool.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct PoolLocationSummary {
    pub location_uid: String,
    pub name: String,
    pub slug: String,
    pub prompt_override: Option<String>,
    pub is_primary: bool,
    #[ts(type = "number")]
    pub sort_order: i64,
    pub ref_file: Option<FileSummary>,
}

/// One image in a scene pool.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct PoolImageSummary {
    pub image_uid: String,
    pub name: String,
    pub role_label: String,
    #[ts(type = "number")]
    pub sort_order: i64,
    pub file: Option<FileSummary>,
}

/// One audio track in a scene pool.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct PoolAudioTrackSummary {
    pub audio_track_uid: String,
    pub name: String,
    pub role_label: String,
    #[ts(type = "number")]
    pub sort_order: i64,
    pub file: Option<FileSummary>,
}

/// The scene-version detail with its four pools.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct SceneVersionSummary {
    pub uid: String,
    pub scene_uid: String,
    #[ts(type = "number")]
    pub version_number: i64,
    pub title: String,
    pub shared_prompt: String,
    pub default_adapter_key: Option<String>,
    pub default_workflow_profile_key: Option<String>,
    pub has_ui_workflow: bool,
    pub has_api_workflow: bool,
    pub characters: Vec<PoolCharacterSummary>,
    pub locations: Vec<PoolLocationSummary>,
    pub images: Vec<PoolImageSummary>,
    pub audio_tracks: Vec<PoolAudioTrackSummary>,
}

/// The single-scene-version envelope.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct SceneVersionEnvelope {
    pub scene_version: SceneVersionSummary,
}

/// A successful scene-version mutation.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct SceneVersionMutationResponse {
    pub message: String,
    pub scene_version: SceneVersionSummary,
}

/// The create/update body for a scene version template.
#[derive(Debug, Clone, Default, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct SceneVersionParams {
    pub title: Option<String>,
    pub shared_prompt: Option<String>,
    pub default_adapter_key: Option<String>,
    pub default_workflow_profile_key: Option<String>,
}

/// Add a character to a scene pool.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct PoolCharacterParams {
    pub character_uid: String,
    pub alias: Option<String>,
    pub prompt_override: Option<String>,
    #[ts(type = "number | null")]
    pub sort_order: Option<i64>,
}

/// Add a location to a scene pool.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct PoolLocationParams {
    pub location_uid: String,
    pub prompt_override: Option<String>,
    pub is_primary: Option<bool>,
    #[ts(type = "number | null")]
    pub sort_order: Option<i64>,
}

/// Add an image to a scene pool.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct PoolImageParams {
    pub image_uid: String,
    pub role_label: Option<String>,
    #[ts(type = "number | null")]
    pub sort_order: Option<i64>,
}

/// Add an audio track to a scene pool.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct PoolAudioTrackParams {
    pub audio_track_uid: String,
    pub role_label: Option<String>,
    #[ts(type = "number | null")]
    pub sort_order: Option<i64>,
}

/// Update one pool member. Only the fields relevant to its kind are read.
#[derive(Debug, Clone, Default, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct PoolMemberUpdate {
    pub alias: Option<String>,
    pub prompt_override: Option<String>,
    pub is_primary: Option<bool>,
    pub role_label: Option<String>,
    #[ts(type = "number | null")]
    pub sort_order: Option<i64>,
}

/// Spawn new shot versions from this scene version. Omitting `shot_uids`
/// selects every shot in the scene.
#[derive(Debug, Clone, Default, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct SpawnShotVersionsParams {
    pub shot_uids: Option<Vec<String>>,
}

/// The result of a batch spawn.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct SpawnShotVersionsResponse {
    pub message: String,
    pub created: Vec<String>,
    pub skipped: Vec<String>,
}
