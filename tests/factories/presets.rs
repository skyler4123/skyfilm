use loco_rs::prelude::*;
use skyfilm::models::{
    camera_preset_versions, camera_presets, prompt_preset_versions, prompt_presets,
};

use super::{fake_name, fake_sentence, Factory};

/// Build a persisted camera preset.
#[derive(Clone, Default)]
pub struct CameraPresetFactory {
    project_id: Option<i64>,
    name: Option<String>,
    with_active_version: bool,
}

impl CameraPresetFactory {
    #[must_use]
    pub fn for_project(mut self, project: &skyfilm::models::projects::Model) -> Self {
        self.project_id = Some(project.id);
        self
    }

    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    #[must_use]
    pub fn with_active_version(mut self) -> Self {
        self.with_active_version = true;
        self
    }
}

#[async_trait::async_trait]
impl Factory for CameraPresetFactory {
    type Model = camera_presets::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let preset = camera_presets::ActiveModel {
            project_id: ActiveValue::Set(self.project_id),
            name: ActiveValue::Set(self.name.unwrap_or_else(|| format!("{} lens", fake_name()))),
            ..Default::default()
        }
        .insert(db)
        .await?;

        if self.with_active_version {
            let version = camera_preset_version()
                .for_camera_preset(&preset)
                .create(db)
                .await?;
            return preset
                .into_active_model()
                .activate_version(db, &version)
                .await;
        }

        Ok(preset)
    }
}

/// Build a persisted camera preset version.
#[derive(Clone, Default)]
pub struct CameraPresetVersionFactory {
    camera_preset_id: Option<i64>,
    version_number: Option<i64>,
    framing: Option<String>,
    camera_movement: Option<String>,
    lens_spec: Option<String>,
    lighting_spec: Option<String>,
    prompt_fragment: Option<String>,
    params_json: Option<serde_json::Value>,
}

impl CameraPresetVersionFactory {
    #[must_use]
    pub fn for_camera_preset(mut self, preset: &camera_presets::Model) -> Self {
        self.camera_preset_id = Some(preset.id);
        self
    }

    #[must_use]
    pub fn version_number(mut self, version_number: i64) -> Self {
        self.version_number = Some(version_number);
        self
    }

    #[must_use]
    pub fn framing(mut self, framing: impl Into<String>) -> Self {
        self.framing = Some(framing.into());
        self
    }

    #[must_use]
    pub fn camera_movement(mut self, movement: impl Into<String>) -> Self {
        self.camera_movement = Some(movement.into());
        self
    }

    #[must_use]
    pub fn lens_spec(mut self, lens_spec: impl Into<String>) -> Self {
        self.lens_spec = Some(lens_spec.into());
        self
    }

    #[must_use]
    pub fn lighting_spec(mut self, lighting_spec: impl Into<String>) -> Self {
        self.lighting_spec = Some(lighting_spec.into());
        self
    }

    #[must_use]
    pub fn prompt_fragment(mut self, prompt: impl Into<String>) -> Self {
        self.prompt_fragment = Some(prompt.into());
        self
    }
}

#[async_trait::async_trait]
impl Factory for CameraPresetVersionFactory {
    type Model = camera_preset_versions::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let camera_preset_id = match self.camera_preset_id {
            Some(id) => id,
            None => camera_preset().create(db).await?.id,
        };

