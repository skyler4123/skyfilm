use std::collections::HashMap;
use std::path::Path;

use loco_rs::prelude::*;
use loco_rs::storage::Storage;
use serde::Deserialize;
use ts_rs::TS;

pub use super::_entities::projects::{ActiveModel, Column, Entity, Model};

/// The request body for creating and updating a project.
#[derive(Debug, Deserialize, Validate, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ProjectParams {
    #[validate(length(
        min = 1,
        max = 120,
        message = "Project name must be between 1 and 120 characters."
    ))]
    pub name: String,
    pub logline: Option<String>,
    pub status: Option<String>,
}

/// The list query for the Shell-First projects page.
#[derive(Debug, Default, Deserialize)]
pub struct ProjectsListQuery {
    #[serde(flatten)]
    pub pagination: query::PaginationQuery,
    /// `all` (or omitted), `draft`, `active`, or `archived`.
    pub status: Option<String>,
    /// Case-insensitive name/logline search.
    pub q: Option<String>,
    /// `recent` (default), `name`, or `shots`.
    pub sort: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProjectSort {
    Recent,
    Name,
    Shots,
}

impl ProjectsListQuery {
    fn status_filter(&self) -> Result<Option<&'static str>, ModelError> {
        match self.status.as_deref() {
            None | Some("all") => Ok(None),
            Some("draft") => Ok(Some("draft")),
            Some("active") => Ok(Some("active")),
            Some("archived") => Ok(Some("archived")),
            Some(_) => Err(crate::models::field_error("status", "invalid")),
        }
    }

    fn sort(&self) -> Result<ProjectSort, ModelError> {
        match self.sort.as_deref() {
            None | Some("recent") => Ok(ProjectSort::Recent),
            Some("name") => Ok(ProjectSort::Name),
            Some("shots") => Ok(ProjectSort::Shots),
            Some(_) => Err(crate::models::field_error("sort", "invalid")),
        }
    }

    fn page(&self) -> u64 {
        self.pagination.page.max(1)
    }

    fn page_size(&self) -> u64 {
        self.pagination.page_size.clamp(1, 100)
    }
}

/// A project plus the aggregate numbers rendered on its card.
#[derive(Debug)]
pub struct ProjectWithCounts {
    pub project: Model,
    pub scene_count: u64,
    pub shot_count: u64,
    pub completed_shot_count: u64,
}

/// Per-status totals for the filter tabs. Deliberately independent of the
/// active search/filter.
#[derive(Debug, Default, Clone, Copy)]
pub struct ProjectStatusCounts {
    pub all: u64,
    pub draft: u64,
    pub active: u64,
    pub archived: u64,
}

/// One page of project cards plus the tab counts.
#[derive(Debug)]
pub struct ProjectListResult {
    pub items: Vec<ProjectWithCounts>,
    pub counts: ProjectStatusCounts,
    pub meta: PagerMeta,
}

/// The project dashboard data: the project plus its scene tree.
#[derive(Debug)]
pub struct ProjectDashboard {
    pub project: Model,
    pub scenes: Vec<SceneDashboard>,
    pub has_active_render: bool,
}

/// One scene and its shots.
#[derive(Debug)]
pub struct SceneDashboard {
    pub scene: super::scenes::Model,
    pub scene_version: Option<super::scene_versions::Model>,
    pub shots: Vec<ShotDashboard>,
}

/// One shot and its versions.
#[derive(Debug)]
pub struct ShotDashboard {
    pub shot: super::shots::Model,
    pub versions: Vec<VersionDashboard>,
}

/// One shot version and the files it produced.
#[derive(Debug)]
pub struct VersionDashboard {
    pub version: super::shot_versions::Model,
    pub outputs: Vec<OutputDashboard>,
}

/// One rendered output and its stored file, when linked.
#[derive(Debug)]
pub struct OutputDashboard {
    pub output: super::shot_version_outputs::Model,
    pub file: Option<super::files::Model>,
}

fn validate_status(status: &str) -> Result<(), ModelError> {
    if matches!(status, "draft" | "active" | "archived") {
        Ok(())
    } else {
        Err(crate::models::field_error("status", "invalid"))
    }
}

async fn status_counts(
    db: &DatabaseConnection,
    condition: Condition,
) -> ModelResult<ProjectStatusCounts> {
    let rows = Entity::find()
        .select_only()
        .column(Column::Status)
        .column_as(Column::Id.count(), "count")
        .filter(condition)
        .group_by(Column::Status)
        .into_tuple::<(String, i64)>()
        .all(db)
        .await?;

    let mut counts = ProjectStatusCounts::default();
    for (status, count) in rows {
        let count = count.max(0) as u64;
        counts.all += count;
        match status.as_str() {
            "draft" => counts.draft = count,
            "active" => counts.active = count,
            "archived" => counts.archived = count,
            _ => {}
        }
    }
    Ok(counts)
}

