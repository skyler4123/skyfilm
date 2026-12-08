use async_trait::async_trait;
use bytes::Bytes;
use chrono::{DateTime, Utc};
use loco_rs::app::AppContext;
use loco_rs::Result;
use serde_json::Value;
use uuid::Uuid;

use super::workflow_compiler::WorkflowBindings;

/// One local asset that must be uploaded before the workflow can run.
#[derive(Debug, Clone)]
pub struct RenderAsset {
    /// Matches a slot in `workflow.bindings`.
    pub slot_key: String,
    pub filename: String,
    pub content_type: String,
    pub bytes: Bytes,
}

/// Everything a renderer needs for one shot version.
///
/// This is assembled from the shot version's own render fields plus the
/// matching `render_adapter_configs` row. A future cloud adapter can serialize
/// it into an HTTP request without reaching back into the database.
#[derive(Debug, Clone)]
pub struct RenderRequest {
    pub shot_version_id: i64,
    pub shot_version_uid: Uuid,
    pub shot_code: String,
    pub version_number: i64,
    pub workflow_profile_key: Option<String>,
    pub director_prompt: Option<String>,
    pub compiled_prompt: Option<String>,
    pub negative_prompt: Option<String>,
    pub render_params: Value,
    pub config: RenderAdapterConfig,
    /// A stored API-format workflow. When present, it replaces the bundled
    /// profile workflow.
    pub workflow: Option<Value>,
    /// Slot/node paths for the stored workflow.
    pub bindings: Option<WorkflowBindings>,
    /// Local files to upload before submission.
    pub assets: Vec<RenderAsset>,
}

/// The connection details and free-form tuning from `render_adapter_configs`.
#[derive(Debug, Clone, Default)]
pub struct RenderAdapterConfig {
    pub endpoint_url: Option<String>,
    pub config_json: Option<serde_json::Value>,
}

/// A submitted remote render job.
#[derive(Debug, Clone)]
pub struct RenderHandle {
    pub external_job_id: String,
    pub submitted_at: DateTime<Utc>,
}

/// One status check of a remote render job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderProgress {
    Queued,
    Running { progress: i64 },
    Succeeded,
    Failed { message: String },
}

/// One rendered asset downloaded from the adapter.
#[derive(Debug, Clone)]
pub struct RenderArtifact {
    pub original_name: String,
    pub content_type: String,
    pub bytes: Bytes,
    /// Logical role such as `primary_video`, `preview_image`, or `audio`.
    pub output_role: String,
    pub has_audio: bool,
}

/// The seam every renderer implements.
///
/// The worker drives the same three steps for every adapter: submit, poll, then
/// fetch. A cloud adapter makes HTTP calls inside these methods; the local
/// Mock adapter simulates the same handshake in process.
#[async_trait]
pub trait RenderAdapter: Send + Sync {
    fn key(&self) -> &'static str;

    async fn submit(&self, ctx: &AppContext, request: &RenderRequest) -> Result<RenderHandle>;

    async fn poll(
        &self,
        ctx: &AppContext,
        request: &RenderRequest,
        handle: &RenderHandle,
    ) -> Result<RenderProgress>;

    async fn fetch(
        &self,
        ctx: &AppContext,
        request: &RenderRequest,
        handle: &RenderHandle,
    ) -> Result<Vec<RenderArtifact>>;
}
