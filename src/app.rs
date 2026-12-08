use async_trait::async_trait;
use loco_rs::{
    app::{AppContext, Hooks, Initializer},
    bgworker::{BackgroundWorker, Queue},
    boot::{create_app, BootResult, StartMode},
    config::Config,
    controller::AppRoutes,
    db::truncate_table,
    environment::Environment,
    task::Tasks,
    Result,
};
use migration::Migrator;
use std::path::Path;

#[allow(unused_imports)]
use crate::{
    controllers, initializers,
    models::_entities::{
        action_usage_events, audio_tracks, camera_preset_versions, camera_presets, characters,
        files, folders, images, integrations, locations, production_events, projects,
        prompt_preset_versions, prompt_presets, render_adapter_configs, scene_version_audio_tracks,
        scene_version_characters, scene_version_images, scene_version_locations, scene_versions,
        scenes, script_elements, shot_version_audio_tracks, shot_version_characters,
        shot_version_images, shot_version_locations, shot_version_outputs,
        shot_version_outputs_shot_versions_link, shot_version_workflows, shot_versions, shots,
        shots_script_elements_link, storage_usage_snapshots,
    },
    workers::{downloader::DownloadWorker, render::RenderWorker},
};

pub struct App;
#[async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        env!("CARGO_CRATE_NAME")
    }

    fn app_version() -> String {
        format!(
            "{} ({})",
            env!("CARGO_PKG_VERSION"),
            option_env!("BUILD_SHA")
                .or(option_env!("GITHUB_SHA"))
                .unwrap_or("dev")
        )
    }

    async fn boot(
        mode: StartMode,
        environment: &Environment,
        config: Config,
    ) -> Result<BootResult> {
        create_app::<Self, Migrator>(mode, environment, config).await
    }

    async fn initializers(_ctx: &AppContext) -> Result<Vec<Box<dyn Initializer>>> {
        Ok(vec![Box::new(
            initializers::view_engine::ViewEngineInitializer,
        )])
    }

    fn routes(_ctx: &AppContext) -> AppRoutes {
        AppRoutes::with_default_routes() // controller routes below
            .add_route(controllers::assets::routes())
            .add_route(controllers::design::routes())
            .add_route(controllers::files::routes())
            .add_route(controllers::integrations::routes())
            .add_route(controllers::library::routes())
            .add_route(controllers::page::routes())
            .add_route(controllers::projects::routes())
            .add_route(controllers::scenes::routes())
            .add_route(controllers::scene_versions::routes())
            .add_route(controllers::shot_versions::routes())
            .add_route(controllers::workflows::routes())
    }
    async fn connect_workers(ctx: &AppContext, queue: &Queue) -> Result<()> {
        queue.register(DownloadWorker::build(ctx)).await?;
        queue.register(RenderWorker::build(ctx)).await?;
        Ok(())
    }

    #[allow(unused_variables)]
    fn register_tasks(_tasks: &mut Tasks) {
        // tasks-inject (do not remove)
    }
    async fn truncate(ctx: &AppContext) -> Result<()> {
        truncate_table(&ctx.db, action_usage_events::Entity).await?;
        truncate_table(&ctx.db, storage_usage_snapshots::Entity).await?;
        truncate_table(&ctx.db, production_events::Entity).await?;
        truncate_table(&ctx.db, integrations::Entity).await?;
        truncate_table(&ctx.db, render_adapter_configs::Entity).await?;
        truncate_table(&ctx.db, shot_version_outputs_shot_versions_link::Entity).await?;
        truncate_table(&ctx.db, shot_version_audio_tracks::Entity).await?;
        truncate_table(&ctx.db, shot_version_images::Entity).await?;
        truncate_table(&ctx.db, shot_version_locations::Entity).await?;
        truncate_table(&ctx.db, shot_version_characters::Entity).await?;
        truncate_table(&ctx.db, shot_version_workflows::Entity).await?;
        truncate_table(&ctx.db, files::Entity).await?;
        truncate_table(&ctx.db, folders::Entity).await?;
        truncate_table(&ctx.db, shots_script_elements_link::Entity).await?;
        truncate_table(&ctx.db, shot_version_outputs::Entity).await?;
        truncate_table(&ctx.db, shot_versions::Entity).await?;
        truncate_table(&ctx.db, shots::Entity).await?;
        truncate_table(&ctx.db, scene_version_audio_tracks::Entity).await?;
        truncate_table(&ctx.db, scene_version_images::Entity).await?;
        truncate_table(&ctx.db, scene_version_locations::Entity).await?;
        truncate_table(&ctx.db, scene_version_characters::Entity).await?;
        truncate_table(&ctx.db, scene_versions::Entity).await?;
        truncate_table(&ctx.db, prompt_preset_versions::Entity).await?;
        truncate_table(&ctx.db, prompt_presets::Entity).await?;
        truncate_table(&ctx.db, camera_preset_versions::Entity).await?;
        truncate_table(&ctx.db, camera_presets::Entity).await?;
        truncate_table(&ctx.db, script_elements::Entity).await?;
        truncate_table(&ctx.db, audio_tracks::Entity).await?;
        truncate_table(&ctx.db, images::Entity).await?;
        truncate_table(&ctx.db, locations::Entity).await?;
        truncate_table(&ctx.db, characters::Entity).await?;
        truncate_table(&ctx.db, scenes::Entity).await?;
        truncate_table(&ctx.db, projects::Entity).await?;
        Ok(())
    }
    async fn seed(_ctx: &AppContext, _base: &Path) -> Result<()> {
        Ok(())
    }
}