async fn scene_counts(
    db: &DatabaseConnection,
    project_ids: &[i64],
) -> ModelResult<HashMap<i64, u64>> {
    let rows = super::scenes::Entity::find()
        .select_only()
        .column(super::scenes::Column::ProjectId)
        .column_as(super::scenes::Column::Id.count(), "count")
        .filter(super::scenes::Column::ProjectId.is_in(project_ids.to_vec()))
        .group_by(super::scenes::Column::ProjectId)
        .into_tuple::<(i64, i64)>()
        .all(db)
        .await?;

    Ok(rows
        .into_iter()
        .map(|(project_id, count)| (project_id, count.max(0) as u64))
        .collect())
}

/// Count all shots and the shots with a selected active version.
async fn shot_counts(
    db: &DatabaseConnection,
    project_ids: &[i64],
) -> ModelResult<HashMap<i64, (u64, u64)>> {
    let rows = super::shots::Entity::find()
        .select_only()
        .column(super::shots::Column::ProjectId)
        .column_as(super::shots::Column::Id.count(), "total")
        .column_as(super::shots::Column::ActiveVersionId.count(), "completed")
        .filter(super::shots::Column::ProjectId.is_in(project_ids.to_vec()))
        .group_by(super::shots::Column::ProjectId)
        .into_tuple::<(i64, i64, i64)>()
        .all(db)
        .await?;

    Ok(rows
        .into_iter()
        .map(|(project_id, total, completed)| {
            (project_id, (total.max(0) as u64, completed.max(0) as u64))
        })
        .collect())
}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        let mut this = self;
        if insert {
            crate::models::assign_uid(&mut this.uid);
        } else if this.updated_at.is_unchanged() {
            this.updated_at = ActiveValue::Set(chrono::Utc::now().into());
        }
        Ok(this)
    }

    /// Create the project's root folder and the system `Shots` folder as part
    /// of the same insert.
    ///
    /// `SeaORM` runs this inside the transaction used by `create`, so a
    /// project can never commit without its folders. The partial unique index
    /// on root folders backs the same invariant in the database.
    async fn after_save<C>(model: Model, db: &C, insert: bool) -> std::result::Result<Model, DbErr>
    where
        C: ConnectionTrait,
    {
        if insert {
            let root = super::folders::ActiveModel {
                project_id: ActiveValue::Set(model.id),
                name: ActiveValue::Set(super::folders::DEFAULT_NAME.to_string()),
                ..Default::default()
            }
            .insert(db)
            .await?;

            super::folders::ActiveModel {
                project_id: ActiveValue::Set(model.id),
                parent_id: ActiveValue::Set(Some(root.id)),
                name: ActiveValue::Set(super::folders::SHOTS_NAME.to_string()),
                ..Default::default()
            }
            .insert(db)
            .await?;

            let library = super::folders::Model::ensure_library_for_project(db, model.id)
                .await
                .map_err(|error| DbErr::Custom(error.to_string()))?;
            for name in [
                super::folders::CHARACTERS_NAME,
                super::folders::LOCATIONS_NAME,
                super::folders::IMAGES_NAME,
                super::folders::AUDIO_NAME,
            ] {
                super::folders::ActiveModel {
                    project_id: ActiveValue::Set(model.id),
                    parent_id: ActiveValue::Set(Some(library.id)),
                    name: ActiveValue::Set(name.to_string()),
                    ..Default::default()
                }
                .insert(db)
                .await?;
            }
        }
        Ok(model)
    }
}

impl Model {
    /// Find a project by its public UID.
    ///
    /// # Errors
    /// Returns `ModelError::EntityNotFound` when no project has the UID.
    pub async fn find_by_uid(db: &DatabaseConnection, uid: Uuid) -> ModelResult<Self> {
        let model = Entity::find().filter(Column::Uid.eq(uid)).one(db).await?;
        model.ok_or(ModelError::EntityNotFound)
    }

    /// A page of project cards.
    ///
    /// Counts are aggregated in bulk, not per project. The result is sorted and
    /// sliced in Rust so the shot-count sort can use the same aggregates. This
    /// is intentional for the local single-user app; the list is small.
    ///
    /// # Errors
    /// Returns a validation error for an invalid status/sort, or a database
    /// error when a query fails.
    pub async fn list(
        db: &DatabaseConnection,
        list_query: &ProjectsListQuery,
    ) -> ModelResult<ProjectListResult> {
        let status_filter = list_query.status_filter()?;
        let sort = list_query.sort()?;
        let page = list_query.page();
        let page_size = list_query.page_size();

        let base_condition = Condition::all();
        let counts = status_counts(db, base_condition.clone()).await?;

        let mut condition = base_condition;
        if let Some(status) = status_filter {
            condition = condition.add(Column::Status.eq(status));
        }
        if let Some(search) = list_query
            .q
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            condition = condition.add(
                Condition::any()
                    .add(Column::Name.contains(search))
                    .add(Column::Logline.contains(search)),
            );
        }

