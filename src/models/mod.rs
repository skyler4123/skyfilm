use loco_rs::model::{ModelError, ModelResult};
use loco_rs::validation::{ModelValidationErrors, ValidationError};
use sea_orm::ActiveValue;
use uuid::Uuid;

// sea-orm writes `pub enum Relation {}` for tables with no relations, and
// `cargo loco db entities` rewrites these files, so the allow lives here.
// `unknown_lints` keeps toolchains older than the `empty_enums` lint quiet.
#[allow(unknown_lints, clippy::empty_enums)]
pub mod _entities;

/// Fill a public `uid` on insert when the caller did not provide one.
pub(crate) fn assign_uid(uid: &mut ActiveValue<Uuid>) {
    if uid.is_not_set() {
        *uid = ActiveValue::Set(Uuid::new_v4());
    }
}

/// Read the primary key of a persisted `ActiveModel`.
///
/// # Errors
/// Returns a validation error when the active model has not been saved yet.
pub(crate) fn persisted_id(id: &ActiveValue<i64>) -> ModelResult<i64> {
    match id {
        ActiveValue::Set(id) | ActiveValue::Unchanged(id) => Ok(*id),
        ActiveValue::NotSet => Err(ModelError::msg(
            "model must be persisted before using this association",
        )),
    }
}

/// Build the validation error the JSON API renders as a field-level 422.
pub(crate) fn field_error(field: &str, code: &str) -> ModelError {
    let mut errors = std::collections::BTreeMap::new();
    errors.insert(
        field.to_string(),
        vec![ValidationError {
            code: code.to_string(),
            message: None,
            params: std::collections::HashMap::new(),
        }],
    );
    ModelError::Validation(ModelValidationErrors { errors })
}

/// Build a validation error with a human-readable detail message.
pub(crate) fn field_error_with_message(field: &str, code: &str, message: &str) -> ModelError {
    let mut errors = std::collections::BTreeMap::new();
    errors.insert(
        field.to_string(),
        vec![ValidationError {
            code: code.to_string(),
            message: Some(message.to_string()),
            params: std::collections::HashMap::new(),
        }],
    );
    ModelError::Validation(ModelValidationErrors { errors })
}
pub mod action_usage_events;
pub mod audio_tracks;
pub mod camera_preset_versions;
pub mod camera_presets;
pub mod characters;
pub mod files;
pub mod folders;
pub mod images;
pub mod integrations;
pub mod library;
pub mod locations;
pub mod production_events;
pub mod projects;
pub mod prompt_preset_versions;
pub mod prompt_presets;
pub mod render_adapter_configs;
pub mod scene_version_audio_tracks;
pub mod scene_version_characters;
pub mod scene_version_images;
pub mod scene_version_locations;
pub mod scene_versions;
pub mod scenes;
pub mod script_elements;
pub mod shot_version_audio_tracks;
pub mod shot_version_characters;
pub mod shot_version_images;
pub mod shot_version_locations;
pub mod shot_version_outputs;
pub mod shot_version_outputs_shot_versions_link;
pub mod shot_version_workflows;
pub mod shot_versions;
pub mod shots;
pub mod shots_script_elements_link;
pub mod storage_usage_snapshots;
