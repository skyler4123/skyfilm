//! Render adapter layer.
//!
//! Every renderer — a cloud ComfyUI deployment, Vast.ai, or the local Mock —
//! exposes the same submit/poll/fetch handshake. The render worker owns the
//! durable job state; adapters own the transport.

pub mod adapter;
mod mock;
mod service;
mod settings;

pub use adapter::{
    RenderAdapter, RenderAdapterConfig, RenderArtifact, RenderHandle, RenderProgress, RenderRequest,
};
pub use service::{enqueue, process, wait_for_terminal};
pub use settings::{MockSettings, RenderSettings};

/// Build the adapter registered under a shot version's `adapter_key`.
///
/// Add new adapters here; the worker and the rest of the render flow stay
/// unchanged.
#[must_use]
pub fn adapter_for(key: &str) -> Option<Box<dyn RenderAdapter>> {
    match key {
        "mock" => Some(Box::new(mock::MockAdapter)),
        _ => None,
    }
}

/// Adapter keys this build understands.
#[must_use]
pub fn supported_keys() -> &'static [&'static str] {
    &["mock"]
}
