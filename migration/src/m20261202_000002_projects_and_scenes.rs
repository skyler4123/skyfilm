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
            "projects",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("organization_id", ColType::BigIntegerNull),
                ("name", ColType::String),
                ("logline", ColType::TextNull),
                ("default_fps", ColType::IntegerWithDefault(24)),
                ("default_width", ColType::IntegerWithDefault(1920)),
                ("default_height", ColType::IntegerWithDefault(1080)),
                ("status", ColType::StringWithDefault("draft".to_string())),
                ("metadata_json", ColType::JsonNull),
            ],
            &[("organizations?", "")],
        )
        .await?;
        m.create_index(index(
            "idx_projects_organization_id",
            "projects",
            &["organization_id"],
            false,
        ))
        .await?;

        create_table(
            m,
            "scenes",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("project_id", ColType::BigInteger),
                ("scene_number", ColType::Integer),
                ("slugline", ColType::String),
                ("summary", ColType::TextNull),
                ("position", ColType::IntegerWithDefault(0)),
                ("status", ColType::StringWithDefault("draft".to_string())),
            ],
            &[("projects", "")],
        )
        .await?;
        m.create_index(index(
            "uq_scenes_project_scene_number",
            "scenes",
            &["project_id", "scene_number"],
            true,
        ))
        .await?;

        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "scenes").await?;
        drop_table(m, "projects").await?;
        Ok(())
    }
}
