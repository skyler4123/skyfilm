use loco_rs::prelude::*;
use skyfilm::models::{asset_versions, assets, script_elements};

use super::{fake_json, fake_name, fake_paragraph, fake_sentence, unique_suffix, Factory};

/// Build a persisted reusable asset.
#[derive(Clone, Default)]
pub struct AssetFactory {
    project_id: Option<i64>,
    asset_type: Option<String>,
    name: Option<String>,
    description: Option<String>,
    tags_json: Option<serde_json::Value>,
    metadata_json: Option<serde_json::Value>,
    with_locked_version: bool,
}

impl AssetFactory {
    #[must_use]
    pub fn for_project(mut self, project: &skyfilm::models::projects::Model) -> Self {
        self.project_id = Some(project.id);
        self
    }

    #[must_use]
    pub fn asset_type(mut self, asset_type: impl Into<String>) -> Self {
        self.asset_type = Some(asset_type.into());
        self
    }

    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn with_locked_version(mut self) -> Self {
        self.with_locked_version = true;
        self
    }
}

#[async_trait::async_trait]
impl Factory for AssetFactory {
    type Model = assets::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let project_id = match self.project_id {
            Some(id) => id,
            None => super::projects::project().create(db).await?.id,
        };

        let asset = assets::ActiveModel {
            project_id: ActiveValue::Set(project_id),
            asset_type: ActiveValue::Set(
                self.asset_type.unwrap_or_else(|| "character".to_string()),
            ),
            name: ActiveValue::Set(self.name.unwrap_or_else(fake_name)),
            description: ActiveValue::Set(self.description.or_else(|| Some(fake_paragraph()))),
            tags_json: ActiveValue::Set(self.tags_json.or_else(|| Some(fake_json()))),
            metadata_json: ActiveValue::Set(self.metadata_json.or_else(|| Some(fake_json()))),
            ..Default::default()
        }
        .insert(db)
        .await?;

        if self.with_locked_version {
            let version = asset_version().for_asset(&asset).create(db).await?;
            return asset.into_active_model().lock_version(db, &version).await;
        }

        Ok(asset)
    }
}

/// Build a persisted asset version.
#[derive(Clone, Default)]
pub struct AssetVersionFactory {
    asset_id: Option<i64>,
    version_number: Option<i64>,
    notes: Option<String>,
    prompt_override: Option<String>,
    width: Option<i64>,
    height: Option<i64>,
    duration_ms: Option<i64>,
    byte_size: Option<i64>,
    mime_type: Option<String>,
    metadata_json: Option<serde_json::Value>,
}

impl AssetVersionFactory {
    #[must_use]
    pub fn for_asset(mut self, asset: &assets::Model) -> Self {
        self.asset_id = Some(asset.id);
        self
    }

    #[must_use]
    pub fn version_number(mut self, version_number: i64) -> Self {
        self.version_number = Some(version_number);
        self
    }

    #[must_use]
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }

    #[must_use]
    pub fn prompt_override(mut self, prompt: impl Into<String>) -> Self {
        self.prompt_override = Some(prompt.into());
        self
    }

    #[must_use]
    pub fn mime_type(mut self, mime_type: impl Into<String>) -> Self {
        self.mime_type = Some(mime_type.into());
        self
    }
}

#[async_trait::async_trait]
impl Factory for AssetVersionFactory {
    type Model = asset_versions::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let asset_id = match self.asset_id {
            Some(id) => id,
            None => asset().create(db).await?.id,
        };

        asset_versions::ActiveModel {
            asset_id: ActiveValue::Set(asset_id),
            version_number: ActiveValue::Set(self.version_number.unwrap_or(1)),
            notes: ActiveValue::Set(self.notes.or_else(|| Some(fake_sentence()))),
            prompt_override: ActiveValue::Set(self.prompt_override),
            width: ActiveValue::Set(Some(self.width.unwrap_or(1024))),
            height: ActiveValue::Set(Some(self.height.unwrap_or(1024))),
            duration_ms: ActiveValue::Set(self.duration_ms),
            byte_size: ActiveValue::Set(Some(self.byte_size.unwrap_or(1024))),
            checksum: ActiveValue::Set(Some(unique_suffix())),
            storage_key: ActiveValue::Set(Some(format!(
                "assets/{asset_id}/{}.png",
                unique_suffix()
            ))),
            mime_type: ActiveValue::Set(Some(
                self.mime_type.unwrap_or_else(|| "image/png".to_string()),
            )),
            metadata_json: ActiveValue::Set(self.metadata_json.or_else(|| Some(fake_json()))),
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
    character_asset_id: Option<i64>,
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
    pub fn with_character_asset(mut self, asset: &assets::Model) -> Self {
        self.character_asset_id = Some(asset.id);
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
            character_asset_id: ActiveValue::Set(self.character_asset_id),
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
pub fn asset() -> AssetFactory {
    AssetFactory::default()
}

#[must_use]
pub fn asset_version() -> AssetVersionFactory {
    AssetVersionFactory::default()
}

#[must_use]
pub fn script_element() -> ScriptElementFactory {
    ScriptElementFactory::default()
}
