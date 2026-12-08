use sea_orm_migration::prelude::*;

use crate::helpers::index;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Remove the generic `assets` model in favor of the dedicated character,
/// location, image, and audio-track tables.
///
/// Skyfilm is pre-release, so there is no data to preserve in the generic
/// asset tables. `script_elements` is rebuilt without its `character_asset_id`
/// foreign key and gains a direct `character_id` reference instead.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let connection = m.get_connection();
        connection
            .execute_unprepared(
                r#"
                CREATE TABLE script_elements_new (
                    created_at timestamp_with_timezone_text NOT NULL DEFAULT CURRENT_TIMESTAMP,
                    updated_at timestamp_with_timezone_text NOT NULL DEFAULT CURRENT_TIMESTAMP,
                    id integer NOT NULL PRIMARY KEY AUTOINCREMENT,
                    uid uuid_text NOT NULL UNIQUE,
                    project_id integer NOT NULL,
                    scene_id integer NOT NULL,
                    character_id integer NULL,
                    element_type varchar NOT NULL,
                    content text NOT NULL,
                    position integer NOT NULL DEFAULT 0,
                    FOREIGN KEY (project_id) REFERENCES projects (id)
                        ON DELETE CASCADE ON UPDATE CASCADE,
                    FOREIGN KEY (scene_id) REFERENCES scenes (id)
                        ON DELETE CASCADE ON UPDATE CASCADE,
                    FOREIGN KEY (character_id) REFERENCES characters (id)
                        ON DELETE SET NULL ON UPDATE NO ACTION
                )
                "#,
            )
            .await?;
        connection
            .execute_unprepared(
                r#"
                INSERT INTO script_elements_new (
                    created_at, updated_at, id, uid, project_id, scene_id,
                    character_id, element_type, content, position
                )
                SELECT
                    created_at, updated_at, id, uid, project_id, scene_id,
                    NULL, element_type, content, position
                FROM script_elements
                "#,
            )
            .await?;
        connection
            .execute_unprepared("DROP TABLE script_elements")
            .await?;
        connection
            .execute_unprepared("ALTER TABLE script_elements_new RENAME TO script_elements")
            .await?;
        m.create_index(index(
            "idx_script_elements_project_id",
            "script_elements",
            &["project_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_script_elements_scene_id",
            "script_elements",
            &["scene_id"],
            false,
        ))
        .await?;
        m.create_index(index(
            "idx_script_elements_character_id",
            "script_elements",
            &["character_id"],
            false,
        ))
        .await?;

        connection
            .execute_unprepared("DROP TABLE IF EXISTS assets_shots_link")
            .await?;
        connection
            .execute_unprepared("DROP TABLE IF EXISTS asset_versions_shot_versions_link")
            .await?;
        connection
            .execute_unprepared("DROP TABLE IF EXISTS asset_versions")
            .await?;
        connection
            .execute_unprepared("DROP TABLE IF EXISTS assets")
            .await?;

        connection
            .execute_unprepared(
                "ALTER TABLE storage_usage_snapshots \
                 RENAME COLUMN asset_versions_bytes TO library_bytes",
            )
            .await?;

        Ok(())
    }

    async fn down(&self, _m: &SchemaManager) -> Result<(), DbErr> {
        // The generic asset tables are intentionally gone. Restoring them
        // would not restore the data that was dropped, so a down migration is
        // not meaningful before the first release.
        Ok(())
    }
}
