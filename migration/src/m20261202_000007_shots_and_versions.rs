use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

use crate::helpers::index;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
#[allow(clippy::too_many_lines)]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "shots",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("project_id", ColType::BigInteger),
                ("scene_id", ColType::BigIntegerNull),
                // Logical FK to shot_versions(id); validated by
                // `shots::ActiveModel::activate_version`.
                ("active_version_id", ColType::BigIntegerNull),
                ("code", ColType::String),
                ("title", ColType::String),
                ("call_order", ColType::IntegerWithDefault(0)),
                ("status", ColType::StringWithDefault("draft".to_string())),
                ("notes", ColType::TextNull),
            ],
            &[("projects", ""), ("scenes?", "")],
        )
        .await?;
        m.create_index(index(
            "idx_shots_project_id",
            "shots",
            &["project_id"],
            false,
        ))
        .await?;
        m.create_index(index("idx_shots_scene_id", "shots", &["scene_id"], false))
            .await?;
        m.create_index(index(
            "idx_shots_active_version_id",
            "shots",
            &["active_version_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "uq_shots_project_code",
            "shots",
            &["project_id", "code"],
            true,
        ))
        .await?;

        create_table(
            m,
            "shot_versions",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("shot_id", ColType::BigInteger),
                ("camera_preset_version_id", ColType::BigIntegerNull),
                ("prompt_preset_version_id", ColType::BigIntegerNull),
                ("version_number", ColType::Integer),
                ("adapter_key", ColType::StringNull),
                ("workflow_profile_key", ColType::StringNull),
                ("external_job_id", ColType::StringNull),
                ("status", ColType::StringWithDefault("pending".to_string())),
                ("progress", ColType::IntegerWithDefault(0)),
                ("script_snapshot", ColType::TextNull),
                ("director_prompt", ColType::TextNull),
                ("compiled_prompt", ColType::TextNull),
                ("negative_prompt", ColType::TextNull),
                ("render_params_json", ColType::JsonNull),
                ("error_message", ColType::TextNull),
                ("started_at", ColType::TimestampWithTimeZoneNull),
                ("completed_at", ColType::TimestampWithTimeZoneNull),
            ],
            &[
                ("shots", ""),
                ("camera_preset_versions?", ""),
                ("prompt_preset_versions?", ""),
            ],
        )
        .await?;
        m.create_index(index(
            "uq_shot_versions_shot_version_number",
            "shot_versions",
            &["shot_id", "version_number"],
            true,
        ))
        .await?;
        m.create_index(index(
            "idx_shot_versions_camera_preset_version_id",
            "shot_versions",
            &["camera_preset_version_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_shot_versions_prompt_preset_version_id",
            "shot_versions",
            &["prompt_preset_version_id"],
            false,
        ))
        .await?;

        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "shot_versions").await?;
        drop_table(m, "shots").await?;
        Ok(())
    }
}
