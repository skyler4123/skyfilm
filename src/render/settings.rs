use loco_rs::app::AppContext;
use loco_rs::Result;
use serde::Deserialize;

/// Render tuning read from the free-form `settings.render` block.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct RenderSettings {
    /// Adapter used when a new version or an older version does not name one.
    pub default_adapter: String,
    /// Built-in ComfyUI workflow profile used for new versions.
    pub default_workflow_profile: Option<String>,
    /// How long the worker waits between adapter status checks.
    pub poll_interval_ms: u64,
    /// Maximum time a render may stay in progress before it is failed.
    pub timeout_ms: u64,
    /// How long a browser render form waits for a terminal state before
    /// redirecting back to the dashboard. The worker keeps running after this.
    pub wait_for_terminal_ms: u64,
    pub mock: MockSettings,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            default_adapter: "mock".to_string(),
            default_workflow_profile: None,
            poll_interval_ms: 250,
            timeout_ms: 600_000,
            wait_for_terminal_ms: 10_000,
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

    /// Defaults applied to a newly created shot version.
    ///
    /// The development configuration can point new versions at a real
    /// renderer and a bundled sample workflow. Tests keep the Mock adapter so
    /// the default suite never calls the network.
    #[must_use]
    pub fn new_version_defaults(&self) -> NewVersionDefaults {
        let adapter_key = if super::supported_keys().contains(&self.default_adapter.as_str()) {
            self.default_adapter.clone()
        } else {
            "mock".to_string()
        };

        if !matches!(adapter_key.as_str(), "comfyui" | "comfy_router") {
            return NewVersionDefaults {
                adapter_key,
                workflow_profile_key: None,
                director_prompt: None,
            };
        }

        let requested_profile = self
            .default_workflow_profile
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let default_profile = super::default_profile_key(&adapter_key)
            .expect("bundled adapters have a default profile");
        let profile = match requested_profile {
            Some(profile) if super::supported_profiles(&adapter_key).contains(&profile) => {
                profile.to_string()
            }
            _ => default_profile.to_string(),
        };
        let director_prompt = super::default_prompt_for_profile(&adapter_key, &profile);

        NewVersionDefaults {
            adapter_key,
            workflow_profile_key: Some(profile),
            director_prompt,
        }
    }
}

/// Adapter, workflow profile, and prompt for a newly created shot version.
#[derive(Debug, Clone)]
pub struct NewVersionDefaults {
    pub adapter_key: String,
    pub workflow_profile_key: Option<String>,
    pub director_prompt: Option<String>,
}

impl Default for NewVersionDefaults {
    fn default() -> Self {
        Self {
            adapter_key: "mock".to_string(),
            workflow_profile_key: None,
            director_prompt: None,
        }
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

    #[test]
    fn comfyui_defaults_include_the_sample_workflow_and_prompt() {
        let settings = RenderSettings {
            default_adapter: "comfyui".to_string(),
            default_workflow_profile: Some("vidu_q2_r2v".to_string()),
            ..RenderSettings::default()
        };

        let defaults = settings.new_version_defaults();
        assert_eq!(defaults.adapter_key, "comfyui");
        assert_eq!(
            defaults.workflow_profile_key.as_deref(),
            Some("vidu_q2_r2v")
        );
        assert!(defaults
            .director_prompt
            .as_deref()
            .is_some_and(|prompt| prompt.contains("red-haired woman")));
    }

    #[test]
    fn router_defaults_use_the_wan_sample_prompt() {
        let settings = RenderSettings {
            default_adapter: "comfy_router".to_string(),
            default_workflow_profile: Some("wan2_7_r2v".to_string()),
            ..RenderSettings::default()
        };

        let defaults = settings.new_version_defaults();
        assert_eq!(defaults.adapter_key, "comfy_router");
        assert_eq!(defaults.workflow_profile_key.as_deref(), Some("wan2_7_r2v"));
        assert!(defaults
            .director_prompt
            .as_deref()
            .is_some_and(|prompt| prompt.contains("reference image 1")));
    }

    #[test]
    fn mock_defaults_do_not_apply_a_workflow_profile() {
        let defaults = RenderSettings::default().new_version_defaults();
        assert_eq!(defaults.adapter_key, "mock");
        assert!(defaults.workflow_profile_key.is_none());
        assert!(defaults.director_prompt.is_none());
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
