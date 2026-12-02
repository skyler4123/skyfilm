use loco_rs::prelude::*;
use skyfilm::models::{
    asset_versions_shot_versions_link, assets_shots_link, shot_version_outputs_shot_versions_link,
    shots_script_elements_link,
};

use super::Factory;

/// Build a shot ↔ script element link.
#[derive(Clone, Default)]
pub struct ShotsScriptElementsLinkFactory {
    shot_id: Option<i64>,
    script_element_id: Option<i64>,
    link_role: Option<String>,
    position: Option<i64>,
}

impl ShotsScriptElementsLinkFactory {
    #[must_use]
    pub fn for_shot(mut self, shot: &skyfilm::models::shots::Model) -> Self {
        self.shot_id = Some(shot.id);
        self
    }

    #[must_use]
    pub fn for_script_element(mut self, element: &skyfilm::models::script_elements::Model) -> Self {
        self.script_element_id = Some(element.id);
        self
    }

    #[must_use]
    pub fn link_role(mut self, role: impl Into<String>) -> Self {
        self.link_role = Some(role.into());
        self
    }

    #[must_use]
    pub fn position(mut self, position: i64) -> Self {
        self.position = Some(position);
        self
    }
}

#[async_trait::async_trait]
impl Factory for ShotsScriptElementsLinkFactory {
    type Model = shots_script_elements_link::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let shot_id = match self.shot_id {
            Some(id) => id,
            None => super::shots::shot().create(db).await?.id,
        };
        let script_element_id = match self.script_element_id {
            Some(id) => id,
            None => super::assets::script_element().create(db).await?.id,
        };

        shots_script_elements_link::Model::link(
            db,
            shot_id,
            script_element_id,
            self.link_role.or_else(|| Some("dialogue".to_string())),
            self.position.unwrap_or(0),
        )
        .await
    }
}

/// Build an asset ↔ shot cast link.
#[derive(Clone, Default)]
pub struct AssetsShotsLinkFactory {
    asset_id: Option<i64>,
    shot_id: Option<i64>,
    cast_role: Option<String>,
    notes: Option<String>,
}

impl AssetsShotsLinkFactory {
    #[must_use]
    pub fn for_asset(mut self, asset: &skyfilm::models::assets::Model) -> Self {
        self.asset_id = Some(asset.id);
        self
    }

    #[must_use]
    pub fn for_shot(mut self, shot: &skyfilm::models::shots::Model) -> Self {
        self.shot_id = Some(shot.id);
        self
    }

    #[must_use]
    pub fn cast_role(mut self, role: impl Into<String>) -> Self {
        self.cast_role = Some(role.into());
        self
    }

    #[must_use]
    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }
}

#[async_trait::async_trait]
impl Factory for AssetsShotsLinkFactory {
    type Model = assets_shots_link::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let asset_id = match self.asset_id {
            Some(id) => id,
            None => super::assets::asset().create(db).await?.id,
        };
        let shot_id = match self.shot_id {
            Some(id) => id,
            None => super::shots::shot().create(db).await?.id,
        };

        assets_shots_link::Model::link(
            db,
            asset_id,
            shot_id,
            self.cast_role.or_else(|| Some("lead".to_string())),
            self.notes,
        )
        .await
    }
}

/// Build an asset version ↔ shot version link.
#[derive(Clone, Default)]
pub struct AssetVersionsShotVersionsLinkFactory {
    asset_version_id: Option<i64>,
    shot_version_id: Option<i64>,
    slot_name: Option<String>,
    metadata_json: Option<serde_json::Value>,
}

impl AssetVersionsShotVersionsLinkFactory {
    #[must_use]
    pub fn for_asset_version(mut self, version: &skyfilm::models::asset_versions::Model) -> Self {
        self.asset_version_id = Some(version.id);
        self
    }

    #[must_use]
    pub fn for_shot_version(mut self, version: &skyfilm::models::shot_versions::Model) -> Self {
        self.shot_version_id = Some(version.id);
        self
    }

    #[must_use]
    pub fn slot_name(mut self, slot_name: impl Into<String>) -> Self {
        self.slot_name = Some(slot_name.into());
        self
    }
}

#[async_trait::async_trait]
impl Factory for AssetVersionsShotVersionsLinkFactory {
    type Model = asset_versions_shot_versions_link::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let asset_version_id = match self.asset_version_id {
            Some(id) => id,
            None => super::assets::asset_version().create(db).await?.id,
        };
        let shot_version_id = match self.shot_version_id {
            Some(id) => id,
            None => super::shots::shot_version().create(db).await?.id,
        };

        asset_versions_shot_versions_link::Model::link(
            db,
            asset_version_id,
            shot_version_id,
            self.slot_name.or_else(|| Some("reference".to_string())),
            self.metadata_json,
        )
        .await
    }
}

/// Build a prior output ↔ downstream shot version link.
#[derive(Clone, Default)]
pub struct ShotVersionOutputsShotVersionsLinkFactory {
    shot_version_output_id: Option<i64>,
    shot_version_id: Option<i64>,
    slot_name: Option<String>,
    metadata_json: Option<serde_json::Value>,
}

impl ShotVersionOutputsShotVersionsLinkFactory {
    #[must_use]
    pub fn for_shot_version_output(
        mut self,
        output: &skyfilm::models::shot_version_outputs::Model,
    ) -> Self {
        self.shot_version_output_id = Some(output.id);
        self
    }

    #[must_use]
    pub fn for_shot_version(mut self, version: &skyfilm::models::shot_versions::Model) -> Self {
        self.shot_version_id = Some(version.id);
        self
    }

    #[must_use]
    pub fn slot_name(mut self, slot_name: impl Into<String>) -> Self {
        self.slot_name = Some(slot_name.into());
        self
    }
}

#[async_trait::async_trait]
impl Factory for ShotVersionOutputsShotVersionsLinkFactory {
    type Model = shot_version_outputs_shot_versions_link::Model;

    async fn create(self, db: &DatabaseConnection) -> ModelResult<Self::Model> {
        let shot_version_output_id = match self.shot_version_output_id {
            Some(id) => id,
            None => super::shots::shot_version_output().create(db).await?.id,
        };
        let shot_version_id = match self.shot_version_id {
            Some(id) => id,
            None => super::shots::shot_version().create(db).await?.id,
        };

        shot_version_outputs_shot_versions_link::Model::link(
            db,
            shot_version_output_id,
            shot_version_id,
            self.slot_name.unwrap_or_else(|| "continuity".to_string()),
            self.metadata_json,
        )
        .await
    }
}

#[must_use]
pub fn shots_script_elements_link() -> ShotsScriptElementsLinkFactory {
    ShotsScriptElementsLinkFactory::default()
}

#[must_use]
pub fn assets_shots_link() -> AssetsShotsLinkFactory {
    AssetsShotsLinkFactory::default()
}

#[must_use]
pub fn asset_versions_shot_versions_link() -> AssetVersionsShotVersionsLinkFactory {
    AssetVersionsShotVersionsLinkFactory::default()
}

#[must_use]
pub fn shot_version_outputs_shot_versions_link() -> ShotVersionOutputsShotVersionsLinkFactory {
    ShotVersionOutputsShotVersionsLinkFactory::default()
}
