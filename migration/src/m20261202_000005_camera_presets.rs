use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

use crate::helpers::index;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "camera_presets",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("project_id", ColType::BigIntegerNull),
                // Logical FK to camera_preset_versions(id); validated by
                // `camera_presets::ActiveModel::activate_version`.
                ("active_version_id", ColType::BigIntegerNull),
                ("name", ColType::String),
            ],
            &[("projects?", "")],
        )
        .await?;
        m.create_index(index(
            "idx_camera_presets_project_id",
            "camera_presets",
            &["project_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_camera_presets_active_version_id",
            "camera_presets",
            &["active_version_id"],
            false,
        ))
        .await?;

        create_table(
            m,
            "camera_preset_versions",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("camera_preset_id", ColType::BigInteger),
                ("version_number", ColType::Integer),
                ("framing", ColType::StringNull),
                ("camera_movement", ColType::StringNull),
                ("lens_spec", ColType::StringNull),
                ("lighting_spec", ColType::StringNull),
                ("prompt_fragment", ColType::TextNull),
                ("params_json", ColType::JsonNull),
            ],
            &[("camera_presets", "")],
        )
        .await?;
        m.create_index(index(
            "uq_camera_preset_versions_preset_version",
            "camera_preset_versions",
            &["camera_preset_id", "version_number"],
            true,
        ))
        .await?;

        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "camera_preset_versions").await?;
        drop_table(m, "camera_presets").await?;
        Ok(())
    }
}
