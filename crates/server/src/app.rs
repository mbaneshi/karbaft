use crate::api;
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
    let state = AppState {
        pool,
        settings,
        registry,
        bus,
        config: Arc::new(config),
    };
    let app = Router::new()
        .merge(api::api_router())
        .with_state(state.clone());
    Ok((app, state))
}
