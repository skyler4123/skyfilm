use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

use crate::helpers::index;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
#[allow(clippy::too_many_lines)]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "render_adapter_configs",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("organization_id", ColType::BigIntegerNull),
                ("project_id", ColType::BigIntegerNull),
                ("name", ColType::String),
                ("adapter_key", ColType::String),
                ("endpoint_url", ColType::StringNull),
                ("enabled", ColType::BooleanWithDefault(true)),
                ("config_json", ColType::JsonNull),
                ("last_health_status", ColType::StringNull),
                ("last_health_checked_at", ColType::TimestampWithTimeZoneNull),
            ],
            &[("organizations?", ""), ("projects?", "")],
        )
        .await?;
        m.create_index(index(
            "idx_render_adapter_configs_organization_id",
            "render_adapter_configs",
            &["organization_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_render_adapter_configs_project_id",
            "render_adapter_configs",
            &["project_id"],
            false,
        ))
        .await?;

        create_table_without_timestamps(
            m,
            "production_events",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("organization_id", ColType::BigIntegerNull),
                ("project_id", ColType::BigInteger),
                ("user_id", ColType::BigIntegerNull),
                ("event_name", ColType::String),
                ("target_table", ColType::StringNull),
                ("target_record_id", ColType::BigIntegerNull),
                ("payload_json", ColType::JsonNull),
                ("created_at", ColType::TimestampWithTimeZone),
            ],
            &[("organizations?", ""), ("projects", ""), ("users?", "")],
        )
        .await?;
        m.create_index(index(
            "idx_production_events_organization_id",
            "production_events",
            &["organization_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_production_events_project_id",
            "production_events",
            &["project_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_production_events_user_id",
            "production_events",
            &["user_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_production_events_created_at",
            "production_events",
            &["created_at"],
            false,
        ))
        .await?;

        create_table(
            m,
            "storage_usage_snapshots",
            &[
                ("id", ColType::PkAuto),
                ("organization_id", ColType::BigIntegerNull),
                ("project_id", ColType::BigIntegerNull),
                ("total_bytes", ColType::BigIntegerWithDefault(0)),
                ("asset_versions_bytes", ColType::BigIntegerWithDefault(0)),
                (
                    "shot_version_outputs_bytes",
                    ColType::BigIntegerWithDefault(0),
                ),
                ("recorded_at", ColType::TimestampWithTimeZone),
            ],
            &[("organizations?", ""), ("projects?", "")],
        )
        .await?;
        m.create_index(index(
            "idx_storage_usage_snapshots_organization_id",
            "storage_usage_snapshots",
            &["organization_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_storage_usage_snapshots_project_id",
            "storage_usage_snapshots",
            &["project_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_storage_usage_snapshots_recorded_at",
            "storage_usage_snapshots",
            &["recorded_at"],
            false,
        ))
        .await?;

        create_table(
            m,
            "action_usage_events",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("organization_id", ColType::BigIntegerNull),
                ("project_id", ColType::BigIntegerNull),
                ("user_id", ColType::BigIntegerNull),
                ("action_key", ColType::String),
                ("quantity", ColType::IntegerWithDefault(1)),
                ("billable", ColType::BooleanWithDefault(false)),
                ("charge_cents", ColType::IntegerWithDefault(0)),
                ("metadata_json", ColType::JsonNull),
                ("occurred_at", ColType::TimestampWithTimeZone),
            ],
            &[("organizations?", ""), ("projects?", ""), ("users?", "")],
        )
        .await?;
        m.create_index(index(
            "idx_action_usage_events_organization_id",
            "action_usage_events",
            &["organization_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_action_usage_events_project_id",
            "action_usage_events",
            &["project_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_action_usage_events_user_id",
            "action_usage_events",
            &["user_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_action_usage_events_occurred_at",
            "action_usage_events",
            &["occurred_at"],
            false,
        ))
        .await?;

        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "action_usage_events").await?;
        drop_table(m, "storage_usage_snapshots").await?;
        drop_table(m, "production_events").await?;
        drop_table(m, "render_adapter_configs").await?;
        Ok(())
    }
}
