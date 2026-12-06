use crate::{
    admin, api,
    live::{Live, spawn_reloader},
    public,
    render::Renderer,
};
use axum::Router;
use ground_core::{
    config::Config,
    db,
    events::Bus,
    settings::{Registry, SettingsStore, site::SiteSettings},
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
}

pub async fn build_app(config: Config) -> anyhow::Result<(Router, AppState)> {
    let pool = db::open(&config.data_dir).await?;
    let mut registry = Registry::new();
    registry.register::<SiteSettings>();
    let registry = Arc::new(registry);
    let bus = Bus::new();
    let settings = Arc::new(SettingsStore::new(
        pool.clone(),
        registry.clone(),
        bus.clone(),
    ));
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
    };
    let app = Router::new()
        .merge(api::api_router())
        .merge(admin::admin_router())
        .merge(public::public_router())
        .with_state(state.clone());
    Ok((app, state))
}
