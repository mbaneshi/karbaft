pub mod auth;
pub mod commands;
pub mod settings;

use crate::app::AppState;
use axum::Router;

/// All `/v1` routes. Later tasks merge public and admin routes alongside.
pub fn api_router() -> Router<AppState> {
    Router::new().nest(
        "/v1",
        auth::routes()
            .merge(settings::routes())
            .merge(commands::routes()),
    )
}
