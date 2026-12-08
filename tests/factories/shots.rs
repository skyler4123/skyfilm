use loco_rs::prelude::*;
use skyfilm::models::{shot_version_outputs, shot_versions, shots};

use super::{fake_json, fake_paragraph, fake_sentence, unique_suffix, Factory};

/// Build a persisted shot.
#[derive(Clone, Default)]
pub struct ShotFactory {
    project_id: Option<i64>,
    scene_id: Option<i64>,
    code: Option<String>,
    title: Option<String>,
    call_order: Option<i64>,
    status: Option<String>,
    notes: Option<String>,
    with_active_version: bool,
}

impl ShotFactory {
    #[must_use]
    pub fn for_project(mut self, project: &skyfilm::models::projects::Model) -> Self {
        self.project_id = Some(project.id);
        self
    }

    #[must_use]
    pub fn for_scene(mut self, scene: &skyfilm::models::scenes::Model) -> Self {
        self.project_id = Some(scene.project_id);
        self.scene_id = Some(scene.id);
        self
    }

    #[must_use]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    #[must_use]
    pub fn call_order(mut self, call_order: i64) -> Self {
        self.call_order = Some(call_order);
        self
    }

    #[must_use]
    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    #[must_use]
    pub fn with_active_version(mut self) -> Self {
        self.with_active_version = true;
        self
    }
}

#[async_trait::async_trait]
impl Factory for ShotFactory {
    type Model = shots::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let project_id = match self.project_id {
            Some(id) => id,
            None => super::projects::project().create(db).await?.id,
        };

        let shot = shots::ActiveModel {
            project_id: ActiveValue::Set(project_id),
            scene_id: ActiveValue::Set(self.scene_id),
            code: ActiveValue::Set(
                self.code
                    .unwrap_or_else(|| format!("SH-{}", unique_suffix().to_uppercase())),
            ),
            title: ActiveValue::Set(self.title.unwrap_or_else(fake_sentence)),
            call_order: ActiveValue::Set(self.call_order.unwrap_or(0)),
            status: ActiveValue::Set(self.status.unwrap_or_else(|| "draft".to_string())),
            notes: ActiveValue::Set(self.notes),
            ..Default::default()
        }
        .insert(db)
        .await?;

        if self.with_active_version {
            let version = shot_version().for_shot(&shot).create(db).await?;
            return shot
                .into_active_model()
                .activate_version(db, &version)
                .await;
        }

        Ok(shot)
    }
}

/// Build a persisted shot version.
#[derive(Clone, Default)]
pub struct ShotVersionFactory {
    shot_id: Option<i64>,
    scene_version_id: Option<i64>,
    camera_preset_version_id: Option<i64>,
    prompt_preset_version_id: Option<i64>,
    version_number: Option<i64>,
    adapter_key: Option<String>,
    workflow_profile_key: Option<String>,
    external_job_id: Option<String>,
    status: Option<String>,
    progress: Option<i64>,
    script_snapshot: Option<String>,
    director_prompt: Option<String>,
    compiled_prompt: Option<String>,
    negative_prompt: Option<String>,
    render_params_json: Option<serde_json::Value>,
    error_message: Option<String>,
    started_at: Option<DateTimeWithTimeZone>,
    completed_at: Option<DateTimeWithTimeZone>,
}

impl ShotVersionFactory {
    #[must_use]
    pub fn for_shot(mut self, shot: &shots::Model) -> Self {
        self.shot_id = Some(shot.id);
        self
    }

    #[must_use]
    pub fn with_camera_preset_version(
        mut self,
        version: &skyfilm::models::camera_preset_versions::Model,
    ) -> Self {
        self.camera_preset_version_id = Some(version.id);
        self
    }

    #[must_use]
    pub fn with_scene_version(mut self, version: &skyfilm::models::scene_versions::Model) -> Self {
        self.scene_version_id = Some(version.id);
        self
    }

    #[must_use]
    pub fn with_prompt_preset_version(
        mut self,
        version: &skyfilm::models::prompt_preset_versions::Model,
    ) -> Self {
        self.prompt_preset_version_id = Some(version.id);
        self
    }

    #[must_use]
    pub fn version_number(mut self, version_number: i64) -> Self {
        self.version_number = Some(version_number);
        self
    }

    #[must_use]
    pub fn adapter_key(mut self, adapter_key: impl Into<String>) -> Self {
        self.adapter_key = Some(adapter_key.into());
        self
    }

    #[must_use]
    pub fn workflow_profile_key(mut self, workflow_profile_key: impl Into<String>) -> Self {
        self.workflow_profile_key = Some(workflow_profile_key.into());
        self
    }

    #[must_use]
    pub fn render_params_json(mut self, render_params_json: serde_json::Value) -> Self {
        self.render_params_json = Some(render_params_json);
        self
    }

    #[must_use]
    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    #[must_use]
    pub fn progress(mut self, progress: i64) -> Self {
        self.progress = Some(progress);
        self
    }

    #[must_use]
    pub fn director_prompt(mut self, prompt: impl Into<String>) -> Self {
        self.director_prompt = Some(prompt.into());
        self
    }

    #[must_use]
    pub fn error_message(mut self, message: impl Into<String>) -> Self {
        self.error_message = Some(message.into());
        self
    }

    #[must_use]
    pub fn started_at(mut self, started_at: DateTimeWithTimeZone) -> Self {
        self.started_at = Some(started_at);
        self
    }

