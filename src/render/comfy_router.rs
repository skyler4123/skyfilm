use std::time::Duration;

use async_trait::async_trait;
use base64::Engine as _;
use bytes::Bytes;
use chrono::Utc;
use loco_rs::app::AppContext;
use loco_rs::{Error, Result};
use reqwest::redirect::Policy;
use reqwest::StatusCode;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::models::integrations;

use super::adapter::{RenderAdapter, RenderArtifact, RenderHandle, RenderProgress, RenderRequest};
use super::sample;

/// The credit-backed Comfy Router model used for the sample bundle.
const MODEL: &str = "wan/wan2.7-r2v";
const DEFAULT_PROFILE: &str = "wan2_7_r2v";
/// Existing Vidu sample versions can be pointed at the router without losing
/// their stored prompt; both profiles use the same reference-to-video model.
const SUPPORTED_PROFILES: &[&str] = &[DEFAULT_PROFILE, "vidu_q2_r2v"];
const DEFAULT_ENDPOINT: &str = "https://api.comfy.org";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);
const DEFAULT_DURATION: u64 = 2;
const DEFAULT_RESOLUTION: &str = "720P";
const DEFAULT_RATIO: &str = "16:9";

/// Render through Comfy Router's pay-per-use model API.
///
/// Router draws from the workspace's prepaid credit balance and needs no Comfy
/// Cloud subscription. It uses the same `comfyui` integration API key as the
/// Cloud workflow adapter, but talks to `https://api.comfy.org`.
pub struct ComfyRouterAdapter;

#[async_trait]
impl RenderAdapter for ComfyRouterAdapter {
    fn key(&self) -> &'static str {
        "comfy_router"
    }

    async fn submit(&self, ctx: &AppContext, request: &RenderRequest) -> Result<RenderHandle> {
        let connection = resolve_connection(ctx, request).await?;
        resolve_profile(request)?;
        let client = http_client()?;
        let body = build_request_body(request)?;

        let response = client
            .post(api_url(
                &connection.endpoint,
                &format!("/v2/models/{MODEL}/requests"),
            ))
            .header("X-API-Key", &connection.api_key)
            .header("Content-Type", "application/json")
            .header("Idempotency-Key", Uuid::new_v4().to_string())
            .json(&body)
            .send()
            .await
            .map_err(transport_error)?;

        let status = response.status();
        let body = response_json(response).await?;
        if !status.is_success() {
            return Err(router_error(status, &body));
        }
        let request_id = body
            .get("request_id")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| Error::string("Comfy Router returned no request id"))?;

        tracing::info!(
            shot_version_id = request.shot_version_id,
            model = MODEL,
            request_id = request_id,
            "submitted Comfy Router render"
        );

        Ok(RenderHandle {
            external_job_id: request_id.to_string(),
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
                &format!(
                    "/v2/models/{MODEL}/requests/{}/status",
                    handle.external_job_id
                ),
            ))
            .header("X-API-Key", &connection.api_key)
            .send()
            .await
            .map_err(transport_error)?;

        let status = response.status();
        if status == StatusCode::NOT_FOUND {
            return Ok(RenderProgress::Queued);
        }
        let body = response_json(response).await?;
        if !status.is_success() {
            return Err(router_error(status, &body));
        }

        let state = body
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("IN_QUEUE");
        let error_type = body.get("error_type").and_then(Value::as_str);
        Ok(progress_from_status(state, error_type))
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
                &format!("/v2/models/{MODEL}/requests/{}", handle.external_job_id),
            ))
            .header("X-API-Key", &connection.api_key)
            .send()
            .await
            .map_err(transport_error)?;

        let status = response.status();
        let body = response_json(response).await?;
        if !status.is_success() {
            return Err(router_error(status, &body));
        }
        if let Some(error_type) = body.get("error_type").and_then(Value::as_str) {
            return Err(Error::string(&format!(
                "Comfy Router job failed: {error_type}"
            )));
        }

        let output = body.get("output").unwrap_or(&Value::Null);
        if let Some(message) = output.get("message").and_then(Value::as_str) {
            let code = output
                .get("code")
                .and_then(Value::as_str)
                .unwrap_or("error");
            return Err(Error::string(&format!(
                "Comfy Router job failed ({code}): {message}"
            )));
        }
        let Some(video_url) = output.get("video_url").and_then(Value::as_str) else {
            return Ok(Vec::new());
        };

        let bytes = download_video(video_url).await?;
        Ok(vec![RenderArtifact {
            original_name: format!(
                "{}-v{}-wan2.7-r2v.mp4",
                safe_name(&request.shot_code),
                request.version_number
            ),
            content_type: "video/mp4".to_string(),
            bytes,
            output_role: "primary_video".to_string(),
            has_audio: false,
        }])
    }
}

