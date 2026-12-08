use loco_rs::prelude::*;

use crate::controllers::errors::model_error_response;
use crate::dtos::files::FileSummary;
use crate::dtos::scene_versions::{
    PoolAudioTrackParams, PoolAudioTrackSummary, PoolCharacterParams, PoolCharacterSummary,
    PoolImageParams, PoolImageSummary, PoolLocationParams, PoolLocationSummary, PoolMemberUpdate,
    SceneVersionEnvelope, SceneVersionMutationResponse, SceneVersionParams, SceneVersionSummary,
    SpawnShotVersionsParams, SpawnShotVersionsResponse,
};
use crate::models::{
    audio_tracks, characters, images, locations, projects, scene_version_audio_tracks,
    scene_version_characters, scene_version_images, scene_version_locations, scene_versions,
    scenes, shot_version_audio_tracks, shot_version_characters, shot_version_images,
    shot_version_locations, shot_versions, shots,
};

#[debug_handler]
async fn show(
    Format(respond_to): Format,
    Path((project_uid, scene_uid, version_uid)): Path<(Uuid, Uuid, Uuid)>,
    ViewEngine(v): ViewEngine<TeraView>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let (scene, version) = match resolve(&ctx, project_uid, scene_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    if matches!(&respond_to, RespondTo::Json) {
        return match summary(&ctx, &scene, &version).await {
            Ok(scene_version) => format::json(SceneVersionEnvelope { scene_version }),
            Err(error) => Err(error.into()),
        };
    }
    let project_uid = scene.project_id;
    let project = projects::Entity::find_by_id(project_uid)
        .one(&ctx.db)
        .await?
        .ok_or(ModelError::EntityNotFound)?;
    let base = format!(
        "/projects/{}/scenes/{}/versions/{}",
        project.uid, scene.uid, version.uid
    );
    format::render().view(
        &v,
        "scene_versions/show.html",
        data!({
            "locale": "en-US",
            "active_nav": "projects",
            "project_url": format!("/projects/{}", project.uid),
            "json_url": format!("{base}.json"),
            "library_url": format!("/projects/{}/library.json", project.uid),
            "characters_url": format!("{base}/characters"),
            "locations_url": format!("{base}/locations"),
            "images_url": format!("{base}/images"),
            "audio_tracks_url": format!("{base}/audio_tracks"),
            "spawn_url": format!("{base}/spawn"),
            "create_url": format!("/projects/{}/scenes/{}/versions", project.uid, scene.uid),
        }),
    )
}

#[debug_handler]
async fn create(
    Path((project_uid, scene_uid)): Path<(Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Json(params): Json<SceneVersionParams>,
) -> Result<Response> {
    let (project, scene) = match resolve_scene(&ctx, project_uid, scene_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    let params = scene_versions::SceneVersionParams {
        title: params.title,
        shared_prompt: params.shared_prompt,
        default_adapter_key: params.default_adapter_key,
        default_workflow_profile_key: params.default_workflow_profile_key,
        default_ui_workflow_json: None,
        default_api_workflow_json: None,
        default_bindings_json: None,
    };
    let _ = project;
    match scene_versions::Model::create_next(&ctx.db, &scene, &params).await {
        Ok(version) => match summary(&ctx, &scene, &version).await {
            Ok(scene_version) => format::render()
                .status(201)
                .json(SceneVersionMutationResponse {
                    message: "scene-version-toast-created".to_string(),
                    scene_version,
                }),
            Err(error) => Err(error.into()),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn update(
    Path((project_uid, scene_uid, version_uid)): Path<(Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Json(params): Json<SceneVersionParams>,
) -> Result<Response> {
    let (scene, version) = match resolve(&ctx, project_uid, scene_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    let params = scene_versions::SceneVersionParams {
        title: params.title,
        shared_prompt: params.shared_prompt,
        default_adapter_key: params.default_adapter_key,
        default_workflow_profile_key: params.default_workflow_profile_key,
        default_ui_workflow_json: None,
        default_api_workflow_json: None,
        default_bindings_json: None,
    };
    match version.update_template(&ctx.db, &params).await {
        Ok(version) => match summary(&ctx, &scene, &version).await {
            Ok(scene_version) => format::json(SceneVersionMutationResponse {
                message: "scene-version-toast-updated".to_string(),
                scene_version,
            }),
            Err(error) => Err(error.into()),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn add_character(
    Path((project_uid, scene_uid, version_uid)): Path<(Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Json(params): Json<PoolCharacterParams>,
) -> Result<Response> {
    let (scene, version) = match resolve(&ctx, project_uid, scene_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    let character_uid = match Uuid::parse_str(&params.character_uid) {
        Ok(uid) => uid,
        Err(_) => {
            return model_error_response(crate::models::field_error("character_uid", "invalid"))
        }
    };
    let character =
        match characters::Model::find_in_project(&ctx.db, scene.project_id, character_uid).await {
            Ok(character) => character,
            Err(error) => return model_error_response(error),
        };
    match scene_version_characters::Model::add(
        &ctx.db,
        &version,
        &character,
        params.alias.as_deref(),
        params.prompt_override,
        params.sort_order,
    )
    .await
    {
        Ok(_) => match summary(&ctx, &scene, &version).await {
            Ok(scene_version) => format::json(SceneVersionMutationResponse {
                message: "scene-version-toast-character-added".to_string(),
                scene_version,
            }),
            Err(error) => Err(error.into()),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn update_character(
    Path((project_uid, scene_uid, version_uid, character_uid)): Path<(Uuid, Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Json(params): Json<PoolMemberUpdate>,
) -> Result<Response> {
    let (scene, version) = match resolve(&ctx, project_uid, scene_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    let pool = match pool_character_row(&ctx, &version, scene.project_id, character_uid).await {
        Ok(pool) => pool,
        Err(error) => return model_error_response(error),
    };
    match pool
        .update_member(
            &ctx.db,
            params.alias.as_deref(),
            params.prompt_override,
            params.sort_order,
        )
        .await
    {
        Ok(_) => match summary(&ctx, &scene, &version).await {
            Ok(scene_version) => format::json(SceneVersionMutationResponse {
                message: "scene-version-toast-character-updated".to_string(),
                scene_version,
            }),
            Err(error) => Err(error.into()),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn remove_character(
    Path((project_uid, scene_uid, version_uid, character_uid)): Path<(Uuid, Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let (scene, version) = match resolve(&ctx, project_uid, scene_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    let pool = match pool_character_row(&ctx, &version, scene.project_id, character_uid).await {
        Ok(pool) => pool,
        Err(error) => return model_error_response(error),
    };
    match pool.remove(&ctx.db).await {
        Ok(()) => match summary(&ctx, &scene, &version).await {
            Ok(scene_version) => format::json(SceneVersionMutationResponse {
                message: "scene-version-toast-character-removed".to_string(),
                scene_version,
            }),
            Err(error) => Err(error.into()),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn add_location(
    Path((project_uid, scene_uid, version_uid)): Path<(Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Json(params): Json<PoolLocationParams>,
) -> Result<Response> {
    let (scene, version) = match resolve(&ctx, project_uid, scene_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    let location_uid = match Uuid::parse_str(&params.location_uid) {
        Ok(uid) => uid,
        Err(_) => {
            return model_error_response(crate::models::field_error("location_uid", "invalid"))
        }
    };
    let location =
        match locations::Model::find_in_project(&ctx.db, scene.project_id, location_uid).await {
            Ok(location) => location,
            Err(error) => return model_error_response(error),
        };
    match scene_version_locations::Model::add(
        &ctx.db,
        &version,
        &location,
        params.prompt_override,
        params.is_primary.unwrap_or(true),
        params.sort_order,
    )
    .await
    {
        Ok(_) => match summary(&ctx, &scene, &version).await {
            Ok(scene_version) => format::json(SceneVersionMutationResponse {
                message: "scene-version-toast-location-added".to_string(),
                scene_version,
            }),
            Err(error) => Err(error.into()),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn update_location(
    Path((project_uid, scene_uid, version_uid, location_uid)): Path<(Uuid, Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Json(params): Json<PoolMemberUpdate>,
) -> Result<Response> {
    let (scene, version) = match resolve(&ctx, project_uid, scene_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    let pool = match pool_location_row(&ctx, &version, scene.project_id, location_uid).await {
        Ok(pool) => pool,
        Err(error) => return model_error_response(error),
    };
    match pool
        .update_member(
            &ctx.db,
            params.prompt_override,
            params.is_primary,
            params.sort_order,
        )
        .await
    {
        Ok(_) => match summary(&ctx, &scene, &version).await {
            Ok(scene_version) => format::json(SceneVersionMutationResponse {
                message: "scene-version-toast-location-updated".to_string(),
                scene_version,
            }),
            Err(error) => Err(error.into()),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn remove_location(
    Path((project_uid, scene_uid, version_uid, location_uid)): Path<(Uuid, Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let (scene, version) = match resolve(&ctx, project_uid, scene_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    let pool = match pool_location_row(&ctx, &version, scene.project_id, location_uid).await {
        Ok(pool) => pool,
        Err(error) => return model_error_response(error),
    };
    match pool.remove(&ctx.db).await {
        Ok(()) => match summary(&ctx, &scene, &version).await {
            Ok(scene_version) => format::json(SceneVersionMutationResponse {
                message: "scene-version-toast-location-removed".to_string(),
                scene_version,
            }),
            Err(error) => Err(error.into()),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn add_image(
    Path((project_uid, scene_uid, version_uid)): Path<(Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Json(params): Json<PoolImageParams>,
) -> Result<Response> {
    let (scene, version) = match resolve(&ctx, project_uid, scene_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    let image_uid = match Uuid::parse_str(&params.image_uid) {
        Ok(uid) => uid,
        Err(_) => return model_error_response(crate::models::field_error("image_uid", "invalid")),
    };
    let image = match images::Model::find_in_project(&ctx.db, scene.project_id, image_uid).await {
        Ok(image) => image,
        Err(error) => return model_error_response(error),
    };
    match scene_version_images::Model::add(
        &ctx.db,
        &version,
        &image,
        params.role_label,
        params.sort_order,
    )
    .await
    {
        Ok(_) => match summary(&ctx, &scene, &version).await {
            Ok(scene_version) => format::json(SceneVersionMutationResponse {
                message: "scene-version-toast-image-added".to_string(),
                scene_version,
            }),
            Err(error) => Err(error.into()),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn update_image(
    Path((project_uid, scene_uid, version_uid, image_uid)): Path<(Uuid, Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Json(params): Json<PoolMemberUpdate>,
) -> Result<Response> {
    let (scene, version) = match resolve(&ctx, project_uid, scene_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    let pool = match pool_image_row(&ctx, &version, scene.project_id, image_uid).await {
        Ok(pool) => pool,
        Err(error) => return model_error_response(error),
    };
    match pool
        .update_member(&ctx.db, params.role_label, params.sort_order)
        .await
    {
        Ok(_) => match summary(&ctx, &scene, &version).await {
            Ok(scene_version) => format::json(SceneVersionMutationResponse {
                message: "scene-version-toast-image-updated".to_string(),
                scene_version,
            }),
            Err(error) => Err(error.into()),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn remove_image(
    Path((project_uid, scene_uid, version_uid, image_uid)): Path<(Uuid, Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let (scene, version) = match resolve(&ctx, project_uid, scene_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    let pool = match pool_image_row(&ctx, &version, scene.project_id, image_uid).await {
        Ok(pool) => pool,
        Err(error) => return model_error_response(error),
    };
    match pool.remove(&ctx.db).await {
        Ok(()) => match summary(&ctx, &scene, &version).await {
            Ok(scene_version) => format::json(SceneVersionMutationResponse {
                message: "scene-version-toast-image-removed".to_string(),
                scene_version,
            }),
            Err(error) => Err(error.into()),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn add_audio_track(
    Path((project_uid, scene_uid, version_uid)): Path<(Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Json(params): Json<PoolAudioTrackParams>,
) -> Result<Response> {
    let (scene, version) = match resolve(&ctx, project_uid, scene_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    let track_uid = match Uuid::parse_str(&params.audio_track_uid) {
        Ok(uid) => uid,
        Err(_) => {
            return model_error_response(crate::models::field_error("audio_track_uid", "invalid"))
        }
    };
    let track =
        match audio_tracks::Model::find_in_project(&ctx.db, scene.project_id, track_uid).await {
            Ok(track) => track,
            Err(error) => return model_error_response(error),
        };
    match scene_version_audio_tracks::Model::add(
        &ctx.db,
        &version,
        &track,
        params.role_label,
        params.sort_order,
    )
    .await
    {
        Ok(_) => match summary(&ctx, &scene, &version).await {
            Ok(scene_version) => format::json(SceneVersionMutationResponse {
                message: "scene-version-toast-audio-added".to_string(),
                scene_version,
            }),
            Err(error) => Err(error.into()),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn update_audio_track(
    Path((project_uid, scene_uid, version_uid, track_uid)): Path<(Uuid, Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Json(params): Json<PoolMemberUpdate>,
) -> Result<Response> {
    let (scene, version) = match resolve(&ctx, project_uid, scene_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    let pool = match pool_audio_row(&ctx, &version, scene.project_id, track_uid).await {
        Ok(pool) => pool,
        Err(error) => return model_error_response(error),
    };
    match pool
        .update_member(&ctx.db, params.role_label, params.sort_order)
        .await
    {
        Ok(_) => match summary(&ctx, &scene, &version).await {
            Ok(scene_version) => format::json(SceneVersionMutationResponse {
                message: "scene-version-toast-audio-updated".to_string(),
                scene_version,
            }),
            Err(error) => Err(error.into()),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn remove_audio_track(
    Path((project_uid, scene_uid, version_uid, track_uid)): Path<(Uuid, Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let (scene, version) = match resolve(&ctx, project_uid, scene_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };
    let pool = match pool_audio_row(&ctx, &version, scene.project_id, track_uid).await {
        Ok(pool) => pool,
        Err(error) => return model_error_response(error),
    };
    match pool.remove(&ctx.db).await {
        Ok(()) => match summary(&ctx, &scene, &version).await {
            Ok(scene_version) => format::json(SceneVersionMutationResponse {
                message: "scene-version-toast-audio-removed".to_string(),
                scene_version,
            }),
            Err(error) => Err(error.into()),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn spawn_shot_versions(
    Path((project_uid, scene_uid, version_uid)): Path<(Uuid, Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Json(params): Json<SpawnShotVersionsParams>,
) -> Result<Response> {
    let (scene, scene_version) = match resolve(&ctx, project_uid, scene_uid, version_uid).await {
        Ok(found) => found,
        Err(error) => return model_error_response(error),
    };

    let selected = match params.shot_uids {
        Some(values) => {
            let mut selected = Vec::with_capacity(values.len());
            for value in values {
                let Ok(uid) = Uuid::parse_str(&value) else {
                    return model_error_response(crate::models::field_error(
                        "shot_uids",
                        "invalid",
                    ));
                };
                match shots::Model::find_in_project(&ctx.db, scene.project_id, uid).await {
                    Ok(shot) if shot.scene_id == Some(scene.id) => selected.push(shot),
                    Ok(_) => {
                        return model_error_response(crate::models::field_error(
                            "shot_uids",
                            "not_in_scene",
                        ));
                    }
                    Err(error) => return model_error_response(error),
                }
            }
            selected
        }
        None => scene.shots(&ctx.db).await?,
    };

    let defaults = crate::render::RenderSettings::from_context(&ctx)
        .map_err(|error| ModelError::msg(&error.to_string()))?
        .new_version_defaults();
    let mut created = Vec::new();
    let mut skipped = Vec::new();
    for shot in selected {
        let latest = shot
            .versions(&ctx.db)
            .await?
            .into_iter()
            .max_by_key(|version| version.version_number);
        if latest.as_ref().is_some_and(|version| {
            matches!(
                version.status.as_str(),
                shot_versions::STATUS_QUEUED | shot_versions::STATUS_RENDERING
            )
        }) {
            skipped.push(shot.uid.to_string());
            continue;
        }
        let version = match shot
            .create_next_version_with_defaults(&ctx.db, &defaults)
            .await
        {
            Ok(version) => version,
            Err(error) => return model_error_response(error),
        };
        let mut active = version.clone().into_active_model();
        active.scene_version_id = ActiveValue::Set(Some(scene_version.id));
        let version = active.update(&ctx.db).await?;
        bind_shot_from_pool(&ctx, &version, &scene_version).await?;
        let _ = shot
            .clone()
            .into_active_model()
            .activate_version(&ctx.db, &version)
            .await?;
        created.push(version.uid.to_string());
    }

    format::json(SpawnShotVersionsResponse {
        message: "scene-version-toast-spawned".to_string(),
        created,
        skipped,
    })
}

async fn bind_shot_from_pool(
    ctx: &AppContext,
    shot_version: &shot_versions::Model,
    scene_version: &scene_versions::Model,
) -> Result<()> {
    for (pool, _character) in scene_version.character_pool(&ctx.db).await? {
        shot_version_characters::Model::add(&ctx.db, shot_version, &pool, None, None, None).await?;
    }
    for (pool, _location) in scene_version.location_pool(&ctx.db).await? {
        shot_version_locations::Model::add(&ctx.db, shot_version, &pool, None, None, None).await?;
    }
    for (pool, _image) in scene_version.image_pool(&ctx.db).await? {
        shot_version_images::Model::add(&ctx.db, shot_version, &pool, None, None).await?;
    }
    for (pool, _track) in scene_version.audio_pool(&ctx.db).await? {
        shot_version_audio_tracks::Model::add(&ctx.db, shot_version, &pool, None, None).await?;
    }
    Ok(())
}

async fn summary(
    ctx: &AppContext,
    scene: &scenes::Model,
    version: &scene_versions::Model,
) -> ModelResult<SceneVersionSummary> {
    let mut characters = Vec::new();
    for (pool, character) in version.character_pool(&ctx.db).await? {
        let ref_file = character.ref_file(&ctx.db).await?;
        characters.push(PoolCharacterSummary {
            character_uid: character.uid.to_string(),
            name: character.name,
            slug: character.slug,
            alias: pool.alias,
            prompt_override: pool.prompt_override,
            sort_order: pool.sort_order,
            ref_file: ref_file.as_ref().map(FileSummary::from),
        });
    }
    let mut locations = Vec::new();
    for (pool, location) in version.location_pool(&ctx.db).await? {
        let ref_file = location.ref_file(&ctx.db).await?;
        locations.push(PoolLocationSummary {
            location_uid: location.uid.to_string(),
            name: location.name,
            slug: location.slug,
            prompt_override: pool.prompt_override,
            is_primary: pool.is_primary,
            sort_order: pool.sort_order,
            ref_file: ref_file.as_ref().map(FileSummary::from),
        });
    }
    let mut images = Vec::new();
    for (pool, image) in version.image_pool(&ctx.db).await? {
        let file = image.file(&ctx.db).await?;
        images.push(PoolImageSummary {
            image_uid: image.uid.to_string(),
            name: image.name,
            role_label: pool.role_label,
            sort_order: pool.sort_order,
            file: file.as_ref().map(FileSummary::from),
        });
    }
    let mut audio_tracks = Vec::new();
    for (pool, track) in version.audio_pool(&ctx.db).await? {
        let file = track.file(&ctx.db).await?;
        audio_tracks.push(PoolAudioTrackSummary {
            audio_track_uid: track.uid.to_string(),
            name: track.name,
            role_label: pool.role_label,
            sort_order: pool.sort_order,
            file: file.as_ref().map(FileSummary::from),
        });
    }
    Ok(SceneVersionSummary {
        uid: version.uid.to_string(),
        scene_uid: scene.uid.to_string(),
        version_number: version.version_number,
        title: version.title.clone(),
        shared_prompt: version.shared_prompt.clone(),
        default_adapter_key: version.default_adapter_key.clone(),
        default_workflow_profile_key: version.default_workflow_profile_key.clone(),
        has_ui_workflow: version.default_ui_workflow_json.is_some(),
        has_api_workflow: version.default_api_workflow_json.is_some(),
        characters,
        locations,
        images,
        audio_tracks,
    })
}

async fn resolve(
    ctx: &AppContext,
    project_uid: Uuid,
    scene_uid: Uuid,
    version_uid: Uuid,
) -> ModelResult<(scenes::Model, scene_versions::Model)> {
    let (project, scene) = resolve_scene(ctx, project_uid, scene_uid).await?;
    let version = scene_versions::Model::find_by_uid(&ctx.db, version_uid).await?;
    if version.scene_id != scene.id {
        return Err(ModelError::EntityNotFound);
    }
    let _ = project;
    Ok((scene, version))
}

async fn resolve_scene(
    ctx: &AppContext,
    project_uid: Uuid,
    scene_uid: Uuid,
) -> ModelResult<(projects::Model, scenes::Model)> {
    let project = projects::Model::find_by_uid(&ctx.db, project_uid).await?;
    let scene = scenes::Model::find_by_uid(&ctx.db, scene_uid).await?;
    if scene.project_id != project.id {
        return Err(ModelError::EntityNotFound);
    }
    Ok((project, scene))
}

async fn pool_character_row(
    ctx: &AppContext,
    version: &scene_versions::Model,
    project_id: i64,
    character_uid: Uuid,
) -> ModelResult<scene_version_characters::Model> {
    let character = characters::Model::find_in_project(&ctx.db, project_id, character_uid).await?;
    scene_version_characters::Entity::find()
        .filter(scene_version_characters::Column::SceneVersionId.eq(version.id))
        .filter(scene_version_characters::Column::CharacterId.eq(character.id))
        .one(&ctx.db)
        .await?
        .ok_or(ModelError::EntityNotFound)
}

async fn pool_location_row(
    ctx: &AppContext,
    version: &scene_versions::Model,
    project_id: i64,
    location_uid: Uuid,
) -> ModelResult<scene_version_locations::Model> {
    let location = locations::Model::find_in_project(&ctx.db, project_id, location_uid).await?;
    scene_version_locations::Entity::find()
        .filter(scene_version_locations::Column::SceneVersionId.eq(version.id))
        .filter(scene_version_locations::Column::LocationId.eq(location.id))
        .one(&ctx.db)
        .await?
        .ok_or(ModelError::EntityNotFound)
}

async fn pool_image_row(
    ctx: &AppContext,
    version: &scene_versions::Model,
    project_id: i64,
    image_uid: Uuid,
) -> ModelResult<scene_version_images::Model> {
    let image = images::Model::find_in_project(&ctx.db, project_id, image_uid).await?;
    scene_version_images::Entity::find()
        .filter(scene_version_images::Column::SceneVersionId.eq(version.id))
        .filter(scene_version_images::Column::ImageId.eq(image.id))
        .one(&ctx.db)
        .await?
        .ok_or(ModelError::EntityNotFound)
}

async fn pool_audio_row(
    ctx: &AppContext,
    version: &scene_versions::Model,
    project_id: i64,
    track_uid: Uuid,
) -> ModelResult<scene_version_audio_tracks::Model> {
    let track = audio_tracks::Model::find_in_project(&ctx.db, project_id, track_uid).await?;
    scene_version_audio_tracks::Entity::find()
        .filter(scene_version_audio_tracks::Column::SceneVersionId.eq(version.id))
        .filter(scene_version_audio_tracks::Column::AudioTrackId.eq(track.id))
        .one(&ctx.db)
        .await?
        .ok_or(ModelError::EntityNotFound)
}

pub fn routes() -> Routes {
    Routes::new()
        .add(
            "/projects/{project_uid}/scenes/{scene_uid}/versions",
            post(create),
        )
        .add(
            "/projects/{project_uid}/scenes/{scene_uid}/versions/{version_uid}",
            get(show).patch(update),
        )
        .add(
            "/projects/{project_uid}/scenes/{scene_uid}/versions/{version_uid}/characters",
            post(add_character),
        )
        .add(
            "/projects/{project_uid}/scenes/{scene_uid}/versions/{version_uid}/characters/{character_uid}",
            patch(update_character).delete(remove_character),
        )
        .add(
            "/projects/{project_uid}/scenes/{scene_uid}/versions/{version_uid}/locations",
            post(add_location),
        )
        .add(
            "/projects/{project_uid}/scenes/{scene_uid}/versions/{version_uid}/locations/{location_uid}",
            patch(update_location).delete(remove_location),
        )
        .add(
            "/projects/{project_uid}/scenes/{scene_uid}/versions/{version_uid}/images",
            post(add_image),
        )
        .add(
            "/projects/{project_uid}/scenes/{scene_uid}/versions/{version_uid}/images/{image_uid}",
            patch(update_image).delete(remove_image),
        )
        .add(
            "/projects/{project_uid}/scenes/{scene_uid}/versions/{version_uid}/audio_tracks",
            post(add_audio_track),
        )
        .add(
            "/projects/{project_uid}/scenes/{scene_uid}/versions/{version_uid}/audio_tracks/{track_uid}",
            patch(update_audio_track).delete(remove_audio_track),
        )
        .add(
            "/projects/{project_uid}/scenes/{scene_uid}/versions/{version_uid}/spawn",
            post(spawn_shot_versions),
        )
}
