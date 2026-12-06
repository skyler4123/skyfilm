use std::collections::HashMap;

use chrono::Utc;
use loco_rs::prelude::*;
use serde::Deserialize;

pub use super::_entities::integrations::{ActiveModel, Column, Entity, Model};

use crate::integrations::{
    provider_for, ConnectionReport, CredentialKind, IntegrationConnection, IntegrationProvider,
};

/// The request body for creating and updating an integration connection.
///
/// This type deliberately does not derive `Debug`: `credentials` carries
/// secrets and must never be printed.
#[derive(Deserialize)]
pub struct IntegrationParams {
    /// Base URL for the provider. Blank keeps the existing/default endpoint.
    pub endpoint_url: Option<String>,
    /// Secret fields keyed by the provider's credential field keys.
    pub credentials: Option<HashMap<String, String>>,
    /// Non-secret provider fields keyed by the provider's credential field keys.
    pub config: Option<HashMap<String, String>>,
    /// Defaults to `true` when the connection is first created.
    pub enabled: Option<bool>,
}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        let mut this = self;
        if insert {
            crate::models::assign_uid(&mut this.uid);
        } else if this.updated_at.is_unchanged() {
            this.updated_at = ActiveValue::Set(Utc::now().into());
        }
        Ok(this)
    }
}