/// The profile used when a version does not name one.
#[must_use]
pub fn default_profile_key() -> &'static str {
    DEFAULT_PROFILE
}

/// Built-in Comfy Router profile keys.
#[must_use]
pub fn supported_profiles() -> &'static [&'static str] {
    SUPPORTED_PROFILES
}

/// The reference-to-video prompt used by new versions.
#[must_use]
pub fn default_prompt_for_profile(profile_key: &str) -> Option<String> {
    if !SUPPORTED_PROFILES.contains(&profile_key) {
        return None;
    }
    sample::router_prompt()
}

struct Connection {
    endpoint: String,
    api_key: String,
}

async fn resolve_connection(ctx: &AppContext, request: &RenderRequest) -> Result<Connection> {
    let organization_id = request.organization_id.ok_or_else(|| {
        Error::string("Comfy Router render requires the project to belong to an organization")
    })?;
    let integration = integrations::Entity::find()
        .filter(integrations::Column::OrganizationId.eq(organization_id))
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
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_ENDPOINT.to_string());

    Ok(Connection {
        endpoint: endpoint.trim_end_matches('/').to_string(),
        api_key,
    })
}

fn resolve_profile(request: &RenderRequest) -> Result<&'static str> {
    let key = request
        .workflow_profile_key
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(DEFAULT_PROFILE);
    SUPPORTED_PROFILES
        .iter()
        .copied()
        .find(|profile| *profile == key)
        .ok_or_else(|| {
            let supported = SUPPORTED_PROFILES.join(", ");
            Error::string(&format!(
                "unknown Comfy Router profile '{key}'; supported profiles: {supported}"
            ))
        })
}

fn build_request_body(request: &RenderRequest) -> Result<Value> {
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
        })
        .map(str::to_string)
        .or_else(sample::router_prompt)
        .ok_or_else(|| Error::string("the sample workflow has no prompt"))?;
    let prompt = prompt
        .replace("@a(", "the woman from reference image 1 (")
        .replace("@b(", "the robot from reference image 2 (");

    let encoded_images = sample::REFERENCE_IMAGES
        .iter()
        .map(|image| {
            let encoded = base64::engine::general_purpose::STANDARD.encode(image.bytes);
            json!({
                "type": "reference_image",
                "url": format!("data:{};base64,{encoded}", image.content_type),
            })
        })
        .collect::<Vec<_>>();

    let params = request.render_params.as_object();
    let duration = params
        .and_then(|values| values.get("duration"))
        .and_then(Value::as_u64)
        .unwrap_or(DEFAULT_DURATION)
        .clamp(2, 10);
    let resolution = params
        .and_then(|values| values.get("resolution"))
        .and_then(Value::as_str)
        .map(str::to_uppercase)
        .filter(|value| value == "720P" || value == "1080P")
        .unwrap_or_else(|| DEFAULT_RESOLUTION.to_string());
    let ratio = params
        .and_then(|values| values.get("ratio"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| DEFAULT_RATIO.to_string());
    let prompt_extend = params
        .and_then(|values| values.get("prompt_extend"))
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let mut parameters = json!({
        "resolution": resolution,
        "duration": duration,
        "ratio": ratio,
        "prompt_extend": prompt_extend,
    });
    if let Some(seed) = params
        .and_then(|values| values.get("seed"))
        .and_then(Value::as_u64)
    {
        if let Some(parameters) = parameters.as_object_mut() {
            parameters.insert("seed".to_string(), json!(seed));
        }
    }

    Ok(json!({
        "input": {
            "prompt": prompt,
            "media": encoded_images,
        },
        "parameters": parameters,
    }))
}

