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
            "files",
            &[
                ("id", ColType::PkAuto),
                ("original_name", ColType::String),
                ("storage_key", ColType::StringUniq),
                ("content_type", ColType::String),
                ("kind", ColType::String),
                ("byte_size", ColType::BigInteger),
                ("checksum", ColType::String),
                ("width", ColType::IntegerNull),
                ("height", ColType::IntegerNull),
                ("uid", ColType::UuidUniq),
            ],
            &[("folder", "")],
        )
        .await?;

        m.create_index(index("idx_files_folder_id", "files", &["folder_id"], false))
            .await?;

        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "files").await
    }
}
