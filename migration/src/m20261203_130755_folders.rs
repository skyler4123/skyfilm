use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

use crate::helpers::index;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let mut table = table_auto_tz(Alias::new("folders"));
        table
            .col(
                ColumnDef::new(Alias::new("id"))
                    .big_integer()
                    .not_null()
                    .auto_increment()
                    .primary_key(),
            )
            .col(ColumnDef::new(Alias::new("name")).string().not_null())
            .col(
                ColumnDef::new(Alias::new("uid"))
                    .uuid()
                    .not_null()
                    .unique_key(),
            )
            .col(
                ColumnDef::new(Alias::new("project_id"))
                    .big_integer()
                    .not_null(),
            )
            .col(ColumnDef::new(Alias::new("parent_id")).big_integer().null())
            .foreign_key(
                ForeignKey::create()
                    .from(Alias::new("folders"), Alias::new("project_id"))
                    .to(Alias::new("projects"), Alias::new("id"))
                    .on_delete(ForeignKeyAction::Cascade)
                    .on_update(ForeignKeyAction::Cascade),
            )
            .foreign_key(
                ForeignKey::create()
                    .from(Alias::new("folders"), Alias::new("parent_id"))
                    .to(Alias::new("folders"), Alias::new("id"))
                    .on_delete(ForeignKeyAction::Cascade)
                    .on_update(ForeignKeyAction::Cascade),
            );

        m.create_table(table).await?;

        // A project has exactly one root folder. Child folders have a parent and
        // are intentionally not covered by this partial unique index.
        m.get_connection()
            .execute_unprepared(
                "CREATE UNIQUE INDEX uq_folders_project_root \
                 ON folders(project_id) WHERE parent_id IS NULL",
            )
            .await?;

        m.create_index(index(
            "idx_folders_parent_id",
            "folders",
            &["parent_id"],
            false,
        ))
        .await?;

        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "folders").await
    }
}
