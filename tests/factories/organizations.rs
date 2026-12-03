use loco_rs::prelude::*;
use skyfilm::models::{organization_memberships, organizations};

use super::{fake_company, unique_slug, Factory};

/// Build a persisted organization.
#[derive(Clone, Default)]
pub struct OrganizationFactory {
    name: Option<String>,
    slug: Option<String>,
    plan_tier: Option<String>,
    status: Option<String>,
    settings_json: Option<serde_json::Value>,
}

impl OrganizationFactory {
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    #[must_use]
    pub fn slug(mut self, slug: impl Into<String>) -> Self {
        self.slug = Some(slug.into());
        self
    }

    #[must_use]
    pub fn plan_tier(mut self, plan_tier: impl Into<String>) -> Self {
        self.plan_tier = Some(plan_tier.into());
        self
    }

    #[must_use]
    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    #[must_use]
    pub fn with_settings(mut self, settings: serde_json::Value) -> Self {
        self.settings_json = Some(settings);
        self
    }
}

#[async_trait::async_trait]
impl Factory for OrganizationFactory {
    type Model = organizations::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        organizations::ActiveModel {
            name: ActiveValue::Set(self.name.unwrap_or_else(fake_company)),
            slug: ActiveValue::Set(self.slug.unwrap_or_else(|| unique_slug("org"))),
            plan_tier: ActiveValue::Set(self.plan_tier.unwrap_or_else(|| "free".to_string())),
            status: ActiveValue::Set(self.status.unwrap_or_else(|| "active".to_string())),
            settings_json: ActiveValue::Set(self.settings_json),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

/// Build a persisted membership between an organization and a user.
#[derive(Clone, Default)]
pub struct OrganizationMembershipFactory {
    organization_id: Option<i64>,
    user_id: Option<i64>,
    role: Option<String>,
}

impl OrganizationMembershipFactory {
    #[must_use]
    pub fn for_organization(mut self, organization: &organizations::Model) -> Self {
        self.organization_id = Some(organization.id);
        self
    }

    #[must_use]
    pub fn for_user(mut self, user: &skyfilm::models::users::Model) -> Self {
        self.user_id = Some(user.id);
        self
    }

    #[must_use]
    pub fn role(mut self, role: impl Into<String>) -> Self {
        self.role = Some(role.into());
        self
    }
}

#[async_trait::async_trait]
impl Factory for OrganizationMembershipFactory {
    type Model = organization_memberships::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let organization_id = match self.organization_id {
            Some(id) => id,
            None => organization().create(db).await?.id,
        };
        let user_id = match self.user_id {
            Some(id) => id,
            None => super::users::user().create(db).await?.id,
        };

        organization_memberships::ActiveModel {
            organization_id: ActiveValue::Set(organization_id),
            user_id: ActiveValue::Set(user_id),
            role: ActiveValue::Set(self.role.unwrap_or_else(|| "member".to_string())),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

#[must_use]
pub fn organization() -> OrganizationFactory {
    OrganizationFactory::default()
}

#[must_use]
pub fn organization_membership() -> OrganizationMembershipFactory {
    OrganizationMembershipFactory::default()
}
