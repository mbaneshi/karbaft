//! The studio's pictures over HTTP (#617), under `/v1/studio`. The document
//! and its edits are the module's (`studio_composition.*` commands); this
//! file is only the glue a module cannot hold: drawing on a blocking thread
//! and writing to the site's own storage.
//!
//! | Route | |
//! |---|---|
//! | `GET /studio/compositions/{id}/pages/{page}/preview` | the PNG of one page of the stored composition; `304` for an `If-None-Match` that still holds |
//! | `POST /studio/compositions/{id}/export` | every page stored as a file; `{id, version, files: [{id, page, filename, size_bytes}]}` |
//!
//! **One picture.** Both routes draw through `PageRenderer::render_page` of
//! the studio crate, so an exported page is the page the preview showed.
//! **Who:** the preview needs `studio_composition:read`; the export needs
//! `studio_composition:write` and `storage:write`, as writing a file does.
//! **Where files go:** the site's storage, subject `site`, kind `file`;
//! nothing is fetched and nothing is sent anywhere else. The answer carries
//! file ids, never an address.
//! **Bounded work.** At most [`DRAW_SLOTS`] pages are drawn at a time in the
//! process; a request waits [`DRAW_WAIT`] for a slot and [`DRAW_TIME`] for
//! its picture. A preview carries an `ETag` of the record's version, so a
//! page that did not change is not drawn again. An export draws and stores
//! one page at a time.
//! **All or nothing.** If a page cannot be drawn or stored, the pages
//! already stored are deleted. If one of those cannot be deleted either, the
//! error names the ids that were left (`studio.export.partial`).
//! **Log:** `studio_composition.exported` with the version and the number of
//! pages; no title and no text.

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem, storage::problem};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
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
    Composition, PageRenderer, RENDER_REVISION, RenderError, TYPE, TakumiRenderer,
};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;

/// Pages drawn at the same time in the whole process (CPU and memory budget).
pub const DRAW_SLOTS: usize = 2;
/// How long a request waits for a slot before it is told to come back.
pub const DRAW_WAIT: Duration = Duration::from_secs(10);
/// How long a request waits for its own picture.
pub const DRAW_TIME: Duration = Duration::from_secs(20);

fn gate() -> Arc<Semaphore> {
    static GATE: std::sync::OnceLock<Arc<Semaphore>> = std::sync::OnceLock::new();
    GATE.get_or_init(|| Arc::new(Semaphore::new(DRAW_SLOTS)))
        .clone()
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/studio/compositions/{id}/pages/{page}/preview",
            get(preview),
        )
        .route("/studio/compositions/{id}/export", post(export))
}

