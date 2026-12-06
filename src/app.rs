use async_trait::async_trait;
use loco_rs::{
    app::{AppContext, Hooks, Initializer},
    bgworker::{BackgroundWorker, Queue},
    boot::{create_app, BootResult, StartMode},
    config::Config,
    controller::AppRoutes,
    db::{self, truncate_table},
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
        action_usage_events, asset_versions, asset_versions_shot_versions_link, assets,
        assets_shots_link, camera_preset_versions, camera_presets, files, folders, integrations,
        organization_memberships, organizations, production_events, projects,
        prompt_preset_versions, prompt_presets, render_adapter_configs, scenes, script_elements,
        shot_version_outputs, shot_version_outputs_shot_versions_link, shot_versions, shots,
        shots_script_elements_link, storage_usage_snapshots, users,
    },
    tasks,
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
        Ok(vec![
            Box::new(initializers::init::InitInitializer),
            Box::new(initializers::view_engine::ViewEngineInitializer),
        ])
    }

    fn routes(_ctx: &AppContext) -> AppRoutes {
        AppRoutes::with_default_routes() // controller routes below
            .add_route(controllers::assets::routes())
            .add_route(controllers::auth::routes())
            .add_route(controllers::design::routes())
            .add_route(controllers::files::routes())
            .add_route(controllers::integrations::routes())
            .add_route(controllers::page::routes())
            .add_route(controllers::projects::routes())
            .add_route(controllers::scenes::routes())
            .add_route(controllers::session::routes())
            .add_route(controllers::shot_versions::routes())
    }
    async fn connect_workers(ctx: &AppContext, queue: &Queue) -> Result<()> {
        queue.register(DownloadWorker::build(ctx)).await?;
        queue.register(RenderWorker::build(ctx)).await?;
        Ok(())
    }

    #[allow(unused_variables)]
    fn register_tasks(tasks: &mut Tasks) {
        // tasks-inject (do not remove)
        tasks.register(tasks::user_create::UserCreate);
        tasks.register(tasks::user_delete::UserDelete);
    }
    async fn truncate(ctx: &AppContext) -> Result<()> {
        truncate_table(&ctx.db, action_usage_events::Entity).await?;
        truncate_table(&ctx.db, storage_usage_snapshots::Entity).await?;
        truncate_table(&ctx.db, production_events::Entity).await?;
        truncate_table(&ctx.db, integrations::Entity).await?;
        truncate_table(&ctx.db, render_adapter_configs::Entity).await?;
        truncate_table(&ctx.db, shot_version_outputs_shot_versions_link::Entity).await?;
        truncate_table(&ctx.db, asset_versions_shot_versions_link::Entity).await?;
        truncate_table(&ctx.db, assets_shots_link::Entity).await?;
        truncate_table(&ctx.db, files::Entity).await?;
        truncate_table(&ctx.db, folders::Entity).await?;
        truncate_table(&ctx.db, shots_script_elements_link::Entity).await?;
        truncate_table(&ctx.db, shot_version_outputs::Entity).await?;
        truncate_table(&ctx.db, shot_versions::Entity).await?;
        truncate_table(&ctx.db, shots::Entity).await?;
        truncate_table(&ctx.db, prompt_preset_versions::Entity).await?;
        truncate_table(&ctx.db, prompt_presets::Entity).await?;
        truncate_table(&ctx.db, camera_preset_versions::Entity).await?;
        truncate_table(&ctx.db, camera_presets::Entity).await?;
        truncate_table(&ctx.db, script_elements::Entity).await?;
        truncate_table(&ctx.db, asset_versions::Entity).await?;
        truncate_table(&ctx.db, assets::Entity).await?;
        truncate_table(&ctx.db, scenes::Entity).await?;
        truncate_table(&ctx.db, projects::Entity).await?;
        truncate_table(&ctx.db, organization_memberships::Entity).await?;
        truncate_table(&ctx.db, organizations::Entity).await?;
        truncate_table(&ctx.db, users::Entity).await?;
        Ok(())
    }
    async fn seed(ctx: &AppContext, base: &Path) -> Result<()> {
        db::seed::<users::ActiveModel>(&ctx.db, &base.join("users.yaml").display().to_string())
            .await?;
        Ok(())
    }
}
