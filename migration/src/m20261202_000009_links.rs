use sea_orm_migration::prelude::*;

use crate::helpers::index;

#[derive(DeriveMigrationName)]
pub struct Migration;

fn link_table(name: &str) -> TableCreateStatement {
    let mut statement = Table::create();
    statement.table(Alias::new(name)).if_not_exists();
    statement.col(
        ColumnDef::new(Alias::new("id"))
            .big_integer()
            .not_null()
            .auto_increment()
            .primary_key(),
    );
    statement.col(
        ColumnDef::new(Alias::new("created_at"))
            .timestamp_with_time_zone()
            .not_null()
            .default(Expr::current_timestamp()),
    );
    statement.col(
        ColumnDef::new(Alias::new("updated_at"))
            .timestamp_with_time_zone()
            .not_null()
            .default(Expr::current_timestamp()),
    );
    statement.take()
}

fn cascade_fk(
    statement: &mut TableCreateStatement,
    name: &str,
    table: &str,
    column: &str,
    target: &str,
) {
    let mut fk = ForeignKey::create();
    fk.name(name);
    fk.from(Alias::new(table), Alias::new(column));
    fk.to(Alias::new(target), Alias::new("id"));
    fk.on_delete(ForeignKeyAction::Cascade)
        .on_update(ForeignKeyAction::Cascade);
    statement.foreign_key(&mut fk);
}

#[async_trait::async_trait]
#[allow(clippy::too_many_lines)]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let mut shots_script_elements = link_table("shots_script_elements_link");
        shots_script_elements
            .col(
                ColumnDef::new(Alias::new("shot_id"))
                    .big_integer()
                    .not_null(),
            )
            .col(
                ColumnDef::new(Alias::new("script_element_id"))
                    .big_integer()
                    .not_null(),
            )
            .col(ColumnDef::new(Alias::new("link_role")).string().null())
            .col(
                ColumnDef::new(Alias::new("position"))
                    .integer()
                    .not_null()
                    .default(0),
            );
        cascade_fk(
            &mut shots_script_elements,
            "fk_shots_script_elements_link_shot_id",
            "shots_script_elements_link",
            "shot_id",
            "shots",
        );
        cascade_fk(
            &mut shots_script_elements,
            "fk_shots_script_elements_link_script_element_id",
            "shots_script_elements_link",
            "script_element_id",
            "script_elements",
        );
        m.create_table(shots_script_elements).await?;
        m.create_index(index(
            "uq_shots_script_elements_link_pair",
            "shots_script_elements_link",
            &["shot_id", "script_element_id"],
            true,
        ))
        .await?;
        m.create_index(index(
            "idx_shots_script_elements_link_script_element_id",
            "shots_script_elements_link",
            &["script_element_id"],
            false,
        ))
        .await?;

        let mut assets_shots = link_table("assets_shots_link");
        assets_shots
            .col(
                ColumnDef::new(Alias::new("asset_id"))
                    .big_integer()
                    .not_null(),
            )
            .col(
                ColumnDef::new(Alias::new("shot_id"))
                    .big_integer()
                    .not_null(),
            )
            .col(ColumnDef::new(Alias::new("cast_role")).string().null())
            .col(ColumnDef::new(Alias::new("notes")).text().null());
        cascade_fk(
            &mut assets_shots,
            "fk_assets_shots_link_asset_id",
            "assets_shots_link",
            "asset_id",
            "assets",
        );
        cascade_fk(
            &mut assets_shots,
            "fk_assets_shots_link_shot_id",
            "assets_shots_link",
            "shot_id",
            "shots",
        );
        m.create_table(assets_shots).await?;
        m.create_index(index(
            "uq_assets_shots_link_pair",
            "assets_shots_link",
            &["asset_id", "shot_id"],
            true,
        ))
        .await?;
        m.create_index(index(
            "idx_assets_shots_link_shot_id",
            "assets_shots_link",
            &["shot_id"],
            false,
        ))
        .await?;

        let mut asset_versions_shot_versions = link_table("asset_versions_shot_versions_link");
        asset_versions_shot_versions
            .col(
                ColumnDef::new(Alias::new("asset_version_id"))
                    .big_integer()
                    .not_null(),
            )
            .col(
                ColumnDef::new(Alias::new("shot_version_id"))
                    .big_integer()
                    .not_null(),
            )
            .col(ColumnDef::new(Alias::new("slot_name")).string().null())
            .col(ColumnDef::new(Alias::new("metadata_json")).json().null());
        cascade_fk(
            &mut asset_versions_shot_versions,
            "fk_asset_versions_shot_versions_link_asset_version_id",
            "asset_versions_shot_versions_link",
            "asset_version_id",
            "asset_versions",
        );
        cascade_fk(
            &mut asset_versions_shot_versions,
            "fk_asset_versions_shot_versions_link_shot_version_id",
            "asset_versions_shot_versions_link",
            "shot_version_id",
            "shot_versions",
        );
        m.create_table(asset_versions_shot_versions).await?;
        m.create_index(index(
            "uq_asset_versions_shot_versions_link_pair",
            "asset_versions_shot_versions_link",
            &["asset_version_id", "shot_version_id"],
            true,
        ))
        .await?;
        m.create_index(index(
            "idx_asset_versions_shot_versions_link_shot_version_id",
            "asset_versions_shot_versions_link",
            &["shot_version_id"],
            false,
        ))
        .await?;

        let mut shot_version_outputs_shot_versions =
            link_table("shot_version_outputs_shot_versions_link");
        shot_version_outputs_shot_versions
            .col(
                ColumnDef::new(Alias::new("shot_version_output_id"))
                    .big_integer()
                    .not_null(),
            )
            .col(
                ColumnDef::new(Alias::new("shot_version_id"))
                    .big_integer()
                    .not_null(),
            )
            .col(ColumnDef::new(Alias::new("slot_name")).string().not_null())
            .col(ColumnDef::new(Alias::new("metadata_json")).json().null());
        cascade_fk(
            &mut shot_version_outputs_shot_versions,
            "fk_shot_version_outputs_shot_versions_link_output_id",
            "shot_version_outputs_shot_versions_link",
            "shot_version_output_id",
            "shot_version_outputs",
        );
        cascade_fk(
            &mut shot_version_outputs_shot_versions,
            "fk_shot_version_outputs_shot_versions_link_shot_version_id",
            "shot_version_outputs_shot_versions_link",
            "shot_version_id",
            "shot_versions",
        );
        m.create_table(shot_version_outputs_shot_versions).await?;
        m.create_index(index(
            "uq_shot_version_outputs_shot_versions_link_pair",
            "shot_version_outputs_shot_versions_link",
            &["shot_version_output_id", "shot_version_id"],
            true,
        ))
        .await?;
        m.create_index(index(
            "idx_shot_version_outputs_shot_versions_link_shot_version_id",
            "shot_version_outputs_shot_versions_link",
            &["shot_version_id"],
            false,
        ))
        .await?;

        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        for table in [
            "shot_version_outputs_shot_versions_link",
            "asset_versions_shot_versions_link",
            "assets_shots_link",
            "shots_script_elements_link",
        ] {
            m.drop_table(Table::drop().table(Alias::new(table)).to_owned())
                .await?;
        }
        Ok(())
    }
}
