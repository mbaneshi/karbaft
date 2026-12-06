use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    routing::get,
};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/schema", get(schema))
        .route("/settings/{group}", get(get_group).put(put_group))
}

async fn schema(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Value>, Problem> {
    if !user.can("settings:read") {
        return Err(Problem::forbidden());
    }
    Ok(Json(state.registry.schemas()))
}

async fn get_group(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(group): Path<String>,
) -> Result<Json<Value>, Problem> {
    if !user.can("settings:read") {
        return Err(Problem::forbidden());
    }
    let (value, version) = state.settings.get(&group).await?;
    Ok(Json(json!({ "value": value, "version": version })))
}

#[derive(Deserialize)]
struct PutBody {
    value: Value,
    version: i64,
}

async fn put_group(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(group): Path<String>,
    body: Result<Json<PutBody>, JsonRejection>,
) -> Result<Json<Value>, Problem> {
    let Json(body) = body?;
    let version = state
        .settings
        .put(&user, &group, body.value, body.version)
        .await?;
    Ok(Json(json!({ "version": version })))
}