        let projects = Entity::find()
            .filter(condition)
            .order_by_desc(Column::UpdatedAt)
            .order_by_asc(Column::Name)
            .all(db)
            .await?;

        if projects.is_empty() {
            return Ok(ProjectListResult {
                items: Vec::new(),
                counts,
                meta: PagerMeta {
                    page,
                    page_size,
                    total_pages: 0,
                    total_items: 0,
                },
            });
        }

        let project_ids = projects
            .iter()
            .map(|project| project.id)
            .collect::<Vec<_>>();
        let scene_counts = scene_counts(db, &project_ids).await?;
        let shot_counts = shot_counts(db, &project_ids).await?;

        let mut items = projects
            .into_iter()
            .map(|project| {
                let (shot_count, completed_shot_count) =
                    shot_counts.get(&project.id).copied().unwrap_or((0, 0));
                ProjectWithCounts {
                    scene_count: scene_counts.get(&project.id).copied().unwrap_or(0),
                    shot_count,
                    completed_shot_count,
                    project,
                }
            })
            .collect::<Vec<_>>();

        if sort == ProjectSort::Name {
            items.sort_by_cached_key(|item| item.project.name.to_lowercase());
        } else if sort == ProjectSort::Shots {
            items.sort_by(|a, b| {
                b.shot_count.cmp(&a.shot_count).then_with(|| {
                    a.project
                        .name
                        .to_lowercase()
                        .cmp(&b.project.name.to_lowercase())
                })
            });
        }

        let total_items = items.len() as u64;
        let total_pages = total_items.div_ceil(page_size);
        let start = (page - 1).saturating_mul(page_size) as usize;
        let items = items
            .into_iter()
            .skip(start)
            .take(page_size as usize)
            .collect::<Vec<_>>();

