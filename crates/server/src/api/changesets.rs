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
    http::{HeaderValue, header},
    response::Response,
    routing::{get, post},
};
use karb_core::{auth::Actor, ctx::Ctx, policy::Decision, settings::SettingsGroup};
use karb_pages::settings::theme::ThemeGroup;
use karb_theme::settings::ThemeSettings;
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
    let mut items: Vec<Value> = items.iter().map(|view| json!(view)).collect();
    mark_from_file(&state, &mut items).await?;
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
    let mut one = [json!(view)];
    mark_from_file(&state, &mut one).await?;
    let [view] = one;
    Ok(Json(view))
}

/// `from_file` on each: whether an attached file had a part in it, so the
/// approver is told.
async fn mark_from_file(state: &AppState, views: &mut [Value]) -> Result<(), Problem> {
    let ids: Vec<String> = views
        .iter()
        .filter_map(|v| v["id"].as_str().map(str::to_owned))
        .collect();
    let found = state
        .assistant
        .from_a_file(&ids)
        .await
        .map_err(|e| Problem::internal(&e))?;
    for view in views {
        view["from_file"] = json!(view["id"].as_str().is_some_and(|id| found.contains(id)));
    }
    Ok(())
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
        .find(|s| s.group == ThemeGroup::GROUP)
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
    let mut res = render_page(&state, &page, &FormState::default(), true, theme.as_ref()).await;
    // The live page takes what its form sends: a preview's form sends nothing.
    res.headers_mut().insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("form-action 'none'"),
    );
    Ok(res)
}
