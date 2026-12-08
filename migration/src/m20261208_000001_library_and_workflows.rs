use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

use crate::helpers::index;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
#[allow(clippy::too_many_lines)]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "characters",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("project_id", ColType::BigInteger),
                ("name", ColType::String),
                ("slug", ColType::String),
                ("prompt", ColType::TextWithDefault(String::new())),
                ("voice_notes", ColType::TextWithDefault(String::new())),
                ("ref_file_id", ColType::BigIntegerNull),
                ("metadata_json", ColType::JsonNull),
            ],
            &[("projects", ""), ("files?", "ref_file_id")],
        )
        .await?;
        m.create_index(index(
            "uq_characters_project_slug",
            "characters",
            &["project_id", "slug"],
            true,
        ))
        .await?;
        m.create_index(index(
            "idx_characters_project_id",
            "characters",
            &["project_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_characters_ref_file_id",
            "characters",
            &["ref_file_id"],
            false,
        ))
        .await?;

        create_table(
            m,
            "locations",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("project_id", ColType::BigInteger),
                ("name", ColType::String),
                ("slug", ColType::String),
                ("prompt", ColType::TextWithDefault(String::new())),
                ("lighting_notes", ColType::TextWithDefault(String::new())),
                ("ref_file_id", ColType::BigIntegerNull),
                ("ambience_file_id", ColType::BigIntegerNull),
                ("metadata_json", ColType::JsonNull),
            ],
            &[
                ("projects", ""),
                ("files?", "ref_file_id"),
                ("files?", "ambience_file_id"),
            ],
        )
        .await?;
        m.create_index(index(
            "uq_locations_project_slug",
            "locations",
            &["project_id", "slug"],
            true,
        ))
        .await?;
        m.create_index(index(
            "idx_locations_project_id",
            "locations",
            &["project_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_locations_ref_file_id",
            "locations",
            &["ref_file_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_locations_ambience_file_id",
            "locations",
            &["ambience_file_id"],
            false,
        ))
        .await?;

        create_table(
            m,
            "images",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("project_id", ColType::BigInteger),
                ("name", ColType::String),
                ("file_id", ColType::BigIntegerNull),
                ("prompt_hint", ColType::TextWithDefault(String::new())),
                ("metadata_json", ColType::JsonNull),
            ],
            &[("projects", ""), ("files?", "file_id")],
        )
        .await?;
        m.create_index(index(
            "idx_images_project_id",
            "images",
            &["project_id"],
            false,
        ))
        .await?;
        m.create_index(index("idx_images_file_id", "images", &["file_id"], false))
            .await?;

        create_table(
            m,
            "audio_tracks",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("project_id", ColType::BigInteger),
                ("name", ColType::String),
                ("file_id", ColType::BigIntegerNull),
                ("transcript", ColType::TextWithDefault(String::new())),
                ("prompt_hint", ColType::TextWithDefault(String::new())),
                ("metadata_json", ColType::JsonNull),
            ],
            &[("projects", ""), ("files?", "file_id")],
        )
        .await?;
        m.create_index(index(
            "idx_audio_tracks_project_id",
            "audio_tracks",
            &["project_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_audio_tracks_file_id",
            "audio_tracks",
            &["file_id"],
            false,
        ))
        .await?;

        create_table(
            m,
            "scene_versions",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("scene_id", ColType::BigInteger),
                ("version_number", ColType::Integer),
                ("title", ColType::StringWithDefault(String::new())),
                ("shared_prompt", ColType::TextWithDefault(String::new())),
                ("default_adapter_key", ColType::StringNull),
                ("default_workflow_profile_key", ColType::StringNull),
                ("default_ui_workflow_json", ColType::JsonNull),
                ("default_api_workflow_json", ColType::JsonNull),
                ("default_bindings_json", ColType::JsonNull),
            ],
            &[("scenes", "")],
        )
        .await?;
        m.create_index(index(
            "uq_scene_versions_scene_version_number",
            "scene_versions",
            &["scene_id", "version_number"],
            true,
        ))
        .await?;
        m.create_index(index(
            "idx_scene_versions_scene_id",
            "scene_versions",
            &["scene_id"],
            false,
        ))
        .await?;

        create_table(
            m,
            "scene_version_characters",
            &[
                ("id", ColType::PkAuto),
                ("scene_version_id", ColType::BigInteger),
                ("character_id", ColType::BigInteger),
                ("alias", ColType::String),
                ("prompt_override", ColType::TextNull),
                ("sort_order", ColType::IntegerWithDefault(0)),
            ],
            &[("scene_versions", ""), ("characters", "")],
        )
        .await?;
        m.create_index(index(
            "uq_scene_version_characters_character",
            "scene_version_characters",
            &["scene_version_id", "character_id"],
            true,
        ))
        .await?;
        m.create_index(index(
            "uq_scene_version_characters_alias",
            "scene_version_characters",
            &["scene_version_id", "alias"],
            true,
        ))
        .await?;
        m.create_index(index(
            "idx_scene_version_characters_character_id",
            "scene_version_characters",
            &["character_id"],
            false,
        ))
        .await?;

        create_table(
            m,
            "scene_version_locations",
            &[
                ("id", ColType::PkAuto),
                ("scene_version_id", ColType::BigInteger),
                ("location_id", ColType::BigInteger),
                ("prompt_override", ColType::TextNull),
                ("is_primary", ColType::BooleanWithDefault(true)),
                ("sort_order", ColType::IntegerWithDefault(0)),
            ],
            &[("scene_versions", ""), ("locations", "")],
        )
        .await?;
        m.create_index(index(
            "uq_scene_version_locations_location",
            "scene_version_locations",
            &["scene_version_id", "location_id"],
            true,
        ))
        .await?;
        m.create_index(index(
            "idx_scene_version_locations_location_id",
            "scene_version_locations",
            &["location_id"],
            false,
        ))
        .await?;

        create_table(
            m,
            "scene_version_images",
            &[
                ("id", ColType::PkAuto),
                ("scene_version_id", ColType::BigInteger),
                ("image_id", ColType::BigInteger),
                (
                    "role_label",
                    ColType::StringWithDefault("reference".to_string()),
                ),
                ("sort_order", ColType::IntegerWithDefault(0)),
            ],
            &[("scene_versions", ""), ("images", "")],
        )
        .await?;
        m.create_index(index(
            "uq_scene_version_images_image",
            "scene_version_images",
            &["scene_version_id", "image_id"],
            true,
        ))
        .await?;
        m.create_index(index(
            "idx_scene_version_images_image_id",
            "scene_version_images",
            &["image_id"],
            false,
        ))
        .await?;

        create_table(
            m,
            "scene_version_audio_tracks",
            &[
                ("id", ColType::PkAuto),
                ("scene_version_id", ColType::BigInteger),
                ("audio_track_id", ColType::BigInteger),
                (
                    "role_label",
                    ColType::StringWithDefault("ambience".to_string()),
                ),
                ("sort_order", ColType::IntegerWithDefault(0)),
            ],
            &[("scene_versions", ""), ("audio_tracks", "")],
        )
        .await?;
        m.create_index(index(
            "uq_scene_version_audio_tracks_track",
            "scene_version_audio_tracks",
            &["scene_version_id", "audio_track_id"],
            true,
        ))
        .await?;
        m.create_index(index(
            "idx_scene_version_audio_tracks_track_id",
            "scene_version_audio_tracks",
            &["audio_track_id"],
            false,
        ))
        .await?;

        m.get_connection()
            .execute_unprepared(
                "ALTER TABLE shot_versions ADD COLUMN scene_version_id BIGINT \
                 REFERENCES scene_versions(id) ON DELETE SET NULL",
            )
            .await?;
        m.create_index(index(
            "idx_shot_versions_scene_version_id",
            "shot_versions",
            &["scene_version_id"],
            false,
        ))
        .await?;

        create_table(
            m,
            "shot_version_characters",
            &[
                ("id", ColType::PkAuto),
                ("shot_version_id", ColType::BigInteger),
                ("scene_version_character_id", ColType::BigInteger),
                ("slot_key", ColType::String),
                ("prompt_override", ColType::TextNull),
                ("sort_order", ColType::IntegerWithDefault(0)),
            ],
            &[("shot_versions", ""), ("scene_version_characters", "")],
        )
        .await?;
        m.create_index(index(
            "uq_shot_version_characters_slot",
            "shot_version_characters",
            &["shot_version_id", "slot_key"],
            true,
        ))
        .await?;
        m.create_index(index(
            "idx_shot_version_characters_pool_id",
            "shot_version_characters",
            &["scene_version_character_id"],
            false,
        ))
        .await?;

        create_table(
            m,
            "shot_version_locations",
            &[
                ("id", ColType::PkAuto),
                ("shot_version_id", ColType::BigInteger),
                ("scene_version_location_id", ColType::BigInteger),
                ("slot_key", ColType::StringNull),
                ("prompt_override", ColType::TextNull),
                ("sort_order", ColType::IntegerWithDefault(0)),
            ],
            &[("shot_versions", ""), ("scene_version_locations", "")],
        )
        .await?;
        m.create_index(index(
            "uq_shot_version_locations_pool",
            "shot_version_locations",
            &["shot_version_id", "scene_version_location_id"],
            true,
        ))
        .await?;
        m.create_index(index(
            "idx_shot_version_locations_pool_id",
            "shot_version_locations",
            &["scene_version_location_id"],
            false,
        ))
        .await?;

        create_table(
            m,
            "shot_version_images",
            &[
                ("id", ColType::PkAuto),
                ("shot_version_id", ColType::BigInteger),
                ("scene_version_image_id", ColType::BigInteger),
                ("slot_key", ColType::String),
                ("sort_order", ColType::IntegerWithDefault(0)),
            ],
            &[("shot_versions", ""), ("scene_version_images", "")],
        )
        .await?;
        m.create_index(index(
            "uq_shot_version_images_slot",
            "shot_version_images",
            &["shot_version_id", "slot_key"],
            true,
        ))
        .await?;
        m.create_index(index(
            "idx_shot_version_images_pool_id",
            "shot_version_images",
            &["scene_version_image_id"],
            false,
        ))
        .await?;

        create_table(
            m,
            "shot_version_audio_tracks",
            &[
                ("id", ColType::PkAuto),
                ("shot_version_id", ColType::BigInteger),
                ("scene_version_audio_track_id", ColType::BigInteger),
                ("slot_key", ColType::String),
                ("sort_order", ColType::IntegerWithDefault(0)),
            ],
            &[("shot_versions", ""), ("scene_version_audio_tracks", "")],
        )
        .await?;
        m.create_index(index(
            "uq_shot_version_audio_tracks_slot",
            "shot_version_audio_tracks",
            &["shot_version_id", "slot_key"],
            true,
        ))
        .await?;
        m.create_index(index(
            "idx_shot_version_audio_tracks_pool_id",
            "shot_version_audio_tracks",
            &["scene_version_audio_track_id"],
            false,
        ))
        .await?;

        create_table(
            m,
            "shot_version_workflows",
            &[
                ("id", ColType::PkAuto),
                ("uid", ColType::UuidUniq),
                ("shot_version_id", ColType::BigInteger),
                ("adapter_key", ColType::StringNull),
                ("origin", ColType::StringWithDefault("bundled".to_string())),
                ("ui_workflow_json", ColType::JsonNull),
                ("api_workflow_json", ColType::JsonNull),
                ("bindings_json", ColType::JsonNull),
                ("api_stale", ColType::BooleanWithDefault(false)),
                ("workflow_hash", ColType::StringNull),
                ("ui_synced_at", ColType::TimestampWithTimeZoneNull),
                ("api_synced_at", ColType::TimestampWithTimeZoneNull),
                ("last_synced_at", ColType::TimestampWithTimeZoneNull),
            ],
            &[("shot_versions", "")],
        )
        .await?;
        m.create_index(index(
            "uq_shot_version_workflows_shot_version_id",
            "shot_version_workflows",
            &["shot_version_id"],
            true,
        ))
        .await?;

        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "shot_version_workflows").await?;
        drop_table(m, "shot_version_audio_tracks").await?;
        drop_table(m, "shot_version_images").await?;
        drop_table(m, "shot_version_locations").await?;
        drop_table(m, "shot_version_characters").await?;
        m.get_connection()
            .execute_unprepared("ALTER TABLE shot_versions DROP COLUMN scene_version_id")
            .await?;
        drop_table(m, "scene_version_audio_tracks").await?;
        drop_table(m, "scene_version_images").await?;
        drop_table(m, "scene_version_locations").await?;
        drop_table(m, "scene_version_characters").await?;
        drop_table(m, "scene_versions").await?;
        drop_table(m, "audio_tracks").await?;
        drop_table(m, "images").await?;
        drop_table(m, "locations").await?;
        drop_table(m, "characters").await?;
        Ok(())
    }
}