impl Model {
    /// Find an integration by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no integration has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        Entity::find()
            .filter(Column::Uid.eq(uid))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Find one organization/provider connection.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the connection is not configured.
    pub async fn find_for_organization(
        db: &DatabaseConnection,
        organization_id: i64,
        provider_key: &str,
    ) -> ModelResult<Self> {
        Entity::find()
            .filter(Column::OrganizationId.eq(organization_id))
            .filter(Column::ProviderKey.eq(provider_key))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Find one connection for the local user's first organization.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the user has no organization or
    /// the connection is not configured.
    pub async fn find_for_user(
        db: &DatabaseConnection,
        user: &super::users::Model,
        provider_key: &str,
    ) -> ModelResult<Self> {
        let organization_id = organization_id_for_user(db, user).await?;
        Self::find_for_organization(db, organization_id, provider_key).await
    }

    /// Connections visible to the local user's first organization.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the user has no organization,
    /// or a database error when the query fails.
    pub async fn list_for_user(
        db: &DatabaseConnection,
        user: &super::users::Model,
    ) -> ModelResult<Vec<Self>> {
        let organization_id = organization_id_for_user(db, user).await?;
        Ok(Entity::find()
            .filter(Column::OrganizationId.eq(organization_id))
            .order_by_asc(Column::ProviderKey)
            .all(db)
            .await?)
    }

    /// Create or update a provider connection.
    ///
    /// Secret inputs are merged with the stored values so a form that leaves a
    /// secret blank does not erase it. Changing the endpoint or any credential
    /// clears the previous health result.
    ///
    /// # Errors
    /// Returns a not-found error for an unknown provider, a field error for an
    /// invalid endpoint or missing required field, or a database error.
    pub async fn save_for_user(
        db: &DatabaseConnection,
        user: &super::users::Model,
        provider_key: &str,
        params: &IntegrationParams,
    ) -> ModelResult<Self> {
        let provider = provider_for(provider_key).ok_or(ModelError::EntityNotFound)?;
        let organization_id = organization_id_for_user(db, user).await?;
        let existing = Entity::find()
            .filter(Column::OrganizationId.eq(organization_id))
            .filter(Column::ProviderKey.eq(provider_key))
            .one(db)
            .await?;

        let fields = provider.credential_fields();
        let mut credentials = existing
            .as_ref()
            .map_or_else(HashMap::new, Self::credentials);
        let mut config = existing.as_ref().map_or_else(HashMap::new, Self::config);

        if let Some(input) = &params.credentials {
            for field in fields
                .iter()
                .filter(|field| field.kind == CredentialKind::Secret)
            {
                if let Some(value) = input.get(field.key) {
                    set_or_remove(&mut credentials, field.key, value);
                }
            }
        }
        if let Some(input) = &params.config {
            for field in fields
                .iter()
                .filter(|field| field.kind != CredentialKind::Secret)
            {
                if let Some(value) = input.get(field.key) {
                    set_or_remove(&mut config, field.key, value);
                }
            }
        }

        validate_credentials(&fields, &credentials, &config)?;

        let endpoint_input = params
            .endpoint_url
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let endpoint_url = match endpoint_input {
            Some(endpoint) => {
                validate_endpoint(endpoint)?;
                Some(normalize_endpoint(endpoint))
            }
            None => existing
                .as_ref()
                .and_then(|model| model.endpoint_url.clone())
                .or_else(|| {
                    provider
                        .metadata()
                        .requires_endpoint
                        .then(|| provider.metadata().default_endpoint.to_string())
                }),
        };
        if provider.metadata().requires_endpoint && endpoint_url.is_none() {
            return Err(crate::models::field_error("endpoint_url", "required"));
        }

        let credentials_json = map_to_json(&credentials);
        let config_json = map_to_json(&config);
        let connection_changed = existing.as_ref().is_none_or(|model| {
            model.endpoint_url != endpoint_url
                || model.credentials_json != credentials_json
                || model.config_json != config_json
        });

        if let Some(existing) = existing {
            let mut active = existing.into_active_model();
            active.endpoint_url = ActiveValue::Set(endpoint_url);
            active.credentials_json = ActiveValue::Set(credentials_json);
            active.config_json = ActiveValue::Set(config_json);
            if let Some(enabled) = params.enabled {
                active.enabled = ActiveValue::Set(enabled);
            }
            if connection_changed {
                active.last_health_status = ActiveValue::Set(None);
                active.last_health_message = ActiveValue::Set(None);
                active.last_health_checked_at = ActiveValue::Set(None);
            }
            Ok(active.update(db).await?)
        } else {
            Ok(ActiveModel {
                organization_id: ActiveValue::Set(organization_id),
                provider_key: ActiveValue::Set(provider_key.to_string()),
                endpoint_url: ActiveValue::Set(endpoint_url),
                credentials_json: ActiveValue::Set(credentials_json),
                config_json: ActiveValue::Set(config_json),
                enabled: ActiveValue::Set(params.enabled.unwrap_or(true)),
                ..Default::default()
            }
            .insert(db)
            .await?)
        }
    }

    /// Delete a provider connection for the local user's first organization.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when the connection does not exist.
    pub async fn delete_for_user(
        db: &DatabaseConnection,
        user: &super::users::Model,
        provider_key: &str,
    ) -> ModelResult<()> {
        let integration = Self::find_for_user(db, user, provider_key).await?;
        integration.into_active_model().delete(db).await?;
        Ok(())
    }

    /// Persist the result of one connection check.
    ///
    /// # Errors
    /// Returns a database error when the update fails.
    pub async fn record_health(
        self,
        db: &DatabaseConnection,
        report: &ConnectionReport,
    ) -> ModelResult<Self> {
        let mut active = self.into_active_model();
        active.last_health_status = ActiveValue::Set(Some(report.status.as_str().to_string()));
        active.last_health_message = ActiveValue::Set(Some(report.message.to_string()));
        active.last_health_checked_at = ActiveValue::Set(Some(Utc::now().into()));
        Ok(active.update(db).await?)
    }

    /// Stored secret fields.
    #[must_use]
    pub fn credentials(&self) -> HashMap<String, String> {
        json_to_map(self.credentials_json.as_ref())
    }

    /// Stored non-secret provider fields.
    #[must_use]
    pub fn config(&self) -> HashMap<String, String> {
        json_to_map(self.config_json.as_ref())
    }

    /// Whether every required field for `provider` is present.
    #[must_use]
    pub fn is_configured(&self, provider: &dyn IntegrationProvider) -> bool {
        let credentials = self.credentials();
        let config = self.config();
        provider.credential_fields().iter().all(|field| {
            if !field.required {
                return true;
            }
            let map = if field.kind == CredentialKind::Secret {
                &credentials
            } else {
                &config
            };
            map.get(field.key)
                .is_some_and(|value| !value.trim().is_empty())
        })
    }

    /// Build the connection data a provider needs.
    #[must_use]
    pub fn connection(&self, provider: &dyn IntegrationProvider) -> IntegrationConnection {
        IntegrationConnection {
            endpoint_url: self
                .endpoint_url
                .clone()
                .unwrap_or_else(|| provider.metadata().default_endpoint.to_string()),
            credentials: self.credentials(),
            config: self.config(),
        }
    }
}

async fn organization_id_for_user(
    db: &DatabaseConnection,
    user: &super::users::Model,
) -> ModelResult<i64> {
    super::organization_memberships::Entity::find()
        .filter(super::organization_memberships::Column::UserId.eq(user.id))
        .order_by_asc(super::organization_memberships::Column::Id)
        .one(db)
        .await?
        .map(|membership| membership.organization_id)
        .ok_or(ModelError::EntityNotFound)
}

fn set_or_remove(map: &mut HashMap<String, String>, key: &str, value: &str) {
    let value = value.trim();
    if value.is_empty() {
        map.remove(key);
    } else {
        map.insert(key.to_string(), value.to_string());
    }
}

fn validate_credentials(
    fields: &[crate::integrations::CredentialField],
    credentials: &HashMap<String, String>,
    config: &HashMap<String, String>,
) -> ModelResult<()> {
    for field in fields {
        let map = if field.kind == CredentialKind::Secret {
            credentials
        } else {
            config
        };
        let value = map
            .get(field.key)
            .map(|value| value.trim())
            .filter(|value| !value.is_empty());
        if field.required && value.is_none() {
            return Err(crate::models::field_error(field.key, "required"));
        }
        if value.is_some_and(|value| value.chars().count() > 4096) {
            return Err(crate::models::field_error(field.key, "too_long"));
        }
    }
    Ok(())
}

fn validate_endpoint(value: &str) -> ModelResult<()> {
    if value.chars().count() > 2048 {
        return Err(crate::models::field_error("endpoint_url", "too_long"));
    }
    let parsed = url::Url::parse(value)
        .map_err(|_| crate::models::field_error("endpoint_url", "invalid"))?;
    let valid = matches!(parsed.scheme(), "http" | "https")
        && parsed.host_str().is_some()
        && parsed.username().is_empty()
        && parsed.password().is_none()
        && parsed.query().is_none()
        && parsed.fragment().is_none();
    if valid {
        Ok(())
    } else {
        Err(crate::models::field_error("endpoint_url", "invalid"))
    }
}

fn normalize_endpoint(value: &str) -> String {
    value.trim().trim_end_matches('/').to_string()
}

fn map_to_json(map: &HashMap<String, String>) -> Option<serde_json::Value> {
    if map.is_empty() {
        None
    } else {
        serde_json::to_value(map).ok()
    }
}

fn json_to_map(value: Option<&serde_json::Value>) -> HashMap<String, String> {
    value
        .and_then(|value| serde_json::from_value(value.clone()).ok())
        .unwrap_or_default()
}
