use crate::{
    admin, api, health,
    live::{Live, spawn_reloader},
    public,
    render::Renderer,
};
use axum::Router;
use ground_core::{
    auth::PasswordGate,
    clock::{Clock, SystemClock},
    command::Commands,
    config::Config,
    db,
    entity::EntityStore,
    events::Bus,
    ids::{IdGen, UuidV7},
    module::{Capabilities, Module, ModuleRegistry},
    policy::{Policy, RolePolicy},
    settings::{Registry, SettingsStore, commands::UpdateSettings, site::SiteSettings},
    site::{SiteModule, theme::ThemeTokens},
};
use sqlx::SqlitePool;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub settings: Arc<SettingsStore>,
    pub registry: Arc<Registry>,
    pub bus: Bus,
    pub config: Arc<Config>,
    pub live: Arc<Live>,
    pub renderer: Arc<Renderer>,
    pub commands: Arc<Commands>,
    pub policy: Arc<dyn Policy>,
    pub clock: Arc<dyn Clock>,
    pub ids: Arc<dyn IdGen>,
    pub passwords: PasswordGate,
    pub modules: Arc<ModuleRegistry>,
    pub entities: EntityStore,
}

pub async fn build_app(config: Config) -> anyhow::Result<(Router, AppState)> {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(ground_modules::all());
    build_app_with(config, modules, Capabilities::default()).await
}

/// The test seam: the module list and capabilities are injected.
pub async fn build_app_with(
    config: Config,
    modules: Vec<Box<dyn Module>>,
    caps: Capabilities,
) -> anyhow::Result<(Router, AppState)> {
    let pool = db::open(&config.data_dir).await?;
    let mut registry = Registry::new();
    registry.register::<SiteSettings>();
    registry.register::<ThemeTokens>();
    let bus = Bus::new();
    let policy: Arc<dyn Policy> = Arc::new(RolePolicy);
    let mut commands = Commands::new(policy.clone());
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let ids: Arc<dyn IdGen> = Arc::new(UuidV7);
    let modules = ModuleRegistry::build(
        modules,
        pool.clone(),
        &mut registry,
        &mut commands,
        &caps,
        clock.clone(),
        ids.clone(),
        bus.clone(),
    )
    .await?;
    let registry = Arc::new(registry);
    let settings = Arc::new(SettingsStore::new(
        pool.clone(),
        registry.clone(),
        bus.clone(),
    ));
    commands.register(UpdateSettings::new((*settings).clone()));
    let entities = EntityStore::new(pool.clone(), bus.clone());
    let live = Live::load(&settings).await?;
    spawn_reloader(live.clone(), settings.clone(), &bus);
    let renderer = Arc::new(Renderer::new(Some(config.data_dir.join("themes/active"))));
    let state = AppState {
        pool,
        settings,
        registry,
        bus,
        config: Arc::new(config),
        live,
        renderer,
        commands: Arc::new(commands),
        policy,
        clock,
        ids,
        passwords: PasswordGate::standard(),
        modules: Arc::new(modules),
        entities,
    };
    let app = Router::new()
        .merge(api::api_router())
        .merge(admin::admin_router())
        .merge(health::health_router())
        .merge(public::public_router())
        .with_state(state.clone());
    Ok((app, state))
}