        camera_preset_versions::ActiveModel {
            camera_preset_id: ActiveValue::Set(camera_preset_id),
            version_number: ActiveValue::Set(self.version_number.unwrap_or(1)),
            framing: ActiveValue::Set(Some(
                self.framing
                    .unwrap_or_else(|| "medium close-up".to_string()),
            )),
            camera_movement: ActiveValue::Set(Some(
                self.camera_movement
                    .unwrap_or_else(|| "slow push-in".to_string()),
            )),
            lens_spec: ActiveValue::Set(Some(self.lens_spec.unwrap_or_else(|| "50mm".to_string()))),
            lighting_spec: ActiveValue::Set(Some(
                self.lighting_spec
                    .unwrap_or_else(|| "golden hour".to_string()),
            )),
            prompt_fragment: ActiveValue::Set(
                self.prompt_fragment.or_else(|| Some(fake_sentence())),
            ),
            params_json: ActiveValue::Set(self.params_json),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

/// Build a persisted prompt preset.
#[derive(Clone, Default)]
pub struct PromptPresetFactory {
    project_id: Option<i64>,
    name: Option<String>,
    category: Option<String>,
    with_active_version: bool,
}

impl PromptPresetFactory {
    #[must_use]
    pub fn for_project(mut self, project: &skyfilm::models::projects::Model) -> Self {
        self.project_id = Some(project.id);
        self
    }

    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    #[must_use]
    pub fn category(mut self, category: impl Into<String>) -> Self {
        self.category = Some(category.into());
        self
    }

    #[must_use]
    pub fn with_active_version(mut self) -> Self {
        self.with_active_version = true;
        self
    }
}

#[async_trait::async_trait]
impl Factory for PromptPresetFactory {
    type Model = prompt_presets::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let preset = prompt_presets::ActiveModel {
            project_id: ActiveValue::Set(self.project_id),
            name: ActiveValue::Set(
                self.name
                    .unwrap_or_else(|| format!("{} prompt", fake_name())),
            ),
            category: ActiveValue::Set(self.category.or_else(|| Some("style".to_string()))),
            ..Default::default()
        }
        .insert(db)
        .await?;

        if self.with_active_version {
            let version = prompt_preset_version()
                .for_prompt_preset(&preset)
                .create(db)
                .await?;
            return preset
                .into_active_model()
                .activate_version(db, &version)
                .await;
        }

        Ok(preset)
    }
}

/// Build a persisted prompt preset version.
#[derive(Clone, Default)]
pub struct PromptPresetVersionFactory {
    prompt_preset_id: Option<i64>,
    version_number: Option<i64>,
    positive_fragment: Option<String>,
    negative_fragment: Option<String>,
    params_json: Option<serde_json::Value>,
}

impl PromptPresetVersionFactory {
    #[must_use]
    pub fn for_prompt_preset(mut self, preset: &prompt_presets::Model) -> Self {
        self.prompt_preset_id = Some(preset.id);
        self
    }

    #[must_use]
    pub fn version_number(mut self, version_number: i64) -> Self {
        self.version_number = Some(version_number);
        self
    }

    #[must_use]
    pub fn positive_fragment(mut self, positive: impl Into<String>) -> Self {
        self.positive_fragment = Some(positive.into());
        self
    }

    #[must_use]
    pub fn negative_fragment(mut self, negative: impl Into<String>) -> Self {
        self.negative_fragment = Some(negative.into());
        self
    }
}

#[async_trait::async_trait]
impl Factory for PromptPresetVersionFactory {
    type Model = prompt_preset_versions::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let prompt_preset_id = match self.prompt_preset_id {
            Some(id) => id,
            None => prompt_preset().create(db).await?.id,
        };

        prompt_preset_versions::ActiveModel {
            prompt_preset_id: ActiveValue::Set(prompt_preset_id),
            version_number: ActiveValue::Set(self.version_number.unwrap_or(1)),
            positive_fragment: ActiveValue::Set(
                self.positive_fragment.or_else(|| Some(fake_sentence())),
            ),
            negative_fragment: ActiveValue::Set(
                self.negative_fragment
                    .or_else(|| Some("blurry, low quality".to_string())),
            ),
            params_json: ActiveValue::Set(self.params_json),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

#[must_use]
pub fn camera_preset() -> CameraPresetFactory {
    CameraPresetFactory::default()
}

#[must_use]
pub fn camera_preset_version() -> CameraPresetVersionFactory {
    CameraPresetVersionFactory::default()
}

#[must_use]
pub fn prompt_preset() -> PromptPresetFactory {
    PromptPresetFactory::default()
}

#[must_use]
pub fn prompt_preset_version() -> PromptPresetVersionFactory {
    PromptPresetVersionFactory::default()
}
