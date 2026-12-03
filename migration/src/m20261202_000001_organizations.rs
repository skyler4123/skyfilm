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
            "organizations",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("name", ColType::String),
                ("slug", ColType::StringUniq),
                ("plan_tier", ColType::StringWithDefault("free".to_string())),
                ("status", ColType::StringWithDefault("active".to_string())),
                ("settings_json", ColType::JsonNull),
            ],
            &[],
        )
        .await?;

        create_table(
            m,
            "organization_memberships",
            &[
                ("id", ColType::PkAuto),
                ("organization_id", ColType::BigInteger),
                ("user_id", ColType::BigInteger),
                ("role", ColType::StringWithDefault("member".to_string())),
            ],
            &[("organizations", ""), ("users", "")],
        )
        .await?;

        m.create_index(index(
            "uq_organization_memberships_org_user",
            "organization_memberships",
            &["organization_id", "user_id"],
            true,
        ))
        .await?;
        m.create_index(index(
            "idx_organization_memberships_user_id",
            "organization_memberships",
            &["user_id"],
            false,
        ))
        .await?;

        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "organization_memberships").await?;
        drop_table(m, "organizations").await?;
        Ok(())
    }
}
