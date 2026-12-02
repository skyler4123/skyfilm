use loco_rs::prelude::*;
use skyfilm::models::{projects, scenes};

use super::{fake_json, fake_name, fake_sentence, Factory};

/// Build a persisted project.
#[derive(Clone, Default)]
pub struct ProjectFactory {
    organization_id: Option<i64>,
    name: Option<String>,
    logline: Option<String>,
    default_fps: Option<i64>,
    default_width: Option<i64>,
    default_height: Option<i64>,
    status: Option<String>,
    metadata_json: Option<serde_json::Value>,
}

impl ProjectFactory {
    #[must_use]
    pub fn for_organization(
        mut self,
        organization: &skyfilm::models::organizations::Model,
    ) -> Self {
        self.organization_id = Some(organization.id);
        self
    }

    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    #[must_use]
    pub fn logline(mut self, logline: impl Into<String>) -> Self {
        self.logline = Some(logline.into());
        self
    }

    #[must_use]
    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    #[must_use]
    pub fn with_metadata(mut self, metadata: serde_json::Value) -> Self {
        self.metadata_json = Some(metadata);
        self
    }
}

#[async_trait::async_trait]
impl Factory for ProjectFactory {
    type Model = projects::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        projects::ActiveModel {
            organization_id: ActiveValue::Set(self.organization_id),
            name: ActiveValue::Set(self.name.unwrap_or_else(fake_name)),
            logline: ActiveValue::Set(Some(self.logline.unwrap_or_else(fake_sentence))),
            default_fps: ActiveValue::Set(self.default_fps.unwrap_or(24)),
            default_width: ActiveValue::Set(self.default_width.unwrap_or(1920)),
            default_height: ActiveValue::Set(self.default_height.unwrap_or(1080)),
            status: ActiveValue::Set(self.status.unwrap_or_else(|| "draft".to_string())),
            metadata_json: ActiveValue::Set(self.metadata_json.or_else(|| Some(fake_json()))),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

/// Build a persisted scene.
#[derive(Clone, Default)]
pub struct SceneFactory {
    project_id: Option<i64>,
    scene_number: Option<i64>,
    slugline: Option<String>,
    summary: Option<String>,
    position: Option<i64>,
    status: Option<String>,
}

impl SceneFactory {
    #[must_use]
    pub fn for_project(mut self, project: &projects::Model) -> Self {
        self.project_id = Some(project.id);
        self
    }

    #[must_use]
    pub fn for_project_id(mut self, project_id: i64) -> Self {
        self.project_id = Some(project_id);
        self
    }

    #[must_use]
    pub fn number(mut self, scene_number: i64) -> Self {
        self.scene_number = Some(scene_number);
        self
    }

    #[must_use]
    pub fn slugline(mut self, slugline: impl Into<String>) -> Self {
        self.slugline = Some(slugline.into());
        self
    }

    #[must_use]
    pub fn summary(mut self, summary: impl Into<String>) -> Self {
        self.summary = Some(summary.into());
        self
    }

    #[must_use]
    pub fn position(mut self, position: i64) -> Self {
        self.position = Some(position);
        self
    }

    #[must_use]
    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }
}

#[async_trait::async_trait]
impl Factory for SceneFactory {
    type Model = scenes::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let project_id = match self.project_id {
            Some(id) => id,
            None => project().create(db).await?.id,
        };
        let scene_number = if let Some(number) = self.scene_number {
            number
        } else {
            let highest = scenes::Entity::find()
                .filter(scenes::Column::ProjectId.eq(project_id))
                .order_by_desc(scenes::Column::SceneNumber)
                .one(db)
                .await?;
            highest.map_or(1, |scene| scene.scene_number + 1)
        };

        scenes::ActiveModel {
            project_id: ActiveValue::Set(project_id),
            scene_number: ActiveValue::Set(scene_number),
            slugline: ActiveValue::Set(
                self.slugline
                    .unwrap_or_else(|| format!("INT. {} - DAY", fake_name().to_uppercase())),
            ),
            summary: ActiveValue::Set(self.summary.or_else(|| Some(fake_sentence()))),
            position: ActiveValue::Set(self.position.unwrap_or(0)),
            status: ActiveValue::Set(self.status.unwrap_or_else(|| "draft".to_string())),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(ModelError::from)
    }
}

#[must_use]
pub fn project() -> ProjectFactory {
    ProjectFactory::default()
}

#[must_use]
pub fn scene() -> SceneFactory {
    SceneFactory::default()
}
