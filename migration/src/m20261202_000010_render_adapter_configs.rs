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
            "render_adapter_configs",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("project_id", ColType::BigIntegerNull),
                ("name", ColType::String),
                ("adapter_key", ColType::String),
                ("endpoint_url", ColType::StringNull),
                ("enabled", ColType::BooleanWithDefault(true)),
                ("config_json", ColType::JsonNull),
                ("last_health_status", ColType::StringNull),
                ("last_health_checked_at", ColType::TimestampWithTimeZoneNull),
            ],
            &[("projects?", "")],
        )
        .await?;
        m.create_index(index(
            "idx_render_adapter_configs_project_id",
            "render_adapter_configs",
            &["project_id"],
            false,
        ))
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "render_adapter_configs").await
    }
}
