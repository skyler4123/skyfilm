use std::path::Path;
use std::time::Duration;

use bytes::Bytes;
use chrono::{Duration as ChronoDuration, Utc};
use loco_rs::prelude::*;
use loco_rs::storage::Storage;
use sea_orm::sea_query::Expr;
use serde_json::Value;

use crate::models::{
    files, folders, projects, render_adapter_configs, shot_version_outputs, shot_versions,
};
use crate::render::adapter::{
    RenderAdapterConfig, RenderAsset, RenderHandle, RenderProgress, RenderRequest,
};
use crate::render::adapter_for;
use crate::render::settings::RenderSettings;
use crate::render::workflow_compiler::{self, WorkflowBindings};
use crate::workers::render::{RenderWorker, RenderWorkerArgs};

/// Validate and queue one shot version for rendering.
///
/// The version's own `adapter_key`, `workflow_profile_key`, and
/// `render_params_json` drive the job. A completed version is final; a failed
/// version may be retried.
///
/// # Errors
/// Returns a field error when the adapter is unsupported or the version is
/// already rendering/completed, or a queue/database error.
pub async fn enqueue(
    ctx: &AppContext,
    version: shot_versions::Model,
) -> ModelResult<shot_versions::Model> {
    let settings =
        RenderSettings::from_context(ctx).map_err(|error| ModelError::msg(&error.to_string()))?;
    let adapter_key = adapter_key(&version, &settings);

    if adapter_for(&adapter_key).is_none() {
        return Err(crate::models::field_error("adapter_key", "unsupported"));
    }

    match version.status.as_str() {
        shot_versions::STATUS_COMPLETED => {
            return Err(crate::models::field_error("render", "completed"));
        }
        shot_versions::STATUS_QUEUED | shot_versions::STATUS_RENDERING => {
            return Err(crate::models::field_error("render", "in_progress"));
        }
        _ => {}
    }

    let previous_status = version.status.clone();
    let mut active = version.into_active_model();
    active.adapter_key = ActiveValue::Set(Some(adapter_key));
    active.status = ActiveValue::Set(shot_versions::STATUS_QUEUED.to_string());
    active.progress = ActiveValue::Set(0);
    active.external_job_id = ActiveValue::Set(None);
    active.error_message = ActiveValue::Set(None);
    active.started_at = ActiveValue::Set(None);
    active.completed_at = ActiveValue::Set(None);
    let queued = active.update(&ctx.db).await?;

    let enqueue_result = RenderWorker::perform_later_unique(
        ctx,
        RenderWorkerArgs {
            shot_version_id: queued.id,
        },
        format!("render:{}", queued.id),
    )
    .await;

    if let Err(error) = enqueue_result {
        // In foreground mode a worker failure is returned here. Leave a failed
        // version alone, but put a version the worker never picked up back in
        // its previous state so the user can retry.
        if let Some(current) = shot_versions::Entity::find_by_id(queued.id)
            .one(&ctx.db)
            .await?
        {
            if current.status == shot_versions::STATUS_QUEUED {
                let mut active = current.into_active_model();
                active.status = ActiveValue::Set(previous_status);
                active.update(&ctx.db).await?;
            }
        }
        return Err(ModelError::msg(&error.to_string()));
    }

    shot_versions::Entity::find_by_id(queued.id)
        .one(&ctx.db)
        .await?
        .ok_or(ModelError::EntityNotFound)
}

