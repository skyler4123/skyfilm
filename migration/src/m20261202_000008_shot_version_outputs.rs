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
            "shot_version_outputs",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("shot_version_id", ColType::BigInteger),
                ("media_type", ColType::String),
                ("output_role", ColType::String),
                ("has_audio", ColType::BooleanWithDefault(false)),
                ("duration_ms", ColType::BigIntegerNull),
                ("fps", ColType::DoubleNull),
                ("width", ColType::IntegerNull),
                ("height", ColType::IntegerNull),
                ("frame_count", ColType::IntegerNull),
                ("byte_size", ColType::BigIntegerNull),
                ("storage_key", ColType::StringNull),
                ("mime_type", ColType::StringNull),
                ("sequence_manifest_json", ColType::JsonNull),
                ("metadata_json", ColType::JsonNull),
            ],
            &[("shot_versions", "")],
        )
        .await?;
        m.create_index(index(
            "idx_shot_version_outputs_shot_version_id",
            "shot_version_outputs",
            &["shot_version_id"],
            false,
        ))
        .await?;

        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "shot_version_outputs").await?;
        Ok(())
    }
}