    #[must_use]
    pub fn completed_at(mut self, completed_at: DateTimeWithTimeZone) -> Self {
        self.completed_at = Some(completed_at);
        self
    }
}

#[async_trait::async_trait]
impl Factory for ShotVersionFactory {
    type Model = shot_versions::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let shot_id = match self.shot_id {
            Some(id) => id,
            None => shot().create(db).await?.id,
        };

        shot_versions::ActiveModel {
            shot_id: ActiveValue::Set(shot_id),
            scene_version_id: ActiveValue::Set(self.scene_version_id),
            camera_preset_version_id: ActiveValue::Set(self.camera_preset_version_id),
            prompt_preset_version_id: ActiveValue::Set(self.prompt_preset_version_id),
            version_number: ActiveValue::Set(self.version_number.unwrap_or(1)),
            adapter_key: ActiveValue::Set(self.adapter_key.or_else(|| Some("mock".to_string()))),
            workflow_profile_key: ActiveValue::Set(
                self.workflow_profile_key
                    .or_else(|| Some("default".to_string())),
            ),
            external_job_id: ActiveValue::Set(self.external_job_id),
            status: ActiveValue::Set(self.status.unwrap_or_else(|| "pending".to_string())),
            progress: ActiveValue::Set(self.progress.unwrap_or(0)),
            script_snapshot: ActiveValue::Set(
                self.script_snapshot.or_else(|| Some(fake_paragraph())),
            ),
            director_prompt: ActiveValue::Set(
                self.director_prompt.or_else(|| Some(fake_sentence())),
            ),
            compiled_prompt: ActiveValue::Set(
                self.compiled_prompt.or_else(|| Some(fake_paragraph())),
            ),
            negative_prompt: ActiveValue::Set(
                self.negative_prompt
                    .or_else(|| Some("blurry, low quality".to_string())),
            ),
            render_params_json: ActiveValue::Set(
                self.render_params_json.or_else(|| Some(fake_json())),
            ),
            error_message: ActiveValue::Set(self.error_message),
            started_at: ActiveValue::Set(self.started_at),
            completed_at: ActiveValue::Set(self.completed_at),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

/// Build a persisted shot version output.
#[derive(Clone, Default)]
pub struct ShotVersionOutputFactory {
    shot_version_id: Option<i64>,
    media_type: Option<String>,
    output_role: Option<String>,
    has_audio: Option<bool>,
    duration_ms: Option<i64>,
    fps: Option<f64>,
    width: Option<i64>,
    height: Option<i64>,
    frame_count: Option<i64>,
    byte_size: Option<i64>,
    mime_type: Option<String>,
    metadata_json: Option<serde_json::Value>,
}

impl ShotVersionOutputFactory {
    #[must_use]
    pub fn for_shot_version(mut self, version: &shot_versions::Model) -> Self {
        self.shot_version_id = Some(version.id);
        self
    }

    #[must_use]
    pub fn media_type(mut self, media_type: impl Into<String>) -> Self {
        self.media_type = Some(media_type.into());
        self
    }

    #[must_use]
    pub fn output_role(mut self, output_role: impl Into<String>) -> Self {
        self.output_role = Some(output_role.into());
        self
    }

    #[must_use]
    pub fn has_audio(mut self, has_audio: bool) -> Self {
        self.has_audio = Some(has_audio);
        self
    }

    #[must_use]
    pub fn mime_type(mut self, mime_type: impl Into<String>) -> Self {
        self.mime_type = Some(mime_type.into());
        self
    }
}

#[async_trait::async_trait]
impl Factory for ShotVersionOutputFactory {
    type Model = shot_version_outputs::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let shot_version_id = match self.shot_version_id {
            Some(id) => id,
            None => shot_version().create(db).await?.id,
        };

        shot_version_outputs::ActiveModel {
            shot_version_id: ActiveValue::Set(shot_version_id),
            media_type: ActiveValue::Set(self.media_type.unwrap_or_else(|| "video".to_string())),
            output_role: ActiveValue::Set(
                self.output_role
                    .unwrap_or_else(|| "primary_video".to_string()),
            ),
            has_audio: ActiveValue::Set(self.has_audio.unwrap_or(false)),
            duration_ms: ActiveValue::Set(Some(self.duration_ms.unwrap_or(5000))),
            fps: ActiveValue::Set(Some(self.fps.unwrap_or(24.0))),
            width: ActiveValue::Set(Some(self.width.unwrap_or(1920))),
            height: ActiveValue::Set(Some(self.height.unwrap_or(1080))),
            frame_count: ActiveValue::Set(Some(self.frame_count.unwrap_or(120))),
            byte_size: ActiveValue::Set(Some(self.byte_size.unwrap_or(1_048_576))),
            storage_key: ActiveValue::Set(Some(format!(
                "shots/{shot_version_id}/{}.mp4",
                unique_suffix()
            ))),
            mime_type: ActiveValue::Set(Some(
                self.mime_type.unwrap_or_else(|| "video/mp4".to_string()),
            )),
            sequence_manifest_json: ActiveValue::Set(None),
            metadata_json: ActiveValue::Set(self.metadata_json.or_else(|| Some(fake_json()))),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

#[must_use]
pub fn shot() -> ShotFactory {
    ShotFactory::default()
}

#[must_use]
pub fn shot_version() -> ShotVersionFactory {
    ShotVersionFactory::default()
}

#[must_use]
pub fn shot_version_output() -> ShotVersionOutputFactory {
    ShotVersionOutputFactory::default()
}
