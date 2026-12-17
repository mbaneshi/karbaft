//! Changesets over HTTP: list and read (with fresh page changes), approve and
//! reject (through `Commands::run`), and the private preview of a page.

use crate::{
    api::auth::CurrentUser,
    app::AppState,
    problem::Problem,
    public::{FormState, load_page_by_id, render_page},
};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    response::Response,
    routing::{get, post},
};
use karb_core::{
    auth::Actor, ctx::Ctx, policy::Decision, settings::SettingsGroup, site::theme::ThemeSettings,
};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/changesets", get(list))
        .route("/changesets/{id}", get(read))
        .route("/changesets/{id}/approve", post(approve))
        .route("/changesets/{id}/reject", post(reject))
        .route("/changesets/{id}/preview/{page_id}", get(preview))
}

fn require(state: &AppState, user: &Actor, perm: &str) -> Result<(), Problem> {
    match state.policy.check(user, perm) {
        Decision::Allow => Ok(()),
        Decision::Deny { .. } => Err(Problem::forbidden()),
    }
}

#[derive(Deserialize)]
struct ListQuery {
    status: Option<String>,
}

/// `{items: [ChangesetView]}`, newest first.
async fn list(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Query(q): Query<ListQuery>,
) -> Result<Json<Value>, Problem> {
    require(&state, &user, "changeset:read")?;
    let items = state
        .changesets
        .list(q.status.as_deref())
        .await
        .map_err(|e| Problem::internal(&e))?;
    Ok(Json(json!({ "items": items })))
}

async fn read(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, Problem> {
    require(&state, &user, "changeset:read")?;
    let view = state
        .changesets
        .get(&id)
        .await
        .map_err(|e| Problem::internal(&e))?
        .ok_or_else(Problem::changeset_not_found)?;
    Ok(Json(json!(view)))
}

async fn decide(
    state: AppState,
    user: Actor,
    command: &str,
    id: String,
) -> Result<Json<Value>, Problem> {
    let ctx = Ctx {
        lang: None,
        actor: user,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    Ok(Json(
        state
            .commands
            .run(&ctx, command, json!({ "id": id }))
            .await?,
    ))
}

async fn approve(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, Problem> {
    decide(state, user, "changeset.approve", id).await
}

async fn reject(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, Problem> {
    decide(state, user, "changeset.reject", id).await
}

/// The page as approval would leave it, rendered with the preview banner
/// and with the changeset's draft theme when it changes the theme (the
/// same renderer as the live site, so preview equals publish). A changeset
/// that changes only the theme previews any stored page by id. 404
/// `changeset.not_found` when the changeset neither changes this page nor
/// the theme.
async fn preview(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path((id, page_id)): Path<(String, String)>,
) -> Result<Response, Problem> {
    require(&state, &user, "page:read")?;
    let view = state
        .changesets
        .get(&id)
        .await
        .map_err(|e| Problem::internal(&e))?
        .ok_or_else(Problem::changeset_not_found)?;
    let theme: Option<ThemeSettings> = view
        .settings
        .iter()
        .find(|s| s.group == ThemeSettings::GROUP)
        .map(|s| serde_json::from_value(s.after.clone()))
        .transpose()
        .map_err(|e| Problem::internal(&e.into()))?;
    let page = match view.changes.into_iter().find(|c| c.page_id == page_id) {
        Some(change) => change.after,
        None if theme.is_some() => load_page_by_id(&state, &page_id)
            .await
            .map_err(|e| Problem::internal(&e))?
            .ok_or_else(Problem::changeset_not_found)?,
        None => return Err(Problem::changeset_not_found()),
    };
    Ok(render_page(&state, &page, &FormState::default(), true, theme.as_ref()).await)
}
