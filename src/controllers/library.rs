use loco_rs::prelude::*;

use crate::controllers::errors::model_error_response;
use crate::dtos::common::MessageResponse;
use crate::dtos::files::{FileSummary, FolderSummary, ProjectRef};
use crate::dtos::library::{
    AudioTrackEnvelope, AudioTrackMutationResponse, AudioTrackSummary, CharacterEnvelope,
    CharacterMutationResponse, CharacterSummary, ImageEnvelope, ImageMutationResponse,
    ImageSummary, LibraryFiles, LibraryFolders, LibraryResponse, LocationEnvelope,
    LocationMutationResponse, LocationSummary, UsageSummary,
};
use crate::models::{audio_tracks, characters, folders, images, locations, projects};

#[debug_handler]
async fn index(
    Format(respond_to): Format,
    Path(project_uid): Path<Uuid>,
    ViewEngine(v): ViewEngine<TeraView>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    if matches!(&respond_to, RespondTo::Json) {
        return match payload(&ctx, &project).await {
            Ok(response) => format::json(response),
            Err(error) => Err(error),
        };
    }
    format::render().view(
        &v,
        "library/index.html",
        data!({
            "locale": "en-US",
            "active_nav": "library",
            "project_uid": project.uid.to_string(),
            "json_url": format!("/projects/{}/library.json", project.uid),
            "characters_url": format!("/projects/{}/library/characters", project.uid),
            "locations_url": format!("/projects/{}/library/locations", project.uid),
            "images_url": format!("/projects/{}/library/images", project.uid),
            "audio_tracks_url": format!("/projects/{}/library/audio_tracks", project.uid),
            "uploads_url_template": format!("/projects/{}/assets/{{folder_uid}}/files", project.uid),
        }),
    )
}

#[debug_handler]
async fn show_character(
    Path((project_uid, uid)): Path<(Uuid, Uuid)>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    let character = match characters::Model::find_in_project(&ctx.db, project.id, uid).await {
        Ok(character) => character,
        Err(error) => return model_error_response(error),
    };
    match character_summary(&ctx, &character).await {
        Ok(character) => format::json(CharacterEnvelope { character }),
        Err(error) => Err(error),
    }
}

