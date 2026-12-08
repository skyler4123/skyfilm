//! Render adapter layer.
//!
//! Every renderer — a cloud ComfyUI deployment, Comfy Router, Vast.ai, or the
//! local Mock — exposes the same submit/poll/fetch handshake. The render worker
//! owns the durable job state; adapters own the transport.

pub mod adapter;
mod comfy_router;
mod comfyui;
mod mock;
mod sample;
mod service;
mod settings;
pub mod workflow_compiler;

pub use adapter::{
    RenderAdapter, RenderAdapterConfig, RenderArtifact, RenderAsset, RenderHandle, RenderProgress,
    RenderRequest,
};
pub use service::{enqueue, process, wait_for_terminal};
pub use settings::{MockSettings, NewVersionDefaults, RenderSettings};

/// Build the adapter registered under a shot version's `adapter_key`.
///
/// Add new adapters here; the worker and the rest of the render flow stay
/// unchanged.
#[must_use]
pub fn adapter_for(key: &str) -> Option<Box<dyn RenderAdapter>> {
    match key {
        "mock" => Some(Box::new(mock::MockAdapter)),
        "comfyui" => Some(Box::new(comfyui::ComfyUiAdapter)),
        "comfy_router" => Some(Box::new(comfy_router::ComfyRouterAdapter)),
        _ => None,
    }
}

/// Adapter keys this build understands.
#[must_use]
pub fn supported_keys() -> &'static [&'static str] {
    &["mock", "comfyui", "comfy_router"]
}

/// Default workflow profile for an adapter, when it has a bundled sample.
#[must_use]
pub fn default_profile_key(adapter_key: &str) -> Option<&'static str> {
    match adapter_key {
        "comfyui" => Some(comfyui::default_profile_key()),
        "comfy_router" => Some(comfy_router::default_profile_key()),
        _ => None,
    }
}

/// Built-in workflow profiles for an adapter.
#[must_use]
pub fn supported_profiles(adapter_key: &str) -> &'static [&'static str] {
    match adapter_key {
        "comfyui" => comfyui::supported_profiles(),
        "comfy_router" => comfy_router::supported_profiles(),
        _ => &[],
    }
}

/// Bundled sample prompt for an adapter/profile pair.
#[must_use]
pub fn default_prompt_for_profile(adapter_key: &str, profile: &str) -> Option<String> {
    match adapter_key {
        "comfyui" => comfyui::default_prompt_for_profile(profile),
        "comfy_router" => comfy_router::default_prompt_for_profile(profile),
        _ => None,
    }
}

/// The bundled ComfyUI API workflow used to seed a new shot workflow.
///
/// # Errors
/// Returns an error when the embedded sample is not valid JSON.
pub fn comfyui_bundled_workflow() -> loco_rs::Result<serde_json::Value> {
    comfyui::bundled_api_workflow()
}

/// The prompt/seed node in the bundled ComfyUI workflow.
#[must_use]
pub fn comfyui_bundled_prompt_node() -> &'static str {
    comfyui::bundled_prompt_node()
}

/// The image nodes in the bundled ComfyUI workflow, in subject order.
#[must_use]
pub fn comfyui_bundled_image_nodes() -> Vec<&'static str> {
    comfyui::bundled_image_nodes()
}
