use std::time::Duration;

use async_trait::async_trait;
use bytes::Bytes;
use chrono::Utc;
use loco_rs::app::AppContext;
use loco_rs::{Error, Result};
use reqwest::header::LOCATION;
use reqwest::redirect::Policy;
use reqwest::StatusCode;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::integrations::provider_for;
use crate::models::integrations;

use super::adapter::{RenderAdapter, RenderArtifact, RenderHandle, RenderProgress, RenderRequest};
use super::sample::{self, SampleImage};
use super::workflow_compiler::{patch_workflow, set_input};

const DEFAULT_PROFILE: &str = "vidu_q2_r2v";
const SUPPORTED_PROFILES: &[&str] = &[DEFAULT_PROFILE];
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);
const PROMPT_NODE: &str = "41";

/// A bundled ComfyUI API-format workflow and its inputs.
struct WorkflowProfile {
    key: &'static str,
    workflow_json: &'static str,
    prompt_node: &'static str,
    images: &'static [SampleImage],
}

const VIDU_Q2_R2V_PROFILE: WorkflowProfile = WorkflowProfile {
    key: DEFAULT_PROFILE,
    workflow_json: sample::VIDU_Q2_R2V_WORKFLOW_JSON,
    prompt_node: PROMPT_NODE,
    images: sample::REFERENCE_IMAGES,
};

/// Render through a ComfyUI Cloud connection.
///
/// The adapter resolves its credentials from the enabled `comfyui`
/// integration. Renderer tuning still lives in the matching
/// `render_adapter_configs` row; this adapter only needs the endpoint and key.
pub struct ComfyUiAdapter;

#[async_trait]
impl RenderAdapter for ComfyUiAdapter {
    fn key(&self) -> &'static str {
        "comfyui"
    }

    async fn submit(&self, ctx: &AppContext, request: &RenderRequest) -> Result<RenderHandle> {
        let connection = resolve_connection(ctx, request).await?;
        let client = http_client()?;
        let seed = request.render_params.get("seed").and_then(Value::as_u64);
        let (workflow, source) = if let Some(stored) = &request.workflow {
            let mut workflow = stored.clone();
            if let Some(bindings) = &request.bindings {
                let prompt = request
                    .compiled_prompt
                    .as_deref()
                    .or(request.director_prompt.as_deref());
                patch_workflow(&mut workflow, bindings, prompt, seed)
                    .map_err(|error| Error::string(&format!("workflow patch failed: {error}")))?;
            }
            for asset in &request.assets {
                let uploaded = upload_image(
                    &client,
                    &connection,
                    &asset.filename,
                    &asset.content_type,
                    &asset.bytes,
                )
                .await?;
                if let Some(bindings) = &request.bindings {
                    if let Some(slot) = bindings.slots.get(&asset.slot_key) {
                        set_input(&mut workflow, slot, Value::String(uploaded))
                            .map_err(|error| Error::string(&error))?;
                    }
                }
            }
            (workflow, "stored")
        } else {
            let profile = resolve_profile(request)?;
            let mut workflow = build_workflow(profile, request)?;
            for image in profile.images {
                let uploaded = upload_image(
                    &client,
                    &connection,
                    image.filename,
                    image.content_type,
                    image.bytes,
                )
                .await?;
                set_workflow_input(&mut workflow, image.node, "image", Value::String(uploaded))?;
            }
            (workflow, profile.key)
        };

        let payload = json!({
            "prompt": workflow,
            "extra_data": {
                "api_key_comfy_org": &connection.api_key,
            },
        });
        let response = client
            .post(api_url(&connection.endpoint, "/api/prompt"))
            .header("X-API-Key", &connection.api_key)
            .header("Accept", "application/json")
            .json(&payload)
            .send()
            .await
            .map_err(transport_error)?;

        let status = response.status();
        let body = response_json(response).await?;
        if !status.is_success() {
            return Err(provider_error(status, &body));
        }
        reject_node_errors(&body)?;
        if let Some(error) = body.get("error").filter(|value| !value.is_null()) {
            return Err(Error::string(&format!(
                "ComfyUI Cloud rejected the workflow: {}",
                truncated_json(error)
            )));
        }

        let prompt_id = body
            .get("prompt_id")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| Error::string("ComfyUI Cloud returned no prompt id"))?;

        tracing::info!(
            shot_version_id = request.shot_version_id,
            workflow_source = source,
            prompt_id = prompt_id,
            "submitted ComfyUI Cloud render"
        );

        Ok(RenderHandle {
            external_job_id: prompt_id.to_string(),
            submitted_at: Utc::now(),
        })
    }

    async fn poll(
        &self,
        ctx: &AppContext,
        request: &RenderRequest,
        handle: &RenderHandle,
    ) -> Result<RenderProgress> {
        let connection = resolve_connection(ctx, request).await?;
        let client = http_client()?;
        let response = client
            .get(api_url(
                &connection.endpoint,
                &format!("/api/job/{}/status", handle.external_job_id),
            ))
            .header("X-API-Key", &connection.api_key)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(transport_error)?;

        let status = response.status();
        if status == StatusCode::NOT_FOUND {
            // The prompt was accepted but the status view can lag briefly.
            return Ok(RenderProgress::Queued);
        }
        let body = response_json(response).await?;
        if !status.is_success() {
            return Err(provider_error(status, &body));
        }

        let state = body
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("queued");
        let error_message = body.get("error_message").and_then(Value::as_str);
        Ok(progress_from_status(state, error_message))
    }

    async fn fetch(
        &self,
        ctx: &AppContext,
        request: &RenderRequest,
        handle: &RenderHandle,
    ) -> Result<Vec<RenderArtifact>> {
        let connection = resolve_connection(ctx, request).await?;
        let client = http_client()?;
        let response = client
            .get(api_url(
                &connection.endpoint,
                &format!("/api/jobs/{}", handle.external_job_id),
            ))
            .header("X-API-Key", &connection.api_key)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(transport_error)?;

        let status = response.status();
        let body = response_json(response).await?;
        if !status.is_success() {
            return Err(provider_error(status, &body));
        }
        if let Some(error) = body.get("execution_error").filter(|value| !value.is_null()) {
            return Err(Error::string(&format!(
                "ComfyUI Cloud execution failed: {}",
                truncated_json(error)
            )));
        }

        let Some(outputs) = body.get("outputs") else {
            return Ok(Vec::new());
        };
        let files = output_files(outputs);
        if files.is_empty() {
            return Ok(Vec::new());
        }

        let has_audio = request
            .render_params
            .get("audio")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let mut artifacts = Vec::with_capacity(files.len());
        for file in files {
            let bytes = download_output(&client, &connection, &file).await?;
            let content_type = output_content_type(&file.filename, &file.kind);
            let output_role = output_role(&content_type);
            artifacts.push(RenderArtifact {
                original_name: file.filename,
                content_type: content_type.clone(),
                bytes,
                output_role: output_role.to_string(),
                has_audio: has_audio && content_type.starts_with("video/"),
            });
        }
        Ok(artifacts)
    }
}