#[debug_handler]
async fn create_character(
    Path(project_uid): Path<Uuid>,
    State(ctx): State<AppContext>,
    Json(params): Json<characters::CharacterParams>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    match characters::Model::create(&ctx.db, &project, &params).await {
        Ok(character) => match character_summary(&ctx, &character).await {
            Ok(character) => format::render()
                .status(201)
                .json(CharacterMutationResponse {
                    message: "library-toast-character-created".to_string(),
                    character,
                }),
            Err(error) => Err(error),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn update_character(
    Path((project_uid, uid)): Path<(Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Json(params): Json<characters::CharacterParams>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    let character = match characters::Model::find_in_project(&ctx.db, project.id, uid).await {
        Ok(character) => character,
        Err(error) => return model_error_response(error),
    };
    match character.update(&ctx.db, &params).await {
        Ok(character) => match character_summary(&ctx, &character).await {
            Ok(character) => format::json(CharacterMutationResponse {
                message: "library-toast-character-updated".to_string(),
                character,
            }),
            Err(error) => Err(error),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn destroy_character(
    Path((project_uid, uid)): Path<(Uuid, Uuid)>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    let character = match characters::Model::find_in_project(&ctx.db, project.id, uid).await {
        Ok(character) => character,
        Err(error) => return model_error_response(error),
    };
    match character.delete(&ctx.db).await {
        Ok(()) => format::json(MessageResponse {
            message: "library-toast-character-deleted".to_string(),
        }),
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn show_location(
    Path((project_uid, uid)): Path<(Uuid, Uuid)>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    let location = match locations::Model::find_in_project(&ctx.db, project.id, uid).await {
        Ok(location) => location,
        Err(error) => return model_error_response(error),
    };
    match location_summary(&ctx, &location).await {
        Ok(location) => format::json(LocationEnvelope { location }),
        Err(error) => Err(error),
    }
}

#[debug_handler]
async fn create_location(
    Path(project_uid): Path<Uuid>,
    State(ctx): State<AppContext>,
    Json(params): Json<locations::LocationParams>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    match locations::Model::create(&ctx.db, &project, &params).await {
        Ok(location) => match location_summary(&ctx, &location).await {
            Ok(location) => format::render().status(201).json(LocationMutationResponse {
                message: "library-toast-location-created".to_string(),
                location,
            }),
            Err(error) => Err(error),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn update_location(
    Path((project_uid, uid)): Path<(Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Json(params): Json<locations::LocationParams>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    let location = match locations::Model::find_in_project(&ctx.db, project.id, uid).await {
        Ok(location) => location,
        Err(error) => return model_error_response(error),
    };
    match location.update(&ctx.db, &params).await {
        Ok(location) => match location_summary(&ctx, &location).await {
            Ok(location) => format::json(LocationMutationResponse {
                message: "library-toast-location-updated".to_string(),
                location,
            }),
            Err(error) => Err(error),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn destroy_location(
    Path((project_uid, uid)): Path<(Uuid, Uuid)>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    let location = match locations::Model::find_in_project(&ctx.db, project.id, uid).await {
        Ok(location) => location,
        Err(error) => return model_error_response(error),
    };
    match location.delete(&ctx.db).await {
        Ok(()) => format::json(MessageResponse {
            message: "library-toast-location-deleted".to_string(),
        }),
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn show_image(
    Path((project_uid, uid)): Path<(Uuid, Uuid)>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    let image = match images::Model::find_in_project(&ctx.db, project.id, uid).await {
        Ok(image) => image,
        Err(error) => return model_error_response(error),
    };
    match image_summary(&ctx, &image).await {
        Ok(image) => format::json(ImageEnvelope { image }),
        Err(error) => Err(error),
    }
}

#[debug_handler]
async fn create_image(
    Path(project_uid): Path<Uuid>,
    State(ctx): State<AppContext>,
    Json(params): Json<images::ImageParams>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    match images::Model::create(&ctx.db, &project, &params).await {
        Ok(image) => match image_summary(&ctx, &image).await {
            Ok(image) => format::render().status(201).json(ImageMutationResponse {
                message: "library-toast-image-created".to_string(),
                image,
            }),
            Err(error) => Err(error),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn update_image(
    Path((project_uid, uid)): Path<(Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Json(params): Json<images::ImageParams>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    let image = match images::Model::find_in_project(&ctx.db, project.id, uid).await {
        Ok(image) => image,
        Err(error) => return model_error_response(error),
    };
    match image.update(&ctx.db, &params).await {
        Ok(image) => match image_summary(&ctx, &image).await {
            Ok(image) => format::json(ImageMutationResponse {
                message: "library-toast-image-updated".to_string(),
                image,
            }),
            Err(error) => Err(error),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn destroy_image(
    Path((project_uid, uid)): Path<(Uuid, Uuid)>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    let image = match images::Model::find_in_project(&ctx.db, project.id, uid).await {
        Ok(image) => image,
        Err(error) => return model_error_response(error),
    };
    match image.delete(&ctx.db).await {
        Ok(()) => format::json(MessageResponse {
            message: "library-toast-image-deleted".to_string(),
        }),
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn show_audio_track(
    Path((project_uid, uid)): Path<(Uuid, Uuid)>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    let track = match audio_tracks::Model::find_in_project(&ctx.db, project.id, uid).await {
        Ok(track) => track,
        Err(error) => return model_error_response(error),
    };
    match audio_summary(&ctx, &track).await {
        Ok(audio_track) => format::json(AudioTrackEnvelope { audio_track }),
        Err(error) => Err(error),
    }
}

#[debug_handler]
async fn create_audio_track(
    Path(project_uid): Path<Uuid>,
    State(ctx): State<AppContext>,
    Json(params): Json<audio_tracks::AudioTrackParams>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    match audio_tracks::Model::create(&ctx.db, &project, &params).await {
        Ok(track) => match audio_summary(&ctx, &track).await {
            Ok(audio_track) => format::render()
                .status(201)
                .json(AudioTrackMutationResponse {
                    message: "library-toast-audio-created".to_string(),
                    audio_track,
                }),
            Err(error) => Err(error),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn update_audio_track(
    Path((project_uid, uid)): Path<(Uuid, Uuid)>,
    State(ctx): State<AppContext>,
    Json(params): Json<audio_tracks::AudioTrackParams>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    let track = match audio_tracks::Model::find_in_project(&ctx.db, project.id, uid).await {
        Ok(track) => track,
        Err(error) => return model_error_response(error),
    };
    match track.update(&ctx.db, &params).await {
        Ok(track) => match audio_summary(&ctx, &track).await {
            Ok(audio_track) => format::json(AudioTrackMutationResponse {
                message: "library-toast-audio-updated".to_string(),
                audio_track,
            }),
            Err(error) => Err(error),
        },
        Err(error) => model_error_response(error),
    }
}

#[debug_handler]
async fn destroy_audio_track(
    Path((project_uid, uid)): Path<(Uuid, Uuid)>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    let project = match resolve_project(&ctx, project_uid).await {
        Ok(project) => project,
        Err(error) => return model_error_response(error),
    };
    let track = match audio_tracks::Model::find_in_project(&ctx.db, project.id, uid).await {
        Ok(track) => track,
        Err(error) => return model_error_response(error),
    };
    match track.delete(&ctx.db).await {
        Ok(()) => format::json(MessageResponse {
            message: "library-toast-audio-deleted".to_string(),
        }),
        Err(error) => model_error_response(error),
    }
}

async fn payload(ctx: &AppContext, project: &projects::Model) -> Result<LibraryResponse> {
    let characters_folder =
        folders::Model::ensure_library_child(&ctx.db, project.id, folders::CHARACTERS_NAME).await?;
    let locations_folder =
        folders::Model::ensure_library_child(&ctx.db, project.id, folders::LOCATIONS_NAME).await?;
    let images_folder =
        folders::Model::ensure_library_child(&ctx.db, project.id, folders::IMAGES_NAME).await?;
    let audio_folder =
        folders::Model::ensure_library_child(&ctx.db, project.id, folders::AUDIO_NAME).await?;

    let character_rows = characters::Entity::find()
        .filter(characters::Column::ProjectId.eq(project.id))
        .order_by_asc(characters::Column::Name)
        .all(&ctx.db)
        .await?;
    let mut characters = Vec::with_capacity(character_rows.len());
    for row in character_rows {
        characters.push(character_summary(ctx, &row).await?);
    }

    let location_rows = locations::Entity::find()
        .filter(locations::Column::ProjectId.eq(project.id))
        .order_by_asc(locations::Column::Name)
        .all(&ctx.db)
        .await?;
    let mut location_summaries = Vec::with_capacity(location_rows.len());
    for row in location_rows {
        location_summaries.push(location_summary(ctx, &row).await?);
    }

    let image_rows = images::Entity::find()
        .filter(images::Column::ProjectId.eq(project.id))
        .order_by_asc(images::Column::Name)
        .all(&ctx.db)
        .await?;
    let mut image_summaries = Vec::with_capacity(image_rows.len());
    for row in image_rows {
        image_summaries.push(image_summary(ctx, &row).await?);
    }

    let audio_rows = audio_tracks::Entity::find()
        .filter(audio_tracks::Column::ProjectId.eq(project.id))
        .order_by_asc(audio_tracks::Column::Name)
        .all(&ctx.db)
        .await?;
    let mut audio_summaries = Vec::with_capacity(audio_rows.len());
    for row in audio_rows {
        audio_summaries.push(audio_summary(ctx, &row).await?);
    }

    Ok(LibraryResponse {
        project: ProjectRef::from(project),
        folders: LibraryFolders {
            characters: FolderSummary::from(&characters_folder),
            locations: FolderSummary::from(&locations_folder),
            images: FolderSummary::from(&images_folder),
            audio_tracks: FolderSummary::from(&audio_folder),
        },
        files: LibraryFiles {
            characters: folder_files(ctx, &characters_folder).await?,
            locations: folder_files(ctx, &locations_folder).await?,
            images: folder_files(ctx, &images_folder).await?,
            audio_tracks: folder_files(ctx, &audio_folder).await?,
        },
        characters,
        locations: location_summaries,
        images: image_summaries,
        audio_tracks: audio_summaries,
    })
}

async fn folder_files(ctx: &AppContext, folder: &folders::Model) -> Result<Vec<FileSummary>> {
    Ok(folder
        .files(&ctx.db)
        .await?
        .iter()
        .map(FileSummary::from)
        .collect())
}

async fn character_summary(
    ctx: &AppContext,
    character: &characters::Model,
) -> Result<CharacterSummary> {
    let (scene, shot) = character.usage(&ctx.db).await?;
    let ref_file = character.ref_file(&ctx.db).await?;
    Ok(CharacterSummary::from_parts(
        character,
        ref_file.as_ref(),
        UsageSummary {
            scene_pools: scene,
            shot_bindings: shot,
        },
    ))
}

async fn location_summary(
    ctx: &AppContext,
    location: &locations::Model,
) -> Result<LocationSummary> {
    let (scene, shot) = location.usage(&ctx.db).await?;
    let ref_file = location.ref_file(&ctx.db).await?;
    let ambience_file = location.ambience_file(&ctx.db).await?;
    Ok(LocationSummary::from_parts(
        location,
        ref_file.as_ref(),
        ambience_file.as_ref(),
        UsageSummary {
            scene_pools: scene,
            shot_bindings: shot,
        },
    ))
}

async fn image_summary(ctx: &AppContext, image: &images::Model) -> Result<ImageSummary> {
    let (scene, shot) = image.usage(&ctx.db).await?;
    let file = image.file(&ctx.db).await?;
    Ok(ImageSummary::from_parts(
        image,
        file.as_ref(),
        UsageSummary {
            scene_pools: scene,
            shot_bindings: shot,
        },
    ))
}

async fn audio_summary(ctx: &AppContext, track: &audio_tracks::Model) -> Result<AudioTrackSummary> {
    let (scene, shot) = track.usage(&ctx.db).await?;
    let file = track.file(&ctx.db).await?;
    Ok(AudioTrackSummary::from_parts(
        track,
        file.as_ref(),
        UsageSummary {
            scene_pools: scene,
            shot_bindings: shot,
        },
    ))
}

async fn resolve_project(ctx: &AppContext, uid: Uuid) -> ModelResult<projects::Model> {
    projects::Model::find_by_uid(&ctx.db, uid).await
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/projects/{project_uid}/library", get(index))
        .add(
            "/projects/{project_uid}/library/characters",
            post(create_character),
        )
        .add(
            "/projects/{project_uid}/library/characters/{uid}",
            get(show_character)
                .patch(update_character)
                .delete(destroy_character),
        )
        .add(
            "/projects/{project_uid}/library/locations",
            post(create_location),
        )
        .add(
            "/projects/{project_uid}/library/locations/{uid}",
            get(show_location)
                .patch(update_location)
                .delete(destroy_location),
        )
        .add("/projects/{project_uid}/library/images", post(create_image))
        .add(
            "/projects/{project_uid}/library/images/{uid}",
            get(show_image).patch(update_image).delete(destroy_image),
        )
        .add(
            "/projects/{project_uid}/library/audio_tracks",
            post(create_audio_track),
        )
        .add(
            "/projects/{project_uid}/library/audio_tracks/{uid}",
            get(show_audio_track)
                .patch(update_audio_track)
                .delete(destroy_audio_track),
        )
}
