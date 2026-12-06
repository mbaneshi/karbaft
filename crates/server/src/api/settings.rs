use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    routing::get,
};
use ground_core::{ctx::Ctx, policy::Decision};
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
    require_read(&state, &user)?;
    Ok(Json(state.registry.schemas()))
}

async fn get_group(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(group): Path<String>,
) -> Result<Json<Value>, Problem> {
    require_read(&state, &user)?;
    let (value, version) = state.settings.get(&group).await?;
    Ok(Json(json!({ "value": value, "version": version })))
}

fn require_read(state: &AppState, user: &ground_core::auth::Actor) -> Result<(), Problem> {
    match state.policy.check(user, "settings:read") {
        Decision::Allow => Ok(()),
        Decision::Deny { .. } => Err(Problem::forbidden()),
    }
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
    let ctx = Ctx {
        actor: user,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
    };
    let out = state
        .commands
        .run(
            &ctx,
            "settings.update",
            json!({ "group": group, "value": body.value, "version": body.version }),
        )
        .await?;
    Ok(Json(out))
}
