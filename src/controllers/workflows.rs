use axum::body::Body;
use axum::http::header;
use loco_rs::prelude::*;
use serde::Deserialize;
use serde_json::Value;

use crate::controllers::errors::model_error_response;
use crate::dtos::workflows::{
    WorkflowEnvelope, WorkflowMutationResponse, WorkflowSeedParams, WorkflowSummary,
    WorkflowSyncParams,
};
use crate::models::{projects, shot_version_workflows, shot_versions, shots};
use crate::render::workflow_compiler::{self, SlotBinding, WorkflowBindings};

#[derive(Debug, Deserialize)]
struct ExportQuery {
    format: Option<String>,
}

#[debug_handler]
async fn show(
    Format(respond_to): Format,
    Path((project_uid, shot_uid, version_uid)): Path<(Uuid, Uuid, Uuid)>,
    ViewEngine(v): ViewEngine<TeraView>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let (project, shot, version) = match resolve(&ctx, project_uid, shot_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    if matches!(&respond_to, RespondTo::Json) {
        let workflow = match version.workflow(&ctx.db).await? {
            Some(workflow) => Some(workflow_summary(&ctx, &version, &workflow).await?),
            None => None,
        };
        return format::json(WorkflowEnvelope { workflow });
    }
    let base = format!(
        "/projects/{}/shots/{}/versions/{}/workflow",
        project.uid, shot.uid, version.uid
    );
    format::render().view(
        &v,
        "workflows/show.html",
        data!({
            "locale": "en-US",
            "active_nav": "projects",
            "project_url": format!("/projects/{}", project.uid),
            "json_url": base,
            "export_url": format!("{base}/export"),
            "sync_url": format!("{base}/sync"),
            "seed_url": format!("{base}/seed"),
            "promote_url": format!("{base}/promote"),
        }),
    )
}

#[debug_handler]
async fn export(
    Path((project_uid, shot_uid, version_uid)): Path<(Uuid, Uuid, Uuid)>,
    Query(query): Query<ExportQuery>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let (_project, shot, version) = match resolve(&ctx, project_uid, shot_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    let Some(workflow) = version.workflow(&ctx.db).await? else {
        return model_error_response(crate::models::field_error("workflow", "missing"));
    };
    let format = query.format.as_deref().unwrap_or("ui");
    let (value, suffix) = match format {
        "ui" => match workflow.ui_workflow_json {
            Some(value) => (value, "ui"),
            None => {
                return model_error_response(crate::models::field_error("workflow", "missing_ui"));
            }
        },
        "api" => match workflow.api_workflow_json {
            Some(value) => (value, "api"),
            None => {
                return model_error_response(crate::models::field_error("workflow", "missing_api"));
            }
        },
        _ => return model_error_response(crate::models::field_error("format", "invalid")),
    };
    let bytes = serde_json::to_vec_pretty(&value)
        .map_err(|error| Error::string(&format!("invalid workflow JSON: {error}")))?;
    let filename = format!(
        "{}_v{}_workflow_{suffix}.json",
        safe_name(&shot.code),
        version.version_number
    );
    Ok(format::render()
        .header(header::CONTENT_TYPE, "application/json")
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{filename}\""),
        )
        .response()
        .body(Body::from(bytes))?)
}

