use loco_rs::prelude::*;
use skyfilm::models::{
    audio_tracks, characters, images, locations, scene_versions, script_elements,
    shot_version_workflows,
};

use super::{fake_json, fake_name, fake_paragraph, fake_sentence, unique_suffix, Factory};

/// Build a persisted character.
#[derive(Clone, Default)]
pub struct CharacterFactory {
    project_id: Option<i64>,
    name: Option<String>,
    slug: Option<String>,
    prompt: Option<String>,
    voice_notes: Option<String>,
    ref_file_id: Option<i64>,
}

impl CharacterFactory {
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
    pub fn slug(mut self, slug: impl Into<String>) -> Self {
        self.slug = Some(slug.into());
        self
    }

    #[must_use]
    pub fn prompt(mut self, prompt: impl Into<String>) -> Self {
        self.prompt = Some(prompt.into());
        self
    }

    #[must_use]
    pub fn voice_notes(mut self, voice_notes: impl Into<String>) -> Self {
        self.voice_notes = Some(voice_notes.into());
        self
    }

    #[must_use]
    pub fn ref_file_id(mut self, ref_file_id: i64) -> Self {
        self.ref_file_id = Some(ref_file_id);
        self
    }
}

#[async_trait::async_trait]
impl Factory for CharacterFactory {
    type Model = characters::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let project_id = match self.project_id {
            Some(id) => id,
            None => super::projects::project().create(db).await?.id,
        };
        let name = self.name.unwrap_or_else(fake_name);
        let slug = self
            .slug
            .unwrap_or_else(|| format!("character_{}", unique_suffix()));

