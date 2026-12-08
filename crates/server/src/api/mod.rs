pub mod agent;
pub mod analytics;
pub mod auth;
pub mod changesets;
pub mod commands;
pub mod entities;
pub mod modules;
pub mod outbox;
pub mod settings;
pub mod wallet;

use crate::app::AppState;
use axum::{Router, middleware};

/// All `/v1` routes. Later tasks merge public and admin routes alongside.
pub fn api_router() -> Router<AppState> {
    Router::new().nest(
        "/v1",
        auth::routes()
            .merge(analytics::routes())
            .merge(agent::routes())
            .merge(changesets::routes())
            .merge(settings::routes())
            .merge(commands::routes())
            .merge(modules::routes())
            .merge(entities::routes())
            .merge(crate::pay::api_routes())
            .merge(wallet::routes())
            .merge(outbox::routes())
            .layer(middleware::from_fn(crate::origin::same_origin)),
    )
}
