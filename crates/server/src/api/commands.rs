use crate::{api::auth::CurrentUser, app::AppState};
use axum::{Json, Router, extract::State, routing::get};
use serde_json::Value;

pub fn routes() -> Router<AppState> {
    Router::new().route("/commands", get(list))
}

/// Every command an actor could run: the seed of the future MCP tool list.
async fn list(State(state): State<AppState>, CurrentUser(_): CurrentUser) -> Json<Value> {
    Json(state.commands.list())
}
