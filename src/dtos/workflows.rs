use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::models::shot_version_workflows;

/// The workflow state shown to the shot-version UI.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct WorkflowSummary {
    pub uid: String,
    pub scene_version_uid: Option<String>,
    pub origin: String,
    pub adapter_key: Option<String>,
    pub api_stale: bool,
    pub ui_available: bool,
    pub api_available: bool,
    pub last_synced_at: Option<String>,
    #[ts(type = "unknown")]
    pub bindings: Value,
    pub warnings: Vec<String>,
}

impl WorkflowSummary {
    #[must_use]
    pub fn from_model(
        workflow: &shot_version_workflows::Model,
        scene_version_uid: Option<String>,
    ) -> Self {
        let bindings = workflow
            .bindings_json
            .clone()
            .unwrap_or_else(|| serde_json::json!({ "version": 1, "slots": {} }));
        let warnings = if workflow.api_workflow_json.is_none() {
            vec!["workflow-api-missing".to_string()]
        } else if workflow.api_stale {
            vec!["workflow-api-stale".to_string()]
        } else {
            Vec::new()
        };
        Self {
            uid: workflow.uid.to_string(),
            scene_version_uid,
            origin: workflow.origin.clone(),
            adapter_key: workflow.adapter_key.clone(),
            api_stale: workflow.api_stale,
            ui_available: workflow.ui_workflow_json.is_some(),
            api_available: workflow.api_workflow_json.is_some(),
            last_synced_at: workflow.last_synced_at.map(|value| value.to_rfc3339()),
            bindings,
            warnings,
        }
    }
}

/// The single-workflow envelope.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct WorkflowEnvelope {
    pub workflow: Option<WorkflowSummary>,
}

/// A successful workflow mutation.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct WorkflowMutationResponse {
    pub message: String,
    pub workflow: WorkflowSummary,
}

/// The sync request. Provide UI JSON, API JSON, or both.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct WorkflowSyncParams {
    #[ts(type = "unknown | null")]
    pub ui_workflow_json: Option<Value>,
    #[ts(type = "unknown | null")]
    pub api_workflow_json: Option<Value>,
    #[ts(type = "unknown | null")]
    pub bindings_json: Option<Value>,
}

/// The seed request. `scene` copies the scene version template; `bundled`
/// copies the adapter's built-in sample.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct WorkflowSeedParams {
    pub source: String,
}
