use loco_rs::app::AppContext;
use loco_rs::Result;
use serde::Deserialize;

/// Render tuning read from the free-form `settings.render` block.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct RenderSettings {
    /// Adapter used when an older shot version does not name one.
    pub default_adapter: String,
    /// How long the worker waits between adapter status checks.
    pub poll_interval_ms: u64,
    /// Maximum time a render may stay in progress before it is failed.
    pub timeout_ms: u64,
    pub mock: MockSettings,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            default_adapter: "mock".to_string(),
            poll_interval_ms: 250,
            timeout_ms: 600_000,
            mock: MockSettings::default(),
        }
    }
}

impl RenderSettings {
    /// Read the typed render settings from application config.
    ///
    /// # Errors
    /// Returns an error when `settings.render` does not match this shape.
    pub fn from_context(ctx: &AppContext) -> Result<Self> {
        let settings = ctx.config.settings::<AppSettings>()?;
        Ok(settings.render)
    }
}

/// Loco deserializes the whole `settings:` block, so the render settings must
/// be reached through their `render` key.
#[derive(Debug, Default, Deserialize)]
struct AppSettings {
    #[serde(default)]
    render: RenderSettings,
}

#[cfg(test)]
mod tests {
    use super::{AppSettings, RenderSettings};

    #[test]
    fn reads_the_nested_render_block() {
        let settings: AppSettings = serde_json::from_value(serde_json::json!({
            "render": {
                "default_adapter": "mock",
                "poll_interval_ms": 0,
                "timeout_ms": 60_000,
                "mock": { "delay_ms": 0, "fail": false }
            }
        }))
        .expect("render settings");

        assert_eq!(settings.render.default_adapter, "mock");
        assert_eq!(settings.render.poll_interval_ms, 0);
        assert_eq!(settings.render.mock.delay_ms, 0);
    }

    #[test]
    fn missing_render_block_uses_defaults() {
        let settings: AppSettings =
            serde_json::from_value(serde_json::json!({})).expect("empty settings");
        assert_eq!(settings.render.default_adapter, "mock");
        assert_eq!(
            settings.render.poll_interval_ms,
            RenderSettings::default().poll_interval_ms
        );
    }
}

/// Mock renderer tuning. An adapter config's `config_json` can override these
/// per project or organization.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct MockSettings {
    /// Total simulated render duration.
    pub delay_ms: u64,
    /// Fail the simulated render instead of returning samples.
    pub fail: bool,
}

impl Default for MockSettings {
    fn default() -> Self {
        Self {
            delay_ms: 2_000,
            fail: false,
        }
    }
}
