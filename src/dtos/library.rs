use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::dtos::files::{FileSummary, FolderSummary, ProjectRef};
use crate::models::{audio_tracks, characters, images, locations};

/// How many scene pools and shot bindings reference a library record.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct UsageSummary {
    #[ts(type = "number")]
    pub scene_pools: u64,
    #[ts(type = "number")]
    pub shot_bindings: u64,
}

/// The library subfolders that own uploaded media.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct LibraryFolders {
    pub characters: FolderSummary,
    pub locations: FolderSummary,
    pub images: FolderSummary,
    pub audio_tracks: FolderSummary,
}

/// Files already uploaded in each library subfolder.
#[derive(Debug, Clone, Default, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct LibraryFiles {
    pub characters: Vec<FileSummary>,
    pub locations: Vec<FileSummary>,
    pub images: Vec<FileSummary>,
    pub audio_tracks: Vec<FileSummary>,
}

/// One character in the project library.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct CharacterSummary {
    pub uid: String,
    pub name: String,
    pub slug: String,
    pub prompt: String,
    pub voice_notes: String,
    pub ref_file: Option<FileSummary>,
    pub usage: UsageSummary,
    pub updated_at: String,
}

impl CharacterSummary {
    #[must_use]
    pub fn from_parts(
        character: &characters::Model,
        ref_file: Option<&crate::models::files::Model>,
        usage: UsageSummary,
    ) -> Self {
        Self {
            uid: character.uid.to_string(),
            name: character.name.clone(),
            slug: character.slug.clone(),
            prompt: character.prompt.clone(),
            voice_notes: character.voice_notes.clone(),
            ref_file: ref_file.map(FileSummary::from),
            usage,
            updated_at: character.updated_at.to_rfc3339(),
        }
    }
}

/// One location in the project library.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct LocationSummary {
    pub uid: String,
    pub name: String,
    pub slug: String,
    pub prompt: String,
    pub lighting_notes: String,
    pub ref_file: Option<FileSummary>,
    pub ambience_file: Option<FileSummary>,
    pub usage: UsageSummary,
    pub updated_at: String,
}

impl LocationSummary {
    #[must_use]
    pub fn from_parts(
        location: &locations::Model,
        ref_file: Option<&crate::models::files::Model>,
        ambience_file: Option<&crate::models::files::Model>,
        usage: UsageSummary,
    ) -> Self {
        Self {
            uid: location.uid.to_string(),
            name: location.name.clone(),
            slug: location.slug.clone(),
            prompt: location.prompt.clone(),
            lighting_notes: location.lighting_notes.clone(),
            ref_file: ref_file.map(FileSummary::from),
            ambience_file: ambience_file.map(FileSummary::from),
            usage,
            updated_at: location.updated_at.to_rfc3339(),
        }
    }
}

/// One reusable reference image.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ImageSummary {
    pub uid: String,
    pub name: String,
    pub prompt_hint: String,
    pub file: Option<FileSummary>,
    pub usage: UsageSummary,
    pub updated_at: String,
}

impl ImageSummary {
    #[must_use]
    pub fn from_parts(
        image: &images::Model,
        file: Option<&crate::models::files::Model>,
        usage: UsageSummary,
    ) -> Self {
        Self {
            uid: image.uid.to_string(),
            name: image.name.clone(),
            prompt_hint: image.prompt_hint.clone(),
            file: file.map(FileSummary::from),
            usage,
            updated_at: image.updated_at.to_rfc3339(),
        }
    }
}

/// One reusable audio track.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct AudioTrackSummary {
    pub uid: String,
    pub name: String,
    pub transcript: String,
    pub prompt_hint: String,
    pub file: Option<FileSummary>,
    pub usage: UsageSummary,
    pub updated_at: String,
}

impl AudioTrackSummary {
    #[must_use]
    pub fn from_parts(
        track: &audio_tracks::Model,
        file: Option<&crate::models::files::Model>,
        usage: UsageSummary,
    ) -> Self {
        Self {
            uid: track.uid.to_string(),
            name: track.name.clone(),
            transcript: track.transcript.clone(),
            prompt_hint: track.prompt_hint.clone(),
            file: file.map(FileSummary::from),
            usage,
            updated_at: track.updated_at.to_rfc3339(),
        }
    }
}

/// The full project library payload.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct LibraryResponse {
    pub project: ProjectRef,
    pub folders: LibraryFolders,
    pub files: LibraryFiles,
    pub characters: Vec<CharacterSummary>,
    pub locations: Vec<LocationSummary>,
    pub images: Vec<ImageSummary>,
    pub audio_tracks: Vec<AudioTrackSummary>,
}

/// The single-character envelope.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct CharacterEnvelope {
    pub character: CharacterSummary,
}

/// The single-location envelope.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct LocationEnvelope {
    pub location: LocationSummary,
}

/// The single-image envelope.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ImageEnvelope {
    pub image: ImageSummary,
}

/// The single-audio-track envelope.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct AudioTrackEnvelope {
    pub audio_track: AudioTrackSummary,
}

/// A successful character mutation.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct CharacterMutationResponse {
    pub message: String,
    pub character: CharacterSummary,
}

/// A successful location mutation.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct LocationMutationResponse {
    pub message: String,
    pub location: LocationSummary,
}

/// A successful image mutation.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct ImageMutationResponse {
    pub message: String,
    pub image: ImageSummary,
}

/// A successful audio-track mutation.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../assets/static/javascript/types/")]
pub struct AudioTrackMutationResponse {
    pub message: String,
    pub audio_track: AudioTrackSummary,
}