async fn download_video(url: &str) -> Result<Bytes> {
    let response = reqwest::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .user_agent(concat!("skyfilm/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(transport_error)?
        .get(url)
        .send()
        .await
        .map_err(transport_error)?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::string(&format!(
            "Comfy Router output download failed ({status})"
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

fn progress_from_status(status: &str, error_type: Option<&str>) -> RenderProgress {
    match status {
        "COMPLETED" if error_type.is_none() => RenderProgress::Succeeded,
        "COMPLETED" => RenderProgress::Failed {
            message: error_type.unwrap_or("router job failed").to_string(),
        },
        "IN_PROGRESS" => RenderProgress::Running { progress: 50 },
        _ => RenderProgress::Queued,
    }
}

fn router_error(status: StatusCode, body: &Value) -> Error {
    let message = match status.as_u16() {
        401 => "Comfy Router rejected the API key".to_string(),
        402 => "Comfy Router has insufficient credits".to_string(),
        403 => "Comfy Router forbade this request".to_string(),
        429 => "Comfy Router is rate-limited or the queue is full".to_string(),
        _ if status.is_server_error() => format!("Comfy Router provider error ({status})"),
        _ => format!("Comfy Router request failed ({status})"),
    };
    let error_type = body.get("error_type").and_then(Value::as_str);
    let detail = body
        .get("detail")
        .filter(|value| !value.is_null())
        .map(truncated_json)
        .or_else(|| {
            body.get("message")
                .and_then(Value::as_str)
                .map(str::to_string)
        });
    match (detail, error_type) {
        (Some(detail), Some(error_type)) => {
            Error::string(&format!("{message}: {detail} ({error_type})"))
        }
        (Some(detail), None) => Error::string(&format!("{message}: {detail}")),
        (None, Some(error_type)) => Error::string(&format!("{message} ({error_type})")),
        (None, None) => Error::string(&message),
    }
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

fn safe_name(raw: &str) -> String {
    let name: String = raw
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '-'
            }
        })
        .collect();
    let name = name.trim_matches('-').to_string();
    if name.is_empty() {
        "shot".to_string()
    } else {
        name
    }
}

fn transport_error(error: reqwest::Error) -> Error {
    Error::Any(Box::new(error))
}

#[cfg(test)]
mod tests {
    use super::{default_prompt_for_profile, progress_from_status, router_error, DEFAULT_PROFILE};
    use crate::render::RenderProgress;
    use reqwest::StatusCode;
    use serde_json::json;

    #[test]
    fn sample_prompt_uses_wan_character_syntax() {
        let prompt = default_prompt_for_profile(DEFAULT_PROFILE).expect("sample prompt");
        assert!(prompt.contains("reference image 1"));
        assert!(prompt.contains("reference image 2"));
        assert!(!prompt.contains("@a("));
        assert!(default_prompt_for_profile("missing").is_none());
    }

    #[test]
    fn maps_router_statuses() {
        assert_eq!(
            progress_from_status("IN_QUEUE", None),
            RenderProgress::Queued
        );
        assert_eq!(
            progress_from_status("IN_PROGRESS", None),
            RenderProgress::Running { progress: 50 }
        );
        assert_eq!(
            progress_from_status("COMPLETED", None),
            RenderProgress::Succeeded
        );
        assert_eq!(
            progress_from_status("COMPLETED", Some("content_policy_violation")),
            RenderProgress::Failed {
                message: "content_policy_violation".to_string()
            }
        );
    }

    #[test]
    fn surfaces_insufficient_credits() {
        let body = json!({
            "detail": "Add credits to your workspace",
            "error_type": "insufficient_credits"
        });
        let message = router_error(StatusCode::PAYMENT_REQUIRED, &body).to_string();
        assert!(message.contains("insufficient credits"));
        assert!(message.contains("Add credits"));
    }
}
