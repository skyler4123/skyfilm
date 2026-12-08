#![allow(elided_lifetimes_in_paths)]
#![allow(clippy::wildcard_imports)]
pub use sea_orm_migration::prelude::*;
mod helpers;
mod m20261202_000002_projects_and_scenes;
mod m20261202_000003_assets_and_versions;
mod m20261202_000004_script_elements;
mod m20261202_000005_camera_presets;
mod m20261202_000006_prompt_presets;
mod m20261202_000007_shots_and_versions;
mod m20261202_000008_shot_version_outputs;
mod m20261202_000009_links;
mod m20261202_000010_platform_metering;

mod m20261203_130755_folders;
mod m20261203_130851_files;
mod m20261205_000001_shot_version_folders;
mod m20261206_152927_integrations;
mod m20261208_000001_library_and_workflows;
mod m20261208_000002_remove_generic_assets;
pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261202_000002_projects_and_scenes::Migration),
            Box::new(m20261202_000003_assets_and_versions::Migration),
            Box::new(m20261202_000004_script_elements::Migration),
            Box::new(m20261202_000005_camera_presets::Migration),
            Box::new(m20261202_000006_prompt_presets::Migration),
            Box::new(m20261202_000007_shots_and_versions::Migration),
            Box::new(m20261202_000008_shot_version_outputs::Migration),
            Box::new(m20261202_000009_links::Migration),
            Box::new(m20261202_000010_platform_metering::Migration),
            Box::new(m20261203_130755_folders::Migration),
            Box::new(m20261203_130851_files::Migration),
            Box::new(m20261205_000001_shot_version_folders::Migration),
            Box::new(m20261206_152927_integrations::Migration),
            Box::new(m20261208_000001_library_and_workflows::Migration),
            Box::new(m20261208_000002_remove_generic_assets::Migration),
            // inject-above (do not remove this comment)
        ]
    }
}