/// The profile used when a version does not name one.
#[must_use]
pub fn default_profile_key() -> &'static str {
    DEFAULT_PROFILE
}

/// Built-in ComfyUI workflow profile keys.
#[must_use]
pub fn supported_profiles() -> &'static [&'static str] {
    SUPPORTED_PROFILES
}

/// The bundled API-format workflow, parsed as JSON.
///
/// # Errors
/// Returns an error when the embedded sample is not valid JSON.
pub fn bundled_api_workflow() -> Result<Value> {
    serde_json::from_str(VIDU_Q2_R2V_PROFILE.workflow_json)
        .map_err(|error| Error::string(&format!("invalid bundled ComfyUI workflow: {error}")))
}

/// The node that receives the prompt and seed in the bundled workflow.
#[must_use]
pub fn bundled_prompt_node() -> &'static str {
    VIDU_Q2_R2V_PROFILE.prompt_node
}

/// The `LoadImage` nodes in the bundled workflow, in subject order.
#[must_use]
pub fn bundled_image_nodes() -> Vec<&'static str> {
    VIDU_Q2_R2V_PROFILE
        .images
        .iter()
        .map(|image| image.node)
        .collect()
}

/// Read the sample prompt embedded in a bundled workflow.
///
/// New shot versions use this as their default director prompt so the first
/// render matches the sample without the artist retyping it.
#[must_use]
pub fn default_prompt_for_profile(profile_key: &str) -> Option<String> {
    profile_for(profile_key)?;
    sample::workflow_prompt()
}

struct Connection {
    endpoint: String,
    api_key: String,
}

#[derive(Deserialize)]
struct UploadResponse {
    name: String,
    subfolder: Option<String>,
}

#[derive(Deserialize)]
struct OutputFileRef {
    filename: String,
    #[serde(default)]
    subfolder: String,
    #[serde(rename = "type", default = "output_kind")]
    kind: String,
}

