use async_trait::async_trait;
use bytes::Bytes;
use chrono::Utc;
use loco_rs::app::AppContext;
use loco_rs::Result;
use serde::Deserialize;
use uuid::Uuid;

use super::adapter::{RenderAdapter, RenderArtifact, RenderHandle, RenderProgress, RenderRequest};
use super::settings::RenderSettings;

const SAMPLE_VIDEO: &[u8] = include_bytes!("../../sample/video/sample.mp4");
const SAMPLE_IMAGE: &[u8] = include_bytes!("../../sample/image/sample.png");
const SAMPLE_AUDIO: &[u8] = include_bytes!("../../sample/audio/sample.mp3");

/// A development renderer that behaves like a remote service.
///
/// `submit` returns an external job id, `poll` reports progress from elapsed
/// time, and `fetch` returns committed sample media. The worker cannot tell
/// this apart from a cloud adapter that makes HTTP calls.
pub struct MockAdapter;

/// Per-config tuning stored in `render_adapter_configs.config_json`.
#[derive(Debug, Default, Deserialize)]
struct MockConfig {
    delay_ms: Option<u64>,
    fail: Option<bool>,
}

#[async_trait]
impl RenderAdapter for MockAdapter {
    fn key(&self) -> &'static str {
        "mock"
    }

    async fn submit(&self, _ctx: &AppContext, _request: &RenderRequest) -> Result<RenderHandle> {
        Ok(RenderHandle {
            external_job_id: format!("mock-{}", Uuid::new_v4()),
            submitted_at: Utc::now(),
        })
    }

    async fn poll(
        &self,
        ctx: &AppContext,
        request: &RenderRequest,
        handle: &RenderHandle,
    ) -> Result<RenderProgress> {
        let config = MockConfig::from_request(request);
        let delay_ms = match config.delay_ms {
            Some(delay_ms) => delay_ms,
            None => RenderSettings::from_context(ctx)?.mock.delay_ms,
        };
        let fail = match config.fail {
            Some(fail) => fail,
            None => RenderSettings::from_context(ctx)?.mock.fail,
        };

        let elapsed_ms = Utc::now()
            .signed_duration_since(handle.submitted_at)
            .num_milliseconds()
            .max(0) as u64;

        if elapsed_ms >= delay_ms {
            return Ok(if fail {
                RenderProgress::Failed {
                    message: "mock render failed".to_string(),
                }
            } else {
                RenderProgress::Succeeded
            });
        }

        Ok(RenderProgress::Running {
            progress: progress_percent(elapsed_ms, delay_ms),
        })
    }

    async fn fetch(
        &self,
        _ctx: &AppContext,
        request: &RenderRequest,
        _handle: &RenderHandle,
    ) -> Result<Vec<RenderArtifact>> {
        let base = format!(
            "{}-v{}",
            safe_name(&request.shot_code),
            request.version_number
        );

        Ok(vec![
            RenderArtifact {
                original_name: format!("{base}-primary.mp4"),
                content_type: "video/mp4".to_string(),
                bytes: Bytes::from_static(SAMPLE_VIDEO),
                output_role: "primary_video".to_string(),
                has_audio: false,
            },
            RenderArtifact {
                original_name: format!("{base}-preview.png"),
                content_type: "image/png".to_string(),
                bytes: Bytes::from_static(SAMPLE_IMAGE),
                output_role: "preview_image".to_string(),
                has_audio: false,
            },
            RenderArtifact {
                original_name: format!("{base}-audio.mp3"),
                content_type: "audio/mpeg".to_string(),
                bytes: Bytes::from_static(SAMPLE_AUDIO),
                output_role: "audio".to_string(),
                has_audio: false,
            },
        ])
    }
}

impl MockConfig {
    fn from_request(request: &RenderRequest) -> Self {
        request
            .config
            .config_json
            .as_ref()
            .and_then(|value| serde_json::from_value(value.clone()).ok())
            .unwrap_or_default()
    }
}

fn progress_percent(elapsed_ms: u64, delay_ms: u64) -> i64 {
    if delay_ms == 0 {
        return 100;
    }
    let percent = elapsed_ms.saturating_mul(100) / delay_ms;
    i64::try_from(percent.min(99)).unwrap_or(99)
}

/// Keep the sample filename safe even if a shot code contains separators.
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

#[cfg(test)]
mod tests {
    use super::progress_percent;

    #[test]
    fn progress_reaches_99_until_the_delay_elapses() {
        assert_eq!(progress_percent(0, 1_000), 0);
        assert_eq!(progress_percent(250, 1_000), 25);
        assert_eq!(progress_percent(999, 1_000), 99);
        assert_eq!(progress_percent(1_000, 1_000), 99);
        assert_eq!(progress_percent(0, 0), 100);
    }
}
