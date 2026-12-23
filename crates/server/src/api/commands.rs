use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    routing::{get, post},
};
use karb_core::ctx::Ctx;
use serde_json::Value;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/commands", get(list))
        .route("/commands/{name}", post(run))
}

/// Every command an actor could run: the seed of the future MCP tool list.
async fn list(State(state): State<AppState>, CurrentUser(user): CurrentUser) -> Json<Value> {
    Json(state.commands.list_for(&user))
}

/// The body is the command's input. Policy and autonomy are decided by the
/// registry before the input's shape is looked at.
async fn run(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(name): Path<String>,
    body: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Problem> {
    let Json(input) = body?;
    let ctx = Ctx {
        lang: None,
        actor: user,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    // The one door a person makes a key through. The module cannot see which
    // record types have a public rule; the server can.
    #[cfg(feature = "mcp")]
    if name == "mcp.key.create" {
        crate::api::keyed::check_new_key(&state, &input)?;
    }
    Ok(Json(state.commands.run(&ctx, &name, input).await?))
}
