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
            "assets",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("project_id", ColType::BigInteger),
                // Logical FK to asset_versions(id). SQLite cannot add the
                // constraint after both tables exist, and declaring it here
                // would make SeaORM drop the reciprocal has-many relation.
                ("locked_version_id", ColType::BigIntegerNull),
                ("asset_type", ColType::String),
                ("name", ColType::String),
                ("description", ColType::TextNull),
                ("tags_json", ColType::JsonNull),
                ("metadata_json", ColType::JsonNull),
            ],
            &[("projects", "")],
        )
        .await?;
        m.create_index(index(
            "idx_assets_project_id",
            "assets",
            &["project_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_assets_locked_version_id",
            "assets",
            &["locked_version_id"],
            false,
        ))
        .await?;

        create_table(
            m,
            "asset_versions",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("asset_id", ColType::BigInteger),
                ("version_number", ColType::Integer),
                ("notes", ColType::TextNull),
                ("prompt_override", ColType::TextNull),
                ("width", ColType::IntegerNull),
                ("height", ColType::IntegerNull),
                ("duration_ms", ColType::BigIntegerNull),
                ("byte_size", ColType::BigIntegerNull),
                ("checksum", ColType::StringNull),
                ("storage_key", ColType::StringNull),
                ("mime_type", ColType::StringNull),
                ("metadata_json", ColType::JsonNull),
            ],
            &[("assets", "")],
        )
        .await?;
        m.create_index(index(
            "uq_asset_versions_asset_version_number",
            "asset_versions",
            &["asset_id", "version_number"],
            true,
        ))
        .await?;

        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "asset_versions").await?;
        drop_table(m, "assets").await?;
        Ok(())
    }
}