fn output_kind() -> String {
    "output".to_string()
}

async fn resolve_connection(ctx: &AppContext, request: &RenderRequest) -> Result<Connection> {
    let integration = integrations::Entity::find()
        .filter(integrations::Column::ProviderKey.eq("comfyui"))
        .one(&ctx.db)
        .await?
        .ok_or_else(|| {
            Error::string("ComfyUI integration is not configured. Add it on /integrations.")
        })?;

    if !integration.enabled {
        return Err(Error::string("ComfyUI integration is disabled"));
    }

    let api_key = integration
        .credentials()
        .remove("api_key")
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| Error::string("ComfyUI integration has no API key"))?;
    let endpoint = request
        .config
        .endpoint_url
        .clone()
        .or_else(|| integration.endpoint_url.clone())
        .or_else(|| {
            provider_for("comfyui").map(|provider| provider.metadata().default_endpoint.to_string())
        })
        .unwrap_or_else(|| "https://cloud.comfy.org".to_string());

    Ok(Connection {
        endpoint: endpoint.trim_end_matches('/').to_string(),
        api_key,
    })
}

fn resolve_profile(request: &RenderRequest) -> Result<&'static WorkflowProfile> {
    let key = request
        .workflow_profile_key
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .or_else(|| {
            request
                .config
                .config_json
                .as_ref()
                .and_then(|value| value.get("workflow_profile"))
                .and_then(Value::as_str)
        })
        .unwrap_or(DEFAULT_PROFILE);
    profile_for(key).ok_or_else(|| {
        let supported = SUPPORTED_PROFILES.join(", ");
        Error::string(&format!(
            "unknown ComfyUI workflow profile '{key}'; supported profiles: {supported}"
        ))
    })
}

fn profile_for(key: &str) -> Option<&'static WorkflowProfile> {
    match key {
        DEFAULT_PROFILE => Some(&VIDU_Q2_R2V_PROFILE),
        _ => None,
    }
}

fn build_workflow(profile: &WorkflowProfile, request: &RenderRequest) -> Result<Value> {
    let mut workflow: Value = serde_json::from_str(profile.workflow_json)
        .map_err(|error| Error::string(&format!("invalid bundled ComfyUI workflow: {error}")))?;

    let prompt = request
        .director_prompt
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .or_else(|| {
            request
                .compiled_prompt
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
        });
    if let Some(prompt) = prompt {
        set_workflow_input(
            &mut workflow,
            profile.prompt_node,
            "prompt",
            Value::String(prompt.to_string()),
        )?;
    }

    if let Some(params) = request.render_params.as_object() {
        for (param, input) in [
            ("model", "model"),
            ("audio", "audio"),
            ("duration", "duration"),
            ("seed", "seed"),
            ("aspect_ratio", "aspect_ratio"),
            ("resolution", "resolution"),
            ("movement_amplitude", "movement_amplitude"),
        ] {
            if let Some(value) = params.get(param) {
                set_workflow_input(&mut workflow, profile.prompt_node, input, value.clone())?;
            }
        }
    }

    Ok(workflow)
}

fn set_workflow_input(workflow: &mut Value, node: &str, input: &str, value: Value) -> Result<()> {
    workflow
        .get_mut(node)
        .and_then(|node| node.get_mut("inputs"))
        .and_then(|inputs| inputs.get_mut(input))
        .map(|slot| *slot = value)
        .ok_or_else(|| {
            Error::string(&format!(
                "bundled ComfyUI workflow is missing node {node} input '{input}'"
            ))
        })
}

async fn upload_image(
    client: &reqwest::Client,
    connection: &Connection,
    filename: &str,
    content_type: &str,
    bytes: &[u8],
) -> Result<String> {
    let part = reqwest::multipart::Part::bytes(bytes.to_vec())
        .file_name(filename.to_string())
        .mime_str(content_type)
        .map_err(transport_error)?;
    let form = reqwest::multipart::Form::new()
        .text("type", "input")
        .text("overwrite", "true")
        .part("image", part);

    let response = client
        .post(api_url(&connection.endpoint, "/api/upload/image"))
        .header("X-API-Key", &connection.api_key)
        .multipart(form)
        .send()
        .await
        .map_err(transport_error)?;

    let status = response.status();
    let body = response_json(response).await?;
    if !status.is_success() {
        return Err(provider_error(status, &body));
    }
    let upload: UploadResponse = serde_json::from_value(body)
        .map_err(|error| Error::string(&format!("invalid ComfyUI upload response: {error}")))?;
    let name = match upload.subfolder.as_deref().map(str::trim) {
        Some(subfolder) if !subfolder.is_empty() => format!("{subfolder}/{}", upload.name),
        _ => upload.name,
    };
    Ok(name)
}

