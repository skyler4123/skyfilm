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
            "integrations",
            &[
                ("id", ColType::PkAuto),
                ("provider_key", ColType::String),
                ("endpoint_url", ColType::StringNull),
                ("credentials_json", ColType::JsonNull),
                ("config_json", ColType::JsonNull),
                ("enabled", ColType::BooleanWithDefault(true)),
                ("last_health_status", ColType::StringNull),
                ("last_health_message", ColType::StringNull),
                ("last_health_checked_at", ColType::TimestampWithTimeZoneNull),
                ("uid", ColType::UuidUniq),
            ],
            &[],
        )
        .await?;

        m.create_index(index(
            "uq_integrations_provider_key",
            "integrations",
            &["provider_key"],
            true,
        ))
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "integrations").await
    }
}
