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
            "script_elements",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("project_id", ColType::BigInteger),
                ("scene_id", ColType::BigInteger),
                ("character_asset_id", ColType::BigIntegerNull),
                ("element_type", ColType::String),
                ("content", ColType::Text),
                ("position", ColType::IntegerWithDefault(0)),
            ],
            &[
                ("projects", ""),
                ("scenes", ""),
                ("assets?", "character_asset_id"),
            ],
        )
        .await?;
        m.create_index(index(
            "idx_script_elements_project_id",
            "script_elements",
            &["project_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_script_elements_scene_id",
            "script_elements",
            &["scene_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_script_elements_character_asset_id",
            "script_elements",
            &["character_asset_id"],
            false,
        ))
        .await?;

        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "script_elements").await?;
        Ok(())
    }
}