async fn download_output(
    client: &reqwest::Client,
    connection: &Connection,
    file: &OutputFileRef,
) -> Result<Bytes> {
    let response = client
        .get(api_url(&connection.endpoint, "/api/view"))
        .query(&[
            ("filename", file.filename.as_str()),
            ("subfolder", file.subfolder.as_str()),
            ("type", file.kind.as_str()),
        ])
        .header("X-API-Key", &connection.api_key)
        .send()
        .await
        .map_err(transport_error)?;

    let status = response.status();
    if !status.is_redirection() {
        let body = response_json(response).await?;
        return Err(provider_error(status, &body));
    }
    let location = response
        .headers()
        .get(LOCATION)
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| Error::string("ComfyUI Cloud output redirect had no location"))?;
    let signed_url = absolute_url(&connection.endpoint, location);

    // The signed storage URL carries its own authorization. Never send the API
    // key to the storage host.
    let response = reqwest::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .user_agent(concat!("skyfilm/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(transport_error)?
        .get(signed_url)
        .send()
        .await
        .map_err(transport_error)?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::string(&format!(
            "ComfyUI Cloud output download failed ({status})"
        )));
    }
    response.bytes().await.map_err(transport_error)
}

fn http_client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .redirect(Policy::none())
        .user_agent(concat!("skyfilm/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(transport_error)
}

async fn response_json(response: reqwest::Response) -> Result<Value> {
    response.json::<Value>().await.map_err(transport_error)
}

fn api_url(endpoint: &str, path: &str) -> String {
    format!(
        "{}/{}",
        endpoint.trim_end_matches('/'),
        path.trim_start_matches('/')
    )
}

fn absolute_url(endpoint: &str, location: &str) -> String {
    if location.starts_with("https://") || location.starts_with("http://") {
        location.to_string()
    } else {
        api_url(endpoint, location)
    }
}

fn progress_from_status(status: &str, error_message: Option<&str>) -> RenderProgress {
    match status {
        "success" | "completed" => RenderProgress::Succeeded,
        "error" | "failed" | "non_retryable_error" | "lost" | "cancelled" => {
            RenderProgress::Failed {
                message: error_message
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .unwrap_or(status)
                    .to_string(),
            }
        }
        "in_progress" | "executing" | "running" => RenderProgress::Running { progress: 50 },
        _ => RenderProgress::Queued,
    }
}

fn reject_node_errors(body: &Value) -> Result<()> {
    let Some(errors) = body.get("node_errors") else {
        return Ok(());
    };
    if errors.as_object().is_none_or(serde_json::Map::is_empty) {
        return Ok(());
    }
    Err(Error::string(&format!(
        "ComfyUI Cloud rejected the workflow: {}",
        truncated_json(errors)
    )))
}

fn output_files(outputs: &Value) -> Vec<OutputFileRef> {
    let mut files = Vec::new();
    let Some(nodes) = outputs.as_object() else {
        return files;
    };
    for node in nodes.values() {
        let Some(node) = node.as_object() else {
            continue;
        };
        for key in ["images", "video", "audio", "gifs"] {
            let Some(items) = node.get(key).and_then(Value::as_array) else {
                continue;
            };
            for item in items {
                let Some(filename) = item.get("filename").and_then(Value::as_str) else {
                    continue;
                };
                let subfolder = item
                    .get("subfolder")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let kind = item.get("type").and_then(Value::as_str).unwrap_or("output");
                files.push(OutputFileRef {
                    filename: filename.to_string(),
                    subfolder: subfolder.to_string(),
                    kind: kind.to_string(),
                });
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    files.retain(|file| {
        seen.insert((
            file.filename.clone(),
            file.subfolder.clone(),
            file.kind.clone(),
        ))
    });
    files
}

fn output_content_type(filename: &str, key: &str) -> String {
    let guessed = mime_guess::from_path(filename).first_raw();
    if let Some(mime) = guessed {
        if mime.starts_with("image/") || mime.starts_with("audio/") || mime.starts_with("video/") {
            return mime.to_string();
        }
    }
    match key {
        "video" => "video/mp4",
        "audio" => "audio/mpeg",
        _ => "image/png",
    }
    .to_string()
}

fn output_role(content_type: &str) -> &'static str {
    if content_type.starts_with("video/") {
        "primary_video"
    } else if content_type.starts_with("audio/") {
        "audio"
    } else {
        "preview_image"
    }
}

fn provider_error(status: StatusCode, body: &Value) -> Error {
    let message = match status.as_u16() {
        401 => "ComfyUI Cloud rejected the API key".to_string(),
        402 => "ComfyUI Cloud has insufficient credits".to_string(),
        403 => "ComfyUI Cloud forbade this request".to_string(),
        429 => "ComfyUI Cloud subscription is inactive or rate-limited".to_string(),
        _ if status.is_server_error() => format!("ComfyUI Cloud provider error ({status})"),
        _ => format!("ComfyUI Cloud request failed ({status})"),
    };
    if let Some(detail) = provider_message(body) {
        return Error::string(&format!("{message}: {detail}"));
    }
    if matches!(status.as_u16(), 401 | 402 | 403 | 429) {
        return Error::string(&message);
    }
    let detail = truncated_json(body);
    if detail.is_empty() || detail == "{}" {
        Error::string(&message)
    } else {
        Error::string(&format!("{message}: {detail}"))
    }
}

/// The provider's stable human-readable error message, when present.
///
/// Cloud errors use `{ "error": { "message": "...", "type": "..." } }`.
fn provider_message(body: &Value) -> Option<String> {
    body.get("error")
        .and_then(|error| error.get("message"))
        .and_then(Value::as_str)
        .or_else(|| body.get("message").and_then(Value::as_str))
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| truncate(value, 500))
}

fn truncated_json(value: &Value) -> String {
    let text = serde_json::to_string(value).unwrap_or_default();
    truncate(&text, 1000)
}

fn truncate(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }
    let mut truncated = value.chars().take(max_chars).collect::<String>();
    truncated.push_str("...");
    truncated
}

fn transport_error(error: reqwest::Error) -> Error {
    Error::Any(Box::new(error))
}

#[cfg(test)]
mod tests {
    use super::{
        default_prompt_for_profile, output_content_type, output_files, output_role,
        progress_from_status, provider_error, DEFAULT_PROFILE,
    };
    use crate::render::RenderProgress;
    use reqwest::StatusCode;
    use serde_json::json;

    #[test]
    fn sample_prompt_comes_from_the_bundled_workflow() {
        let prompt = default_prompt_for_profile(DEFAULT_PROFILE).expect("sample prompt");
        assert!(prompt.contains("red-haired woman"));
        assert!(default_prompt_for_profile("missing").is_none());
    }

    #[test]
    fn maps_cloud_statuses() {
        assert_eq!(
            progress_from_status("success", None),
            RenderProgress::Succeeded
        );
        assert_eq!(
            progress_from_status("completed", None),
            RenderProgress::Succeeded
        );
        assert_eq!(
            progress_from_status("in_progress", None),
            RenderProgress::Running { progress: 50 }
        );
        assert_eq!(
            progress_from_status("queued_waiting", None),
            RenderProgress::Queued
        );
        assert_eq!(
            progress_from_status("error", Some("boom")),
            RenderProgress::Failed {
                message: "boom".to_string()
            }
        );
    }

    #[test]
    fn extracts_and_deduplicates_output_files() {
        let outputs = json!({
            "37": {
                "images": [
                    { "filename": "result.mp4", "subfolder": "video", "type": "output" }
                ],
                "gifs": [
                    { "filename": "result.mp4", "subfolder": "video", "type": "output" }
                ]
            }
        });
        let files = output_files(&outputs);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].filename, "result.mp4");
        assert_eq!(files[0].kind, "output");
    }

    #[test]
    fn surfaces_provider_policy_errors() {
        let body = json!({
            "error": {
                "message": "API key authentication is not available for free tier accounts",
                "type": "FREE_TIER_NOT_ALLOWED"
            }
        });
        let message = provider_error(StatusCode::FORBIDDEN, &body).to_string();
        assert!(message.contains("free tier"));
    }

    #[test]
    fn infers_artifact_metadata_from_the_output_name() {
        assert_eq!(output_content_type("clip.mp4", "output"), "video/mp4");
        assert_eq!(output_role("video/mp4"), "primary_video");
        assert_eq!(output_content_type("voice.mp3", "audio"), "audio/mpeg");
        assert_eq!(output_role("audio/mpeg"), "audio");
        assert_eq!(output_content_type("frame.png", "images"), "image/png");
        assert_eq!(output_role("image/png"), "preview_image");
    }
}
