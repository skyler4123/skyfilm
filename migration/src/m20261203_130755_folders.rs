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
            "folders",
            &[
                ("id", ColType::PkAuto),
                ("name", ColType::String),
                ("uid", ColType::UuidUniq),
            ],
            &[("project", "")],
        )
        .await?;

        // Skyfilm has one root folder per project. The unique index is the
        // database-level guard for that invariant; do not insert a second
        // folder for the same project.
        m.create_index(index(
            "uq_folders_project_id",
            "folders",
            &["project_id"],
            true,
        ))
        .await?;

        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "folders").await
    }
}
