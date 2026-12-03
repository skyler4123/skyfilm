use async_trait::async_trait;
use loco_rs::{
    app::{AppContext, Initializer},
    hash,
    prelude::*,
};
use tracing::info;

use crate::models::{organization_memberships, organizations, users};

/// Startup initializer that guarantees the local default organization, user,
/// and owner membership exist.
///
/// Skyfilm is pre-release and local-first. The organization/user tables stay in
/// the schema for future auth and teams, but today every app request acts as
/// the default user. Init is idempotent: it creates only the records that are
/// missing and never updates an existing one.
pub struct InitInitializer;

#[async_trait]
impl Initializer for InitInitializer {
    fn name(&self) -> String {
        "init".to_string()
    }

    async fn before_run(&self, ctx: &AppContext) -> Result<()> {
        ensure_defaults(&ctx.db).await
    }
}

/// Ensure the default organization, user, and owner membership exist.
///
/// # Errors
/// Returns a database error when the transaction fails, or an error when the
/// password hash cannot be created. Startup must fail rather than serve an app
/// whose local user is missing.
pub async fn ensure_defaults(db: &DatabaseConnection) -> Result<()> {
    let txn = db.begin().await?;

    let organization = match organizations::Entity::find()
        .filter(organizations::Column::Slug.eq(organizations::DEFAULT_SLUG))
        .one(&txn)
        .await?
    {
        Some(organization) => organization,
        None => {
            let organization = organizations::ActiveModel {
                name: ActiveValue::Set(organizations::DEFAULT_NAME.to_string()),
                slug: ActiveValue::Set(organizations::DEFAULT_SLUG.to_string()),
                plan_tier: ActiveValue::Set("free".to_string()),
                status: ActiveValue::Set("active".to_string()),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
            info!(
                organization = organizations::DEFAULT_SLUG,
                "created default organization"
            );
            organization
        }
    };

    let user = match users::Entity::find()
        .filter(users::Column::Email.eq(users::DEFAULT_EMAIL))
        .one(&txn)
        .await?
    {
        Some(user) => user,
        None => {
            let password = hash::hash_password(users::DEFAULT_PASSWORD)?;
            let user = users::ActiveModel {
                email: ActiveValue::Set(users::DEFAULT_EMAIL.to_string()),
                password: ActiveValue::Set(password),
                name: ActiveValue::Set(users::DEFAULT_NAME.to_string()),
                ..Default::default()
            }
            .insert(&txn)
            .await?;

            // `before_save` generates a random pid/api_key on insert. The local
            // default has a stable identity so fixtures and tests can rely on
            // it and so a deleted/recreated database behaves the same way.
            let user = users::ActiveModel {
                pid: ActiveValue::Set(users::DEFAULT_PID),
                api_key: ActiveValue::Set(users::DEFAULT_API_KEY.to_string()),
                ..user.into_active_model()
            }
            .update(&txn)
            .await?;

            info!(user = users::DEFAULT_EMAIL, "created default user");
            user
        }
    };

    if organization_memberships::Entity::find()
        .filter(organization_memberships::Column::OrganizationId.eq(organization.id))
        .filter(organization_memberships::Column::UserId.eq(user.id))
        .one(&txn)
        .await?
        .is_none()
    {
        organization_memberships::ActiveModel {
            organization_id: ActiveValue::Set(organization.id),
            user_id: ActiveValue::Set(user.id),
            role: ActiveValue::Set("owner".to_string()),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        info!("created default organization membership");
    }

    txn.commit().await?;
    Ok(())
}