        characters::ActiveModel {
            project_id: ActiveValue::Set(project_id),
            name: ActiveValue::Set(name),
            slug: ActiveValue::Set(slug),
            prompt: ActiveValue::Set(self.prompt.unwrap_or_else(fake_sentence)),
            voice_notes: ActiveValue::Set(self.voice_notes.unwrap_or_default()),
            ref_file_id: ActiveValue::Set(self.ref_file_id),
            metadata_json: ActiveValue::Set(Some(fake_json())),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

/// Build a persisted location.
#[derive(Clone, Default)]
pub struct LocationFactory {
    project_id: Option<i64>,
    name: Option<String>,
    slug: Option<String>,
    prompt: Option<String>,
    lighting_notes: Option<String>,
    ref_file_id: Option<i64>,
    ambience_file_id: Option<i64>,
}

impl LocationFactory {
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
    pub fn slug(mut self, slug: impl Into<String>) -> Self {
        self.slug = Some(slug.into());
        self
    }

    #[must_use]
    pub fn prompt(mut self, prompt: impl Into<String>) -> Self {
        self.prompt = Some(prompt.into());
        self
    }

    #[must_use]
    pub fn lighting_notes(mut self, lighting_notes: impl Into<String>) -> Self {
        self.lighting_notes = Some(lighting_notes.into());
        self
    }

    #[must_use]
    pub fn ref_file_id(mut self, ref_file_id: i64) -> Self {
        self.ref_file_id = Some(ref_file_id);
        self
    }

    #[must_use]
    pub fn ambience_file_id(mut self, ambience_file_id: i64) -> Self {
        self.ambience_file_id = Some(ambience_file_id);
        self
    }
}

#[async_trait::async_trait]
impl Factory for LocationFactory {
    type Model = locations::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let project_id = match self.project_id {
            Some(id) => id,
            None => super::projects::project().create(db).await?.id,
        };
        let name = self.name.unwrap_or_else(fake_name);
        let slug = self
            .slug
            .unwrap_or_else(|| format!("location_{}", unique_suffix()));

        locations::ActiveModel {
            project_id: ActiveValue::Set(project_id),
            name: ActiveValue::Set(name),
            slug: ActiveValue::Set(slug),
            prompt: ActiveValue::Set(self.prompt.unwrap_or_else(fake_sentence)),
            lighting_notes: ActiveValue::Set(self.lighting_notes.unwrap_or_default()),
            ref_file_id: ActiveValue::Set(self.ref_file_id),
            ambience_file_id: ActiveValue::Set(self.ambience_file_id),
            metadata_json: ActiveValue::Set(Some(fake_json())),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

/// Build a persisted reference image.
#[derive(Clone, Default)]
pub struct ImageFactory {
    project_id: Option<i64>,
    name: Option<String>,
    file_id: Option<i64>,
    prompt_hint: Option<String>,
}

impl ImageFactory {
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
    pub fn file_id(mut self, file_id: i64) -> Self {
        self.file_id = Some(file_id);
        self
    }

    #[must_use]
    pub fn prompt_hint(mut self, prompt_hint: impl Into<String>) -> Self {
        self.prompt_hint = Some(prompt_hint.into());
        self
    }
}

#[async_trait::async_trait]
impl Factory for ImageFactory {
    type Model = images::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let project_id = match self.project_id {
            Some(id) => id,
            None => super::projects::project().create(db).await?.id,
        };

        images::ActiveModel {
            project_id: ActiveValue::Set(project_id),
            name: ActiveValue::Set(self.name.unwrap_or_else(fake_sentence)),
            file_id: ActiveValue::Set(self.file_id),
            prompt_hint: ActiveValue::Set(self.prompt_hint.unwrap_or_default()),
            metadata_json: ActiveValue::Set(Some(fake_json())),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

/// Build a persisted audio track.
#[derive(Clone, Default)]
pub struct AudioTrackFactory {
    project_id: Option<i64>,
    name: Option<String>,
    file_id: Option<i64>,
    transcript: Option<String>,
    prompt_hint: Option<String>,
}

impl AudioTrackFactory {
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
    pub fn file_id(mut self, file_id: i64) -> Self {
        self.file_id = Some(file_id);
        self
    }

    #[must_use]
    pub fn transcript(mut self, transcript: impl Into<String>) -> Self {
        self.transcript = Some(transcript.into());
        self
    }
}

#[async_trait::async_trait]
impl Factory for AudioTrackFactory {
    type Model = audio_tracks::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let project_id = match self.project_id {
            Some(id) => id,
            None => super::projects::project().create(db).await?.id,
        };

        audio_tracks::ActiveModel {
            project_id: ActiveValue::Set(project_id),
            name: ActiveValue::Set(self.name.unwrap_or_else(fake_sentence)),
            file_id: ActiveValue::Set(self.file_id),
            transcript: ActiveValue::Set(self.transcript.unwrap_or_default()),
            prompt_hint: ActiveValue::Set(self.prompt_hint.unwrap_or_default()),
            metadata_json: ActiveValue::Set(Some(fake_json())),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

/// Build a persisted scene version.
#[derive(Clone, Default)]
pub struct SceneVersionFactory {
    scene_id: Option<i64>,
    project_id: Option<i64>,
    version_number: Option<i64>,
    title: Option<String>,
    shared_prompt: Option<String>,
    default_adapter_key: Option<String>,
    default_workflow_profile_key: Option<String>,
}

impl SceneVersionFactory {
    #[must_use]
    pub fn for_scene(mut self, scene: &skyfilm::models::scenes::Model) -> Self {
        self.scene_id = Some(scene.id);
        self.project_id = Some(scene.project_id);
        self
    }

    #[must_use]
    pub fn version_number(mut self, version_number: i64) -> Self {
        self.version_number = Some(version_number);
        self
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    #[must_use]
    pub fn shared_prompt(mut self, shared_prompt: impl Into<String>) -> Self {
        self.shared_prompt = Some(shared_prompt.into());
        self
    }

    #[must_use]
    pub fn default_adapter_key(mut self, adapter_key: impl Into<String>) -> Self {
        self.default_adapter_key = Some(adapter_key.into());
        self
    }
}

#[async_trait::async_trait]
impl Factory for SceneVersionFactory {
    type Model = scene_versions::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let (scene_id, project_id) = match (self.scene_id, self.project_id) {
            (Some(scene_id), Some(project_id)) => (scene_id, project_id),
            _ => {
                let project = super::projects::project().create(db).await?;
                let scene = super::projects::scene()
                    .for_project(&project)
                    .create(db)
                    .await?;
                (scene.id, project.id)
            }
        };
        let _ = project_id;
        let version_number = if let Some(number) = self.version_number {
            number
        } else {
            scene_versions::Entity::find()
                .filter(scene_versions::Column::SceneId.eq(scene_id))
                .order_by_desc(scene_versions::Column::VersionNumber)
                .one(db)
                .await?
                .map_or(1, |version| version.version_number + 1)
        };

        scene_versions::ActiveModel {
            scene_id: ActiveValue::Set(scene_id),
            version_number: ActiveValue::Set(version_number),
            title: ActiveValue::Set(self.title.unwrap_or_else(fake_sentence)),
            shared_prompt: ActiveValue::Set(self.shared_prompt.unwrap_or_default()),
            default_adapter_key: ActiveValue::Set(self.default_adapter_key),
            default_workflow_profile_key: ActiveValue::Set(self.default_workflow_profile_key),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

/// Build a persisted shot-version workflow.
#[derive(Clone, Default)]
pub struct ShotVersionWorkflowFactory {
    shot_version_id: Option<i64>,
    adapter_key: Option<String>,
    origin: Option<String>,
    ui_workflow_json: Option<serde_json::Value>,
    api_workflow_json: Option<serde_json::Value>,
    bindings_json: Option<serde_json::Value>,
    api_stale: Option<bool>,
}

impl ShotVersionWorkflowFactory {
    #[must_use]
    pub fn for_shot_version(mut self, version: &skyfilm::models::shot_versions::Model) -> Self {
        self.shot_version_id = Some(version.id);
        self
    }

    #[must_use]
    pub fn ui_workflow_json(mut self, value: serde_json::Value) -> Self {
        self.ui_workflow_json = Some(value);
        self
    }

    #[must_use]
    pub fn api_workflow_json(mut self, value: serde_json::Value) -> Self {
        self.api_workflow_json = Some(value);
        self
    }

    #[must_use]
    pub fn bindings_json(mut self, value: serde_json::Value) -> Self {
        self.bindings_json = Some(value);
        self
    }

    #[must_use]
    pub fn api_stale(mut self, api_stale: bool) -> Self {
        self.api_stale = Some(api_stale);
        self
    }
}

#[async_trait::async_trait]
impl Factory for ShotVersionWorkflowFactory {
    type Model = shot_version_workflows::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let shot_version_id = match self.shot_version_id {
            Some(id) => id,
            None => super::shots::shot_version().create(db).await?.id,
        };

        shot_version_workflows::ActiveModel {
            shot_version_id: ActiveValue::Set(shot_version_id),
            adapter_key: ActiveValue::Set(self.adapter_key.or_else(|| Some("comfyui".to_string()))),
            origin: ActiveValue::Set(self.origin.unwrap_or_else(|| "bundled".to_string())),
            ui_workflow_json: ActiveValue::Set(self.ui_workflow_json),
            api_workflow_json: ActiveValue::Set(self.api_workflow_json.or_else(|| {
                Some(serde_json::json!({
                    "41": {
                        "class_type": "Vidu2ReferenceVideoNode",
                        "inputs": { "prompt": "test prompt", "seed": 1 }
                    }
                }))
            })),
            bindings_json: ActiveValue::Set(self.bindings_json.or_else(|| {
                Some(serde_json::json!({
                    "version": 1,
                    "slots": {
                        "prompt": { "node": "41", "input": "prompt", "kind": "prompt", "managed": true }
                    }
                }))
            })),
            api_stale: ActiveValue::Set(self.api_stale.unwrap_or(false)),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

/// Build a persisted script element.
#[derive(Clone, Default)]
pub struct ScriptElementFactory {
    project_id: Option<i64>,
    scene_id: Option<i64>,
    character_id: Option<i64>,
    element_type: Option<String>,
    content: Option<String>,
    position: Option<i64>,
}

impl ScriptElementFactory {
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
    pub fn with_character(mut self, character: &characters::Model) -> Self {
        self.character_id = Some(character.id);
        self
    }

    #[must_use]
    pub fn element_type(mut self, element_type: impl Into<String>) -> Self {
        self.element_type = Some(element_type.into());
        self
    }

    #[must_use]
    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = Some(content.into());
        self
    }

    #[must_use]
    pub fn position(mut self, position: i64) -> Self {
        self.position = Some(position);
        self
    }
}

#[async_trait::async_trait]
impl Factory for ScriptElementFactory {
    type Model = script_elements::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let project_id = match self.project_id {
            Some(id) => id,
            None => super::projects::project().create(db).await?.id,
        };
        let scene_id = match self.scene_id {
            Some(id) => id,
            None => {
                super::projects::scene()
                    .for_project_id(project_id)
                    .create(db)
                    .await?
                    .id
            }
        };

        script_elements::ActiveModel {
            project_id: ActiveValue::Set(project_id),
            scene_id: ActiveValue::Set(scene_id),
            character_id: ActiveValue::Set(self.character_id),
            element_type: ActiveValue::Set(
                self.element_type.unwrap_or_else(|| "dialogue".to_string()),
            ),
            content: ActiveValue::Set(self.content.unwrap_or_else(fake_paragraph)),
            position: ActiveValue::Set(self.position.unwrap_or(0)),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

#[must_use]
pub fn character() -> CharacterFactory {
    CharacterFactory::default()
}

#[must_use]
pub fn location() -> LocationFactory {
    LocationFactory::default()
}

#[must_use]
pub fn image() -> ImageFactory {
    ImageFactory::default()
}

#[must_use]
pub fn audio_track() -> AudioTrackFactory {
    AudioTrackFactory::default()
}

#[must_use]
pub fn scene_version() -> SceneVersionFactory {
    SceneVersionFactory::default()
}

#[must_use]
pub fn shot_version_workflow() -> ShotVersionWorkflowFactory {
    ShotVersionWorkflowFactory::default()
}

#[must_use]
pub fn script_element() -> ScriptElementFactory {
    ScriptElementFactory::default()
}