/// The stored composition and its version, for a caller holding every
/// permission in `perms`. Permission first, so a caller without it learns
/// nothing about ids.
async fn load(
    state: &AppState,
    user: &Actor,
    perms: &[&str],
    id: &str,
) -> Result<(Composition, i64), Problem> {
    let def = state
        .modules
        .entity(TYPE)
        .ok_or_else(Problem::entity_not_found)?;
    for perm in perms {
        if let Decision::Deny { .. } = state.policy.check(user, perm) {
            return Err(Problem::forbidden());
        }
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

fn busy() -> Problem {
    Problem::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "studio.render.busy",
        "the renderer is busy; try again shortly",
    )
}

/// One page, drawn off the async threads, inside the process-wide bound.
/// The slot belongs to the drawing itself: a request that stops waiting
/// does not free it early.
async fn draw(composition: Arc<Composition>, page: u32) -> Result<Vec<u8>, Problem> {
    let slot = tokio::time::timeout(DRAW_WAIT, gate().acquire_owned())
        .await
        .map_err(|_| busy())?
        .map_err(|e| Problem::internal(&e.into()))?;
    let work = tokio::task::spawn_blocking(move || {
        let _slot = slot;
        TakumiRenderer::shared().render_page(&composition, page)
    });
    tokio::time::timeout(DRAW_TIME, work)
        .await
        .map_err(|_| busy())?
        .map_err(|e| Problem::internal(&e.into()))?
        .map_err(render_problem)
}

/// The tag of one page's picture: the record's version, the page and the
/// renderer's revision. The picture is a pure function of the three.
fn etag(version: i64, page: u32) -> String {
    format!("\"v{version}-p{page}-r{RENDER_REVISION}\"")
}

/// The headers every preview answer carries. `no-cache` makes the browser
/// ask again with the tag instead of trusting its copy: the address of a
/// page does not change when the page does.
fn preview_headers(tag: &str) -> [(header::HeaderName, HeaderValue); 3] {
    [
        (
            header::ETAG,
            HeaderValue::from_str(tag).unwrap_or(HeaderValue::from_static("\"\"")),
        ),
        (
            header::CACHE_CONTROL,
            HeaderValue::from_static("private, no-cache"),
        ),
        (
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ),
    ]
}

async fn preview(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path((id, page)): Path<(String, u32)>,
    headers: HeaderMap,
) -> Result<Response, Problem> {
    let (composition, version) = load(&state, &user, &[&format!("{TYPE}:read")], &id).await?;
    let tag = etag(version, page);
    let held = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.split(',').any(|t| t.trim() == tag));
    if held {
        return Ok((StatusCode::NOT_MODIFIED, preview_headers(&tag)).into_response());
    }
    let png = draw(Arc::new(composition), page).await?;
    Ok((
        preview_headers(&tag),
        [(header::CONTENT_TYPE, "image/png")],
        png,
    )
        .into_response())
}

async fn export(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, Problem> {
    let perms = [&format!("{TYPE}:write") as &str, "storage:write"];
    let (composition, version) = load(&state, &user, &perms, &id).await?;
    let ctx = Ctx {
        lang: None,
        actor: user,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    // On its own task: a client that hangs up must not leave half an export.
    tokio::spawn(store(state, ctx, id, version, Arc::new(composition)))
        .await
        .map_err(|e| Problem::internal(&e.into()))?
        .map(Json)
}

/// A file name that tells one export from another: the record (the end of
/// its id), its version and the page, counted from 1.
fn filename(id: &str, version: i64, page: usize) -> String {
    let tail: String = id
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .rev()
        .take(8)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("carousel-{tail}-v{version}-{:02}.png", page + 1)
}

/// Draws and stores page after page, so one picture is in memory at a time.
async fn store(
    state: AppState,
    ctx: Ctx,
    id: String,
    version: i64,
    composition: Arc<Composition>,
) -> Result<Value, Problem> {
    let pages = composition.page_count();
    if pages == 0 {
        // The real reason (not paged, no canvas), else "no page 0".
        return Err(match composition.page_look(0) {
            Err(e) => render_problem(e),
            Ok(_) => render_problem(RenderError::NoSuchPage { page: 0, pages }),
        });
    }
    let storage = &state.files.storage;
    let cap = state.config.storage.site_cap_bytes;
    let mut files: Vec<Value> = Vec::with_capacity(pages as usize);
    let mut failed = None;
    for page in 0..pages {
        let one = async {
            let png = draw(composition.clone(), page).await?;
            let now = karb_core::clock::Clock::now(state.clock.as_ref());
            state
                .files
                .check_site_cap(cap, png.len() as u64, now)
                .await?;
            let name = filename(&id, version, page as usize);
            storage
                .put_small(&ctx, SITE_SUBJECT, Kind::File, &name, "image/png", png)
                .await
                .map_err(problem)
        };
        match one.await {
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
        let mut left = Vec::new();
        for f in &files {
            let fid = f["id"].as_str().unwrap_or_default();
            if storage.delete(&ctx, fid, Scope::All).await.is_err() {
                left.push(fid.to_owned());
            }
        }
        if left.is_empty() {
            return Err(e);
        }
        // The caller must know what is still in storage: ids, nothing else.
        tracing::warn!(left = left.len(), "studio export: stored pages left behind");
        return Err(Problem::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "studio.export.partial",
            format!(
                "the export failed and these stored files could not be removed: {}",
                left.join(", ")
            ),
        ));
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