        Ok(ProjectListResult {
            items,
            counts,
            meta: PagerMeta {
                page,
                page_size,
                total_pages,
                total_items,
            },
        })
    }

    /// Creates a project and its folder tree in one transaction.
    ///
    /// # Errors
    /// Returns a validation error for invalid params, or a database error.
    pub async fn create(db: &DatabaseConnection, params: &ProjectParams) -> ModelResult<Self> {
        let name = params.name.trim();
        if name.is_empty() {
            return Err(crate::models::field_error("name", "required"));
        }
        validator::Validate::validate(params)
            .map_err(|errors| ModelError::Validation(errors.into()))?;

        let logline = params
            .logline
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        if logline.is_some_and(|value| value.chars().count() > 2000) {
            return Err(crate::models::field_error("logline", "too_long"));
        }
        let status = params.status.as_deref().unwrap_or("draft");
        validate_status(status)?;

        let txn = db.begin().await?;
        let project = ActiveModel {
            name: ActiveValue::Set(name.to_string()),
            logline: ActiveValue::Set(logline.map(str::to_string)),
            status: ActiveValue::Set(status.to_string()),
            ..Default::default()
        }
        .insert(&txn)
        .await?;

        txn.commit().await?;
        Ok(project)
    }

    /// Updates a project.
    ///
    /// # Errors
    /// Returns a validation error for invalid params, `EntityNotFound` when
    /// the project is missing, or a database error.
    pub async fn update(
        db: &DatabaseConnection,
        uid: Uuid,
        params: &ProjectParams,
    ) -> ModelResult<Self> {
        let project = Self::find_by_uid(db, uid).await?;
        let name = params.name.trim();
        if name.is_empty() {
            return Err(crate::models::field_error("name", "required"));
        }
        validator::Validate::validate(params)
            .map_err(|errors| ModelError::Validation(errors.into()))?;

        let logline = params
            .logline
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        if logline.is_some_and(|value| value.chars().count() > 2000) {
            return Err(crate::models::field_error("logline", "too_long"));
        }
        let status = params
            .status
            .as_deref()
            .unwrap_or(project.status.as_str())
            .to_string();
        validate_status(&status)?;

        let mut active = project.into_active_model();
        active.name = ActiveValue::Set(name.to_string());
        active.logline = ActiveValue::Set(logline.map(str::to_string));
        active.status = ActiveValue::Set(status);
        Ok(active.update(db).await?)
    }

    /// Deletes a project.
    ///
    /// Stored media blobs from the project's entire folder tree are removed
    /// before the project row. The folder and file rows are removed by the
    /// database foreign-key cascade.
    ///
    /// # Errors
    /// Returns `EntityNotFound` when the project is missing, or a
    /// storage/database error.
    pub async fn delete(db: &DatabaseConnection, storage: &Storage, uid: Uuid) -> ModelResult<()> {
        let project = Self::find_by_uid(db, uid).await?;

        for file in super::files::Model::list_for_project(db, project.id).await? {
            storage
                .delete(Path::new(&file.storage_key))
                .await
                .map_err(ModelError::wrap)?;
        }

        project.into_active_model().delete(db).await?;
        Ok(())
    }

    /// The root folder that owns this project's media files.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn folder(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Option<super::folders::Model>> {
        Ok(super::folders::Entity::find()
            .filter(super::folders::Column::ProjectId.eq(self.id))
            .filter(super::folders::Column::ParentId.is_null())
            .one(db)
            .await?)
    }

    /// Scenes in this project, in production order.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn scenes(&self, db: &DatabaseConnection) -> ModelResult<Vec<super::scenes::Model>> {
        Ok(self
            .find_related(super::scenes::Entity)
            .order_by_asc(super::scenes::Column::Position)
            .order_by_asc(super::scenes::Column::SceneNumber)
            .all(db)
            .await?)
    }

    /// Load the scene/shot/version tree for the Shell-First project dashboard.
    ///
    /// This is the read model behind `GET /projects/{uid}.json`. The list is
    /// intentionally loaded in full: the local single-user app has a small
    /// number of scenes and renders.
    ///
    /// # Errors
    /// Returns a database error when any part of the tree cannot be loaded.
    pub async fn dashboard(&self, db: &DatabaseConnection) -> ModelResult<ProjectDashboard> {
        let mut has_active_render = false;
        let mut scene_dashboards = Vec::new();

        for scene in self.scenes(db).await? {
            let scene_version = scene.latest_version(db).await?;
            let mut shot_dashboards = Vec::new();

            for shot in scene.shots(db).await? {
                let mut version_dashboards = Vec::new();

                for version in shot.versions(db).await? {
                    if matches!(
                        version.status.as_str(),
                        super::shot_versions::STATUS_QUEUED
                            | super::shot_versions::STATUS_RENDERING
                    ) {
                        has_active_render = true;
                    }

                    let mut outputs = Vec::new();
                    for output in version.outputs(db).await? {
                        let file = output.file(db).await?;
                        outputs.push(OutputDashboard { output, file });
                    }

                    version_dashboards.push(VersionDashboard { version, outputs });
                }

                shot_dashboards.push(ShotDashboard {
                    shot,
                    versions: version_dashboards,
                });
            }

            scene_dashboards.push(SceneDashboard {
                scene,
                scene_version,
                shots: shot_dashboards,
            });
        }

        Ok(ProjectDashboard {
            project: self.clone(),
            scenes: scene_dashboards,
            has_active_render,
        })
    }

    /// Script elements in this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn script_elements(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::script_elements::Model>> {
        Ok(self
            .find_related(super::script_elements::Entity)
            .all(db)
            .await?)
    }

    /// Camera presets available to this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn camera_presets(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::camera_presets::Model>> {
        Ok(self
            .find_related(super::camera_presets::Entity)
            .all(db)
            .await?)
    }

    /// Prompt presets available to this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn prompt_presets(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::prompt_presets::Model>> {
        Ok(self
            .find_related(super::prompt_presets::Entity)
            .all(db)
            .await?)
    }

    /// Shots in this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn shots(&self, db: &DatabaseConnection) -> ModelResult<Vec<super::shots::Model>> {
        Ok(self.find_related(super::shots::Entity).all(db).await?)
    }

    /// Render adapter configurations scoped to this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn render_adapter_configs(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::render_adapter_configs::Model>> {
        Ok(self
            .find_related(super::render_adapter_configs::Entity)
            .all(db)
            .await?)
    }

    /// Production events recorded for this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn production_events(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::production_events::Model>> {
        Ok(self
            .find_related(super::production_events::Entity)
            .all(db)
            .await?)
    }

    /// Storage usage snapshots for this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn storage_usage_snapshots(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::storage_usage_snapshots::Model>> {
        Ok(self
            .find_related(super::storage_usage_snapshots::Entity)
            .all(db)
            .await?)
    }

    /// Action usage events for this project.
    ///
    /// # Errors
    /// Returns a database error when the query fails.
    pub async fn action_usage_events(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Vec<super::action_usage_events::Model>> {
        Ok(self
            .find_related(super::action_usage_events::Entity)
            .all(db)
            .await?)
    }
}

impl ActiveModel {}

impl Entity {}
