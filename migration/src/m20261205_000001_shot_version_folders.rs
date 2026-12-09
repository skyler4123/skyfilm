use sea_orm_migration::prelude::*;

use crate::helpers::index;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Give shots and shot versions their own folders, and link rendered outputs
/// to the stored file they produced.
///
/// SQLite cannot add a foreign key with `ALTER TABLE` through `SeaORM`'s
/// builder, but it does allow a nullable column with an inline `REFERENCES`
/// clause. The columns start empty; Skyfilm is pre-release, so there is no
/// backfill. The model hooks create the folders for new rows, and the render
/// worker creates a missing folder before writing outputs.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let connection = m.get_connection();

        connection
            .execute_unprepared(
                "ALTER TABLE folders ADD COLUMN shot_id BIGINT \
                 REFERENCES shots(id) ON DELETE CASCADE",
            )
            .await?;
        connection
            .execute_unprepared(
                "ALTER TABLE folders ADD COLUMN shot_version_id BIGINT \
                 REFERENCES shot_versions(id) ON DELETE CASCADE",
            )
            .await?;
        connection
            .execute_unprepared(
                "ALTER TABLE shot_version_outputs ADD COLUMN file_id BIGINT \
                 REFERENCES files(id) ON DELETE SET NULL",
            )
            .await?;

        m.create_index(index("uq_folders_shot_id", "folders", &["shot_id"], true))
            .await?;
        m.create_index(index(
            "uq_folders_shot_version_id",
            "folders",
            &["shot_version_id"],
            true,
        ))
        .await?;
        m.create_index(index(
            "idx_shot_version_outputs_file_id",
            "shot_version_outputs",
            &["file_id"],
            false,
        ))
        .await?;

        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let connection = m.get_connection();

        connection
            .execute_unprepared("DROP INDEX IF EXISTS idx_shot_version_outputs_file_id")
            .await?;
        connection
            .execute_unprepared("DROP INDEX IF EXISTS uq_folders_shot_version_id")
            .await?;
        connection
            .execute_unprepared("DROP INDEX IF EXISTS uq_folders_shot_id")
            .await?;
        connection
            .execute_unprepared("ALTER TABLE shot_version_outputs DROP COLUMN file_id")
            .await?;
        connection
            .execute_unprepared("ALTER TABLE folders DROP COLUMN shot_version_id")
            .await?;
        connection
            .execute_unprepared("ALTER TABLE folders DROP COLUMN shot_id")
            .await?;

        Ok(())
    }
}
