use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    routing::get,
};
use karb_core::{ctx::Ctx, policy::Decision};
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/schema", get(schema))
        .route("/settings/{group}", get(get_group).put(put_group))
        .route("/settings/theme/revisions", get(theme_revisions))
}

async fn schema(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Value>, Problem> {
    // Only the groups the person may read: without `settings:read` the list
    // is empty, and the dashboard's frame still draws.
    Ok(Json(match require_read(&state, &user) {
        Ok(()) => state.registry.schemas(),
        Err(_) => json!({ "groups": [] }),
    }))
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

async fn theme_revisions(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Value>, Problem> {
    require_read(&state, &user)?;
    let items = state.settings.revisions("theme").await?;
    Ok(Json(json!({ "items": items })))
}

fn require_read(state: &AppState, user: &karb_core::auth::Actor) -> Result<(), Problem> {
    match state.policy.check(user, "settings:read") {
        Decision::Allow => Ok(()),
        Decision::Deny { .. } => Err(Problem::forbidden()),
    }
}

/// The body goes to the command as raw JSON: authorization is decided before
/// its shape is looked at, so a caller without `settings:write` gets 403 for any body.
async fn put_group(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(group): Path<String>,
    body: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Problem> {
    let Json(body) = body?;
    let ctx = Ctx {
        lang: None,
        actor: user,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let input = json!({
        "group": group,
        "value": body.get("value"),
        "version": body.get("version"),
    });
    let out = state.commands.run(&ctx, "settings.update", input).await?;
    Ok(Json(out))
}
