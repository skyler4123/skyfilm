use loco_rs::app::AppContext;
use loco_rs::Result;
use serde::Deserialize;

/// Integration tuning read from the free-form `settings.integrations` block.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct IntegrationSettings {
    /// Maximum time a provider connection check may take.
    pub request_timeout_ms: u64,
}

impl Default for IntegrationSettings {
    fn default() -> Self {
        Self {
            request_timeout_ms: 10_000,
        }
    }
}

impl IntegrationSettings {
    /// Read the typed integration settings from application config.
    ///
    /// # Errors
    /// Returns an error when `settings.integrations` does not match this shape.
    pub fn from_context(ctx: &AppContext) -> Result<Self> {
        let settings = ctx.config.settings::<AppSettings>()?;
        Ok(settings.integrations)
    }
}

/// Loco deserializes the whole `settings:` block, so reach the integration
/// settings through their `integrations` key.
#[derive(Debug, Default, Deserialize)]
struct AppSettings {
    #[serde(default)]
    integrations: IntegrationSettings,
}

#[cfg(test)]
mod tests {
    use super::{AppSettings, IntegrationSettings};

    #[test]
    fn reads_the_nested_integrations_block() {
        let settings: AppSettings = serde_json::from_value(serde_json::json!({
            "integrations": { "request_timeout_ms": 2500 }
        }))
        .expect("integration settings");

        assert_eq!(settings.integrations.request_timeout_ms, 2_500);
    }

    #[test]
    fn missing_integrations_block_uses_defaults() {
        let settings: AppSettings =
            serde_json::from_value(serde_json::json!({})).expect("empty settings");
        assert_eq!(
            settings.integrations.request_timeout_ms,
            IntegrationSettings::default().request_timeout_ms
        );
    }
}
