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
            "prompt_presets",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("project_id", ColType::BigIntegerNull),
                // Logical FK to prompt_preset_versions(id); validated by
                // `prompt_presets::ActiveModel::activate_version`.
                ("active_version_id", ColType::BigIntegerNull),
                ("name", ColType::String),
                ("category", ColType::StringNull),
            ],
            &[("projects?", "")],
        )
        .await?;
        m.create_index(index(
            "idx_prompt_presets_project_id",
            "prompt_presets",
            &["project_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_prompt_presets_active_version_id",
            "prompt_presets",
            &["active_version_id"],
            false,
        ))
        .await?;

        create_table(
            m,
            "prompt_preset_versions",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("prompt_preset_id", ColType::BigInteger),
                ("version_number", ColType::Integer),
                ("positive_fragment", ColType::TextNull),
                ("negative_fragment", ColType::TextNull),
                ("params_json", ColType::JsonNull),
            ],
            &[("prompt_presets", "")],
        )
        .await?;
        m.create_index(index(
            "uq_prompt_preset_versions_preset_version",
            "prompt_preset_versions",
            &["prompt_preset_id", "version_number"],
            true,
        ))
        .await?;

        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "prompt_preset_versions").await?;
        drop_table(m, "prompt_presets").await?;
        Ok(())
    }
}
