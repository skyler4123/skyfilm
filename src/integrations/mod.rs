//! Integration provider layer.
//!
//! An integration is an account-level connection to an external service. The
//! providers here own connection checks only; persistence and page rendering
//! stay in `models::integrations`, the DTOs, and the controller.

mod comfyui;
mod provider;
mod runcomfy;
mod settings;

pub use provider::{
    ConnectionReport, CredentialField, CredentialKind, HealthStatus, IntegrationConnection,
    IntegrationProvider, ProviderMetadata,
};
pub use settings::IntegrationSettings;

/// Providers this build understands.
///
/// Adding a provider means adding a file here, registering it in this list, and
/// adding its Fluent keys.
#[must_use]
pub fn all_providers() -> Vec<Box<dyn IntegrationProvider>> {
    vec![
        Box::new(comfyui::ComfyUiProvider),
        Box::new(runcomfy::RunComfyProvider),
    ]
}

/// Find the provider registered under `key`.
#[must_use]
pub fn provider_for(key: &str) -> Option<Box<dyn IntegrationProvider>> {
    all_providers()
        .into_iter()
        .find(|provider| provider.metadata().key == key)
}

/// Provider keys this build understands.
#[must_use]
pub fn supported_keys() -> Vec<&'static str> {
    all_providers()
        .iter()
        .map(|provider| provider.metadata().key)
        .collect()
}
