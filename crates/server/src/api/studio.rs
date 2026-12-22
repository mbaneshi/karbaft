//! The studio's pictures over HTTP (#617), under `/v1/studio`. The document
//! and its edits are the module's (`studio_composition.*` commands); this
//! file is only the glue a module cannot hold: drawing on a blocking thread
//! and writing to the site's own storage.
//!
//! | Route | |
//! |---|---|
//! | `GET /studio/compositions/{id}/pages/{page}/preview` | the PNG of one page of the stored composition |
//! | `POST /studio/compositions/{id}/export` | every page stored as a file; `{id, version, files: [{id, page, filename, size_bytes}]}` |
//!
//! **One picture.** Both routes draw through `PageRenderer::render_page` of
//! the studio crate, so an exported page is the page the preview showed.
//! **Who:** the preview needs `studio_composition:read`, the export
//! `studio_composition:write`. **Where files go:** the site's storage,
//! subject `site`, kind `file`; nothing is fetched and nothing is sent
//! anywhere else. The answer carries file ids, never an address.
//! **Log:** `studio_composition.exported` with the version and the number of
//! pages; no title and no text.

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem, storage::problem};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use karb_core::{
    auth::Actor,
    ctx::Ctx,
    eventlog::{self, NewEvent},
    policy::Decision,
    storage::{Kind, SITE_SUBJECT, Scope},
};
use karb_module_studio::{
    Composition, PageRenderer, RenderError, TYPE, TakumiRenderer, render_all,
};
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/studio/compositions/{id}/pages/{page}/preview",
            get(preview),
        )
        .route("/studio/compositions/{id}/export", post(export))
}

/// The stored composition and its version, for a caller holding `perm`.
/// Permission first, so a caller without it learns nothing about ids.
async fn load(
    state: &AppState,
    user: &Actor,
    perm: &str,
    id: &str,
) -> Result<(Composition, i64), Problem> {
    let def = state
        .modules
        .entity(TYPE)
        .ok_or_else(Problem::entity_not_found)?;
    if let Decision::Deny { .. } = state.policy.check(user, perm) {
        return Err(Problem::forbidden());
    }
    if !state.modules.is_enabled(&def.module) {
        return Err(Problem::module_disabled());
    }
    let row = state
        .entities
        .get(&def, id)
        .await
        .map_err(|e| Problem::internal(&e))?
        .ok_or_else(Problem::entity_not_found)?;
    let composition = serde_json::from_value(row["data"]["document"].clone())
        .map_err(|_| Problem::internal(&anyhow::anyhow!("stored composition does not parse")))?;
    Ok((composition, row["version"].as_i64().unwrap_or_default()))
}

fn render_problem(e: RenderError) -> Problem {
    let status = match e {
        RenderError::NoSuchPage { .. } => StatusCode::NOT_FOUND,
        RenderError::Engine(_) => {
            return Problem::internal(&anyhow::anyhow!("studio render: {e}"));
        }
        _ => StatusCode::UNPROCESSABLE_ENTITY,
    };
    Problem::new(status, e.code(), e.to_string())
}

/// Drawing is CPU work: off the async threads.
async fn draw<T: Send + 'static>(
    work: impl FnOnce(&TakumiRenderer) -> Result<T, RenderError> + Send + 'static,
) -> Result<T, Problem> {
    tokio::task::spawn_blocking(move || work(TakumiRenderer::shared()))
        .await
        .map_err(|e| Problem::internal(&e.into()))?
        .map_err(render_problem)
}

async fn preview(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path((id, page)): Path<(String, u32)>,
) -> Result<Response, Problem> {
    let (composition, _) = load(&state, &user, &format!("{TYPE}:read"), &id).await?;
    let png = draw(move |r| r.render_page(&composition, page)).await?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/png"),
            // The picture follows every edit; the address does not change.
            (header::CACHE_CONTROL, "private, no-store"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        png,
    )
        .into_response())
}

async fn export(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, Problem> {
    let (composition, version) = load(&state, &user, &format!("{TYPE}:write"), &id).await?;
    // Every page is drawn before anything is stored: a page that cannot be
    // drawn leaves no file behind.
    let pages = draw(move |r| render_all(r, &composition)).await?;
    let ctx = Ctx {
        lang: None,
        actor: user,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    // On its own task: a client that hangs up must not leave half an export.
    tokio::spawn(store(state, ctx, id, version, pages))
        .await
        .map_err(|e| Problem::internal(&e.into()))?
        .map(Json)
}

async fn store(
    state: AppState,
    ctx: Ctx,
    id: String,
    version: i64,
    pages: Vec<Vec<u8>>,
) -> Result<Value, Problem> {
    let now = karb_core::clock::Clock::now(state.clock.as_ref());
    let total: u64 = pages.iter().map(|p| p.len() as u64).sum();
    state
        .files
        .check_site_cap(state.config.storage.site_cap_bytes, total, now)
        .await?;
    let storage = &state.files.storage;
    let mut files = Vec::with_capacity(pages.len());
    let mut failed = None;
    for (page, png) in pages.into_iter().enumerate() {
        let filename = format!("carousel-{:02}.png", page + 1);
        match storage
            .put_small(&ctx, SITE_SUBJECT, Kind::File, &filename, "image/png", png)
            .await
        {
            Ok(f) => files.push(json!({
                "id": f.id, "page": page, "filename": f.filename, "size_bytes": f.size_bytes,
            })),
            Err(e) => {
                failed = Some(e);
                break;
            }
        }
    }
    if let Some(e) = failed {
        // All or nothing: the pages already stored go again.
        for f in &files {
            if let Some(fid) = f["id"].as_str() {
                let _ = storage.delete(&ctx, fid, Scope::All).await;
            }
        }
        return Err(problem(e));
    }
    let logged = async {
        let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;
        eventlog::append(
            &mut tx,
            &ctx,
            None,
            NewEvent {
                entity_type: TYPE,
                entity_id: &id,
                event: "studio_composition.exported",
                before: None,
                after: Some(json!({"version": version, "pages": files.len()})),
                changed: None,
            },
        )
        .await?;
        tx.commit().await?;
        anyhow::Ok(())
    };
    logged.await.map_err(|e| Problem::internal(&e))?;
    Ok(json!({"id": id, "version": version, "files": files}))
}