/// Wait for a queued render to reach a terminal state, or until `max_wait`
/// elapses.
///
/// The dashboard's plain HTML form uses this so a quick Mock render is already
/// complete when the browser reloads. A slower future adapter simply times out
/// here; the page still shows the in-progress version after reload.
///
/// # Errors
/// Returns a database error when the version cannot be loaded.
pub async fn wait_for_terminal(
    ctx: &AppContext,
    shot_version_id: i64,
    max_wait: Duration,
) -> Result<shot_versions::Model> {
    let deadline = tokio::time::Instant::now() + max_wait;

    loop {
        let version = shot_versions::Entity::find_by_id(shot_version_id)
            .one(&ctx.db)
            .await?
            .ok_or_else(|| Error::Model(ModelError::EntityNotFound))?;

        if matches!(
            version.status.as_str(),
            shot_versions::STATUS_COMPLETED | shot_versions::STATUS_FAILED
        ) || tokio::time::Instant::now() >= deadline
        {
            return Ok(version);
        }

        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Run one render job from submit through stored outputs.
///
/// Adapter and storage failures are recorded on the version and return `Ok` so
/// the status is observable; database failures propagate to the queue.
///
/// # Errors
/// Returns an error when the database cannot load or update the job.
pub async fn process(ctx: &AppContext, shot_version_id: i64) -> Result<()> {
    let Some(version) = shot_versions::Entity::find_by_id(shot_version_id)
        .one(&ctx.db)
        .await?
    else {
        return Ok(());
    };

    if version.status == shot_versions::STATUS_COMPLETED {
        return Ok(());
    }

    let shot = version.shot(&ctx.db).await?;
    let project = shot.project(&ctx.db).await?;
    let folder = folders::Model::ensure_for_shot_version(&ctx.db, &version).await?;
    if let Some(scene_version) = version.scene_version(&ctx.db).await? {
        scene_version
            .ensure_shot_bindings(&ctx.db, &version)
            .await?;
    }
    let settings = RenderSettings::from_context(ctx)?;
    let key = adapter_key(&version, &settings);
    let Some(adapter) = adapter_for(&key) else {
        mark_failed(
            &ctx.db,
            version.id,
            format!("render adapter '{key}' is not available"),
        )
        .await?;
        return Ok(());
    };

    let config = resolve_adapter_config(&ctx.db, &project, &key).await?;
    let (workflow, bindings, assets) = match prepare_workflow(ctx, &version, &key).await {
        Ok(prepared) => prepared,
        Err(error) => {
            mark_failed(&ctx.db, version.id, error.to_string()).await?;
            return Ok(());
        }
    };
    let compiled_prompt = compile_shot_prompt(ctx, &version).await?;
    let request = RenderRequest {
        shot_version_id: version.id,
        shot_version_uid: version.uid,
        shot_code: shot.code.clone(),
        version_number: version.version_number,
        workflow_profile_key: version.workflow_profile_key.clone(),
        director_prompt: version.director_prompt.clone(),
        compiled_prompt,
        negative_prompt: version.negative_prompt.clone(),
        render_params: version.render_params_json.clone().unwrap_or_default(),
        config,
        workflow,
        bindings,
        assets,
    };

    tracing::info!(
        shot_version_id = version.id,
        adapter = key,
        "starting shot version render"
    );

    let handle = match resume_handle(&version) {
        Some(handle) => handle,
        None => match submit(ctx, &*adapter, &request, version.id).await? {
            Some(handle) => handle,
            None => return Ok(()),
        },
    };

    let deadline = handle.submitted_at
        + ChronoDuration::milliseconds(i64::try_from(settings.timeout_ms).unwrap_or(i64::MAX));

    loop {
        match adapter.poll(ctx, &request, &handle).await {
            Ok(RenderProgress::Succeeded) => break,
            Ok(RenderProgress::Failed { message }) => {
                mark_failed(&ctx.db, version.id, message).await?;
                return Ok(());
            }
            Ok(RenderProgress::Queued) => set_progress(&ctx.db, version.id, 0).await?,
            Ok(RenderProgress::Running { progress }) => {
                set_progress(&ctx.db, version.id, progress.clamp(0, 99)).await?;
            }
            Err(error) => {
                mark_failed(&ctx.db, version.id, error.to_string()).await?;
                return Ok(());
            }
        }

        if Utc::now() >= deadline {
            mark_failed(&ctx.db, version.id, "render timed out".to_string()).await?;
            return Ok(());
        }

        tokio::time::sleep(Duration::from_millis(settings.poll_interval_ms)).await;
    }

    // A retried job may have written outputs before the process stopped. Do
    // not duplicate them; a version with outputs is already complete.
    if !version.outputs(&ctx.db).await?.is_empty() {
        mark_completed(&ctx.db, version.id).await?;
        return Ok(());
    }

    let artifacts = match adapter.fetch(ctx, &request, &handle).await {
        Ok(artifacts) if !artifacts.is_empty() => artifacts,
        Ok(_) => {
            mark_failed(
                &ctx.db,
                version.id,
                "renderer returned no outputs".to_string(),
            )
            .await?;
            return Ok(());
        }
        Err(error) => {
            mark_failed(&ctx.db, version.id, error.to_string()).await?;
            return Ok(());
        }
    };

    let uploads = artifacts
        .iter()
        .map(|artifact| files::FileUpload {
            original_name: artifact.original_name.clone(),
            content_type: Some(artifact.content_type.clone()),
            bytes: artifact.bytes.clone(),
        })
        .collect::<Vec<_>>();

    let stored =
        match files::Model::create_from_uploads(&ctx.db, &ctx.storage, &project, &folder, uploads)
            .await
        {
            Ok(files) => files,
            Err(error) => {
                mark_failed(&ctx.db, version.id, error.to_string()).await?;
                return Ok(());
            }
        };

    let outputs = async {
        let txn = ctx.db.begin().await?;
        for (artifact, file) in artifacts.iter().zip(stored.iter()) {
            shot_version_outputs::ActiveModel {
                shot_version_id: ActiveValue::Set(version.id),
                media_type: ActiveValue::Set(file.kind.clone()),
                output_role: ActiveValue::Set(artifact.output_role.clone()),
                has_audio: ActiveValue::Set(artifact.has_audio),
                width: ActiveValue::Set(file.width),
                height: ActiveValue::Set(file.height),
                byte_size: ActiveValue::Set(Some(file.byte_size)),
                storage_key: ActiveValue::Set(Some(file.storage_key.clone())),
                mime_type: ActiveValue::Set(Some(file.content_type.clone())),
                file_id: ActiveValue::Set(Some(file.id)),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
        }
        txn.commit().await?;
        Ok::<(), DbErr>(())
    }
    .await;

    if let Err(error) = outputs {
        cleanup_files(&ctx.db, &ctx.storage, &stored).await;
        mark_failed(&ctx.db, version.id, error.to_string()).await?;
        return Ok(());
    }

    mark_completed(&ctx.db, version.id).await?;
    tracing::info!(
        shot_version_id = version.id,
        files = stored.len(),
        "shot version render completed"
    );
    Ok(())
}

async fn prepare_workflow(
    ctx: &AppContext,
    version: &shot_versions::Model,
    adapter_key: &str,
) -> Result<(Option<Value>, Option<WorkflowBindings>, Vec<RenderAsset>)> {
    if adapter_key != "comfyui" {
        return Ok((None, None, Vec::new()));
    }
    let Some(workflow) = version.workflow(&ctx.db).await? else {
        return Ok((None, None, Vec::new()));
    };
    let Some(api) = workflow.api_workflow_json.clone() else {
        return Err(Error::string(
            "this shot has a workflow without executable API JSON; export API JSON from ComfyUI",
        ));
    };
    if workflow.api_stale {
        return Err(Error::string(
            "this shot's API workflow is stale; export API JSON from ComfyUI and sync it",
        ));
    }
    let bindings = match workflow.bindings_json.as_ref() {
        Some(value) => WorkflowBindings::parse(value)
            .map_err(|error| Error::string(&format!("invalid workflow bindings: {error}")))?,
        None => WorkflowBindings::default(),
    };
    let errors = workflow_compiler::validate_bindings(&api, &bindings);
    if !errors.is_empty() {
        return Err(Error::string(&format!(
            "workflow bindings are broken: {}",
            errors.join("; ")
        )));
    }
    let assets = load_render_assets(ctx, version, &bindings).await?;
    for (slot_name, slot) in &bindings.slots {
        if matches!(slot.kind.as_str(), "image" | "audio")
            && !assets.iter().any(|asset| asset.slot_key == *slot_name)
        {
            return Err(Error::string(&format!(
                "workflow slot '{slot_name}' has no bound {} asset",
                slot.kind
            )));
        }
    }
    Ok((Some(api), Some(bindings), assets))
}

async fn load_render_assets(
    ctx: &AppContext,
    version: &shot_versions::Model,
    bindings: &WorkflowBindings,
) -> Result<Vec<RenderAsset>> {
    let mut assets = Vec::new();
    for binding in version.character_bindings(&ctx.db).await? {
        if let Some(slot) = bindings.slots.get(&binding.binding.slot_key) {
            if slot.kind == "image" {
                let file_id = binding.character.ref_file_id;
                if let Some(asset) =
                    load_asset(ctx, &binding.binding.slot_key, file_id, "image").await?
                {
                    assets.push(asset);
                }
            }
        }
    }
    for binding in version.image_bindings(&ctx.db).await? {
        if let Some(slot) = bindings.slots.get(&binding.binding.slot_key) {
            if slot.kind == "image" {
                if let Some(asset) = load_asset(
                    ctx,
                    &binding.binding.slot_key,
                    binding.image.file_id,
                    "image",
                )
                .await?
                {
                    assets.push(asset);
                }
            }
        }
    }
    for binding in version.audio_bindings(&ctx.db).await? {
        if let Some(slot) = bindings.slots.get(&binding.binding.slot_key) {
            if slot.kind == "audio" {
                if let Some(asset) = load_asset(
                    ctx,
                    &binding.binding.slot_key,
                    binding.track.file_id,
                    "audio",
                )
                .await?
                {
                    assets.push(asset);
                }
            }
        }
    }
    Ok(assets)
}

async fn load_asset(
    ctx: &AppContext,
    slot_key: &str,
    file_id: Option<i64>,
    expected_kind: &str,
) -> Result<Option<RenderAsset>> {
    let Some(file_id) = file_id else {
        return Ok(None);
    };
    let file = files::Entity::find_by_id(file_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::string(&format!("asset for slot '{slot_key}' is missing")))?;
    if file.kind != expected_kind {
        return Err(Error::string(&format!(
            "asset for slot '{slot_key}' is {}, expected {expected_kind}",
            file.kind
        )));
    }
    let path = Path::new(&file.storage_key);
    let bytes: Vec<u8> =
        ctx.storage.download(path).await.map_err(|error| {
            Error::string(&format!("could not read asset '{slot_key}': {error}"))
        })?;
    let prefix = slot_key.replace('.', "_");
    Ok(Some(RenderAsset {
        slot_key: slot_key.to_string(),
        filename: format!("{prefix}-{}", file.original_name),
        content_type: file.content_type,
        bytes: Bytes::from(bytes),
    }))
}

async fn compile_shot_prompt(
    ctx: &AppContext,
    version: &shot_versions::Model,
) -> Result<Option<String>> {
    let Some(scene_version) = version.scene_version(&ctx.db).await? else {
        return Ok(version.compiled_prompt.clone());
    };
    let characters = version.character_bindings(&ctx.db).await?;
    let locations = version.location_bindings(&ctx.db).await?;
    let compiled = workflow_compiler::compile_prompt(
        &scene_version.shared_prompt,
        &characters,
        &locations,
        version.director_prompt.as_deref(),
    );
    if compiled.trim().is_empty() {
        return Ok(version.compiled_prompt.clone());
    }
    if version.compiled_prompt.as_deref() != Some(compiled.as_str()) {
        let mut active = version.clone().into_active_model();
        active.compiled_prompt = ActiveValue::Set(Some(compiled.clone()));
        active.update(&ctx.db).await?;
    }
    Ok(Some(compiled))
}

fn adapter_key(version: &shot_versions::Model, settings: &RenderSettings) -> String {
    version
        .adapter_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .unwrap_or(settings.default_adapter.as_str())
        .to_string()
}

fn resume_handle(version: &shot_versions::Model) -> Option<RenderHandle> {
    if version.status != shot_versions::STATUS_RENDERING {
        return None;
    }
    let external_job_id = version.external_job_id.clone()?;
    let submitted_at = version.started_at?;
    Some(RenderHandle {
        external_job_id,
        submitted_at: submitted_at.with_timezone(&Utc),
    })
}

async fn submit(
    ctx: &AppContext,
    adapter: &dyn crate::render::adapter::RenderAdapter,
    request: &RenderRequest,
    shot_version_id: i64,
) -> Result<Option<RenderHandle>> {
    let mut active = shot_versions::Entity::find_by_id(shot_version_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::Model(ModelError::EntityNotFound))?
        .into_active_model();
    active.status = ActiveValue::Set(shot_versions::STATUS_RENDERING.to_string());
    active.progress = ActiveValue::Set(0);
    active.external_job_id = ActiveValue::Set(None);
    active.error_message = ActiveValue::Set(None);
    active.completed_at = ActiveValue::Set(None);
    active.started_at = ActiveValue::Set(None);
    active.update(&ctx.db).await?;

    match adapter.submit(ctx, request).await {
        Ok(handle) => {
            let mut active = shot_versions::Entity::find_by_id(shot_version_id)
                .one(&ctx.db)
                .await?
                .ok_or_else(|| Error::Model(ModelError::EntityNotFound))?
                .into_active_model();
            active.external_job_id = ActiveValue::Set(Some(handle.external_job_id.clone()));
            active.started_at = ActiveValue::Set(Some(handle.submitted_at.into()));
            active.update(&ctx.db).await?;
            Ok(Some(handle))
        }
        Err(error) => {
            mark_failed(&ctx.db, shot_version_id, error.to_string()).await?;
            Ok(None)
        }
    }
}

async fn resolve_adapter_config(
    db: &DatabaseConnection,
    project: &projects::Model,
    adapter_key: &str,
) -> ModelResult<RenderAdapterConfig> {
    let rows = render_adapter_configs::Entity::find()
        .filter(render_adapter_configs::Column::AdapterKey.eq(adapter_key))
        .filter(render_adapter_configs::Column::Enabled.eq(true))
        .all(db)
        .await?;

    let chosen = rows.into_iter().min_by_key(|row| {
        if row.project_id == Some(project.id) {
            0
        } else if row.project_id.is_none() {
            1
        } else {
            2
        }
    });

    Ok(chosen
        .map(|row| RenderAdapterConfig {
            endpoint_url: row.endpoint_url,
            config_json: row.config_json,
        })
        .unwrap_or_default())
}

async fn set_progress(db: &DatabaseConnection, shot_version_id: i64, progress: i64) -> Result<()> {
    shot_versions::Entity::update_many()
        .col_expr(
            shot_versions::Column::Progress,
            Expr::value(progress.clamp(0, 99)),
        )
        .filter(shot_versions::Column::Id.eq(shot_version_id))
        .filter(shot_versions::Column::Status.eq(shot_versions::STATUS_RENDERING))
        .exec(db)
        .await?;
    Ok(())
}

async fn mark_completed(db: &DatabaseConnection, shot_version_id: i64) -> Result<()> {
    let Some(version) = shot_versions::Entity::find_by_id(shot_version_id)
        .one(db)
        .await?
    else {
        return Ok(());
    };
    let mut active = version.into_active_model();
    active.status = ActiveValue::Set(shot_versions::STATUS_COMPLETED.to_string());
    active.progress = ActiveValue::Set(100);
    active.error_message = ActiveValue::Set(None);
    active.completed_at = ActiveValue::Set(Some(Utc::now().into()));
    active.update(db).await?;
    Ok(())
}

async fn mark_failed(db: &DatabaseConnection, shot_version_id: i64, message: String) -> Result<()> {
    let Some(version) = shot_versions::Entity::find_by_id(shot_version_id)
        .one(db)
        .await?
    else {
        return Ok(());
    };
    if version.status == shot_versions::STATUS_COMPLETED {
        return Ok(());
    }
    let mut active = version.into_active_model();
    active.status = ActiveValue::Set(shot_versions::STATUS_FAILED.to_string());
    active.error_message = ActiveValue::Set(Some(message.clone()));
    active.completed_at = ActiveValue::Set(Some(Utc::now().into()));
    active.update(db).await?;
    tracing::warn!(
        shot_version_id,
        error = message,
        "shot version render failed"
    );
    Ok(())
}

async fn cleanup_files(db: &DatabaseConnection, storage: &Storage, files: &[files::Model]) {
    for file in files {
        let _ = storage.delete(Path::new(&file.storage_key)).await;
        let _ = file.clone().into_active_model().delete(db).await;
    }
}
