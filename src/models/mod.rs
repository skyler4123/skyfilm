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
pub(crate) fn persisted_id(id: &ActiveValue<i64>) -> loco_rs::model::ModelResult<i64> {
    match id {
        ActiveValue::Set(id) | ActiveValue::Unchanged(id) => Ok(*id),
        ActiveValue::NotSet => Err(loco_rs::model::ModelError::msg(
            "model must be persisted before using this association",
        )),
    }
}
pub mod action_usage_events;
pub mod asset_versions;
pub mod asset_versions_shot_versions_link;
pub mod assets;
pub mod assets_shots_link;
pub mod camera_preset_versions;
pub mod camera_presets;
pub mod organization_memberships;
pub mod organizations;
pub mod production_events;
pub mod projects;
pub mod prompt_preset_versions;
pub mod prompt_presets;
pub mod render_adapter_configs;
pub mod scenes;
pub mod script_elements;
pub mod shot_version_outputs;
pub mod shot_version_outputs_shot_versions_link;
pub mod shot_versions;
pub mod shots;
pub mod shots_script_elements_link;
pub mod storage_usage_snapshots;
pub mod users;