#[debug_handler]
async fn sync(
    Path((project_uid, shot_uid, version_uid)): Path<(Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Json(params): Json<WorkflowSyncParams>,
) -> Result<Response> {
    let (_project, _shot, version) = match resolve(&ctx, project_uid, shot_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    if let Err(error) = ensure_editable(&version) {
        return model_error_response(error);
    }

    let ui = params.ui_workflow_json;
    let api = params.api_workflow_json;
    if ui.is_none() && api.is_none() {
        return model_error_response(crate::models::field_error("workflow", "required"));
    }
    if let Some(ui) = &ui {
        if !workflow_compiler::is_ui_workflow(ui) {
            return model_error_response(crate::models::field_error(
                "ui_workflow_json",
                "invalid_ui_workflow",
            ));
        }
    }
    if let Some(api) = &api {
        if !workflow_compiler::is_api_workflow(api) {
            return model_error_response(crate::models::field_error(
                "api_workflow_json",
                "invalid_api_workflow",
            ));
        }
    }

    let workflow =
        shot_version_workflows::Model::ensure_for_shot_version(&ctx.db, &version).await?;
    let bindings = match params
        .bindings_json
        .as_ref()
        .or(workflow.bindings_json.as_ref())
    {
        Some(value) => match WorkflowBindings::parse(value) {
            Ok(bindings) => bindings,
            Err(error) => {
                return model_error_response(crate::models::field_error_with_message(
                    "bindings_json",
                    "invalid_bindings",
                    &error,
                ));
            }
        },
        None => WorkflowBindings::default(),
    };
    if let Some(api) = &api {
        let errors = workflow_compiler::validate_bindings(api, &bindings);
        if !errors.is_empty() {
            return model_error_response(crate::models::field_error_with_message(
                "bindings_json",
                "broken_bindings",
                &errors.join("; "),
            ));
        }
    }

    let workflow = match (ui, api) {
        (Some(ui), Some(api)) => workflow.save_both(&ctx.db, ui, api).await?,
        (Some(ui), None) => workflow.save_ui(&ctx.db, ui).await?,
        (None, Some(api)) => workflow.save_api(&ctx.db, api).await?,
        (None, None) => unreachable!("at least one workflow was provided"),
    };
    let workflow = if let Some(bindings) = params.bindings_json {
        workflow.save_bindings(&ctx.db, bindings).await?
    } else {
        workflow
    };

    if version.status == shot_versions::STATUS_FAILED {
        let mut active = version.clone().into_active_model();
        active.status = ActiveValue::Set(shot_versions::STATUS_PENDING.to_string());
        active.progress = ActiveValue::Set(0);
        active.error_message = ActiveValue::Set(None);
        active.external_job_id = ActiveValue::Set(None);
        active.started_at = ActiveValue::Set(None);
        active.completed_at = ActiveValue::Set(None);
        active.update(&ctx.db).await?;
    }

    let workflow = workflow_summary(&ctx, &version, &workflow).await?;
    format::render().status(200).json(WorkflowMutationResponse {
        message: "workflow-toast-synced".to_string(),
        workflow,
    })
}

#[debug_handler]
async fn seed(
    Path((project_uid, shot_uid, version_uid)): Path<(Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Json(params): Json<WorkflowSeedParams>,
) -> Result<Response> {
    let (_project, _shot, version) = match resolve(&ctx, project_uid, shot_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    if let Err(error) = ensure_editable(&version) {
        return model_error_response(error);
    }

    if let Some(scene_version) = version.scene_version(&ctx.db).await? {
        scene_version
            .ensure_shot_bindings(&ctx.db, &version)
            .await?;
    }

    let (api, ui, bindings, adapter_key, origin) = match params.source.as_str() {
        "bundled" => {
            let api = match crate::render::comfyui_bundled_workflow() {
                Ok(value) => value,
                Err(error) => return Err(error),
            };
            let bindings = match bundled_bindings(&version, &ctx).await {
                Ok(bindings) => bindings,
                Err(error) => return model_error_response(error),
            };
            (
                Some(api),
                None,
                Some(bindings),
                Some("comfyui".to_string()),
                "bundled",
            )
        }
        "scene" => {
            let Some(scene_version) = version.scene_version(&ctx.db).await? else {
                return model_error_response(crate::models::field_error(
                    "workflow",
                    "scene_version_missing",
                ));
            };
            if scene_version.default_api_workflow_json.is_none()
                && scene_version.default_ui_workflow_json.is_none()
            {
                return model_error_response(crate::models::field_error(
                    "workflow",
                    "scene_template_missing",
                ));
            }
            (
                scene_version.default_api_workflow_json,
                scene_version.default_ui_workflow_json,
                scene_version.default_bindings_json,
                scene_version.default_adapter_key,
                "scene",
            )
        }
        _ => return model_error_response(crate::models::field_error("source", "invalid")),
    };

    let workflow =
        shot_version_workflows::Model::ensure_for_shot_version(&ctx.db, &version).await?;
    if let Some(adapter_key) = &adapter_key {
        if version.adapter_key.as_deref() != Some(adapter_key.as_str()) {
            let mut active = version.clone().into_active_model();
            active.adapter_key = ActiveValue::Set(Some(adapter_key.clone()));
            active.update(&ctx.db).await?;
        }
    }
    let workflow = workflow
        .store_template(&ctx.db, adapter_key, origin, ui, api, bindings)
        .await?;

    let workflow = workflow_summary(&ctx, &version, &workflow).await?;
    format::render().status(200).json(WorkflowMutationResponse {
        message: "workflow-toast-seeded".to_string(),
        workflow,
    })
}

#[debug_handler]
async fn promote(
    Path((project_uid, shot_uid, version_uid)): Path<(Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let (_project, _shot, version) = match resolve(&ctx, project_uid, shot_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    let Some(workflow) = version.workflow(&ctx.db).await? else {
        return model_error_response(crate::models::field_error("workflow", "missing"));
    };
    let Some(scene_version) = version.scene_version(&ctx.db).await? else {
        return model_error_response(crate::models::field_error(
            "workflow",
            "scene_version_missing",
        ));
    };
    let params = crate::models::scene_versions::SceneVersionParams {
        title: None,
        shared_prompt: None,
        default_adapter_key: workflow
            .adapter_key
            .clone()
            .or_else(|| version.adapter_key.clone()),
        default_workflow_profile_key: version.workflow_profile_key.clone(),
        default_ui_workflow_json: workflow.ui_workflow_json.clone(),
        default_api_workflow_json: workflow.api_workflow_json.clone(),
        default_bindings_json: workflow.bindings_json.clone(),
    };
    scene_version.update_template(&ctx.db, &params).await?;
    let workflow = workflow_summary(&ctx, &version, &workflow).await?;
    format::render().status(200).json(WorkflowMutationResponse {
        message: "workflow-toast-promoted".to_string(),
        workflow,
    })
}

async fn workflow_summary(
    ctx: &AppContext,
    version: &shot_versions::Model,
    workflow: &shot_version_workflows::Model,
) -> Result<WorkflowSummary> {
    let scene_version = version.scene_version(&ctx.db).await?;
    Ok(WorkflowSummary::from_model(
        workflow,
        scene_version.map(|version| version.uid.to_string()),
    ))
}

async fn bundled_bindings(version: &shot_versions::Model, ctx: &AppContext) -> ModelResult<Value> {
    let mut bindings = WorkflowBindings::default();
    bindings.slots.insert(
        "prompt".to_string(),
        SlotBinding {
            node: crate::render::comfyui_bundled_prompt_node().to_string(),
            class_type: None,
            input: "prompt".to_string(),
            kind: "prompt".to_string(),
            managed: true,
        },
    );
    bindings.slots.insert(
        "seed".to_string(),
        SlotBinding {
            node: crate::render::comfyui_bundled_prompt_node().to_string(),
            class_type: None,
            input: "seed".to_string(),
            kind: "seed".to_string(),
            managed: true,
        },
    );
    let image_nodes = crate::render::comfyui_bundled_image_nodes();
    let characters = version.character_bindings(&ctx.db).await?;
    if characters.len() != image_nodes.len() {
        return Err(crate::models::field_error(
            "workflow",
            "bundled_requires_two_characters",
        ));
    }
    for (index, binding) in characters.iter().enumerate() {
        let Some(node) = image_nodes.get(index) else {
            break;
        };
        bindings.slots.insert(
            binding.binding.slot_key.clone(),
            SlotBinding {
                node: (*node).to_string(),
                class_type: Some("LoadImage".to_string()),
                input: "image".to_string(),
                kind: "image".to_string(),
                managed: true,
            },
        );
    }
    serde_json::to_value(bindings)
        .map_err(|error| ModelError::msg(&format!("invalid bindings JSON: {error}")))
}

fn ensure_editable(version: &shot_versions::Model) -> ModelResult<()> {
    match version.status.as_str() {
        shot_versions::STATUS_QUEUED | shot_versions::STATUS_RENDERING => {
            Err(crate::models::field_error("workflow", "render_in_progress"))
        }
        shot_versions::STATUS_COMPLETED => Err(crate::models::field_error("workflow", "completed")),
        _ => Ok(()),
    }
}

async fn resolve(
    ctx: &AppContext,
    project_uid: Uuid,
    shot_uid: Uuid,
    version_uid: Uuid,
) -> ModelResult<(projects::Model, shots::Model, shot_versions::Model)> {
    let project = projects::Model::find_by_uid(&ctx.db, project_uid).await?;
    let shot = shots::Model::find_in_project(&ctx.db, project.id, shot_uid).await?;
    let version = shot_versions::Model::find_in_shot(&ctx.db, shot.id, version_uid).await?;
    Ok((project, shot, version))
}

fn safe_name(raw: &str) -> String {
    let name: String = raw
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect();
    if name.is_empty() {
        "shot".to_string()
    } else {
        name
    }
}

pub fn routes() -> Routes {
    Routes::new()
        .add(
            "/projects/{project_uid}/shots/{shot_uid}/versions/{version_uid}/workflow",
            get(show),
        )
        .add(
            "/projects/{project_uid}/shots/{shot_uid}/versions/{version_uid}/workflow/export",
            get(export),
        )
        .add(
            "/projects/{project_uid}/shots/{shot_uid}/versions/{version_uid}/workflow/sync",
            post(sync),
        )
        .add(
            "/projects/{project_uid}/shots/{shot_uid}/versions/{version_uid}/workflow/seed",
            post(seed),
        )
        .add(
            "/projects/{project_uid}/shots/{shot_uid}/versions/{version_uid}/workflow/promote",
            post(promote),
        )
}
