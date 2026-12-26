//! The studio's pictures over HTTP (#617), under `/v1/studio`. The document
//! and its edits are the module's (`studio_composition.*` commands); this
//! file is only the glue a module cannot hold: drawing on a blocking thread
//! and writing to the site's own storage.
//!
//! | Route | |
//! |---|---|
//! | `GET /studio/compositions/{id}/pages/{page}/preview` | the PNG of one page of the stored composition; `304` for an `If-None-Match` of a page that still looks the same |
//! | `GET /studio/templates/tip/starter` | `{trade, document}` of a new five-page `tip` carousel; writes nothing |
//! | `POST /studio/compositions/{id}/export` | every page stored as a file; `{id, version, files: [{id, page, filename, size_bytes}]}` |
//!
//! **One picture.** Both routes draw through `PageRenderer::render_page` of
//! the studio crate, so an exported page is the page the preview showed.
//! **Who:** the preview needs `studio_composition:read`; the export needs
//! `studio_composition:write` and `storage:write`, as writing a file does.
//! **Where files go:** the site's storage, subject `site`, kind `file`;
//! nothing is fetched and nothing is sent anywhere else. The answer carries
//! file ids, never an address.
//! **One place to draw.** Previews and exports share one [`DrawQueue`]: one
//! page is drawn at a time in the process, and an export keeps its turn while
//! the store decodes and writes that page. The rest wait in arrival order for
//! [`DRAW_WAIT`], then get `server.busy` (429). A request that goes away does not
//! free the turn while its drawing still runs. A preview's `ETag` is made
//! from what the page draws, so an edit of one page leaves the tags of the
//! others, and an unchanged page is answered without drawing.
//! **Template pages** take the site's name, address, logo, fonts and colours
//! as they are when drawn (`studio_brand`); they are not stored in the
//! composition.
//! **All or nothing.** If a page cannot be drawn or stored, the pages
//! already stored are deleted. If one of those cannot be deleted either, the
//! error names the ids that were left (`studio.export.partial`).
//! **Log:** `studio_composition.exported` with the version and the number of
//! pages; no title and no text.

use crate::{
    api::auth::CurrentUser, app::AppState, problem::Problem, storage::problem, studio_brand,
};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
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
    Brand, Canvas, Composition, PageRenderer, RENDER_REVISION, RenderError, TYPE, TakumiRenderer,
    starter_tip, trade_of_pack,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::sync::{Arc, LazyLock};
use std::time::Duration;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

/// How long a request waits for its turn to draw.
pub const DRAW_WAIT: Duration = Duration::from_secs(5);
/// How long a request waits for its own picture.
pub const DRAW_TIME: Duration = Duration::from_secs(20);

/// The queue in front of the renderer: one turn at a time, in arrival order.
pub struct DrawQueue {
    slot: Arc<Semaphore>,
    wait: Duration,
    time: Duration,
}

static QUEUE: LazyLock<DrawQueue> = LazyLock::new(|| DrawQueue::new(DRAW_WAIT, DRAW_TIME));

impl DrawQueue {
    fn new(wait: Duration, time: Duration) -> DrawQueue {
        DrawQueue {
            slot: Arc::new(Semaphore::new(1)),
            wait,
            time,
        }
    }

    /// The process's queue.
    pub fn shared() -> &'static DrawQueue {
        &QUEUE
    }

    /// The underlying semaphore, so tests can hold the turn.
    pub fn semaphore(&self) -> Arc<Semaphore> {
        self.slot.clone()
    }

    /// Runs `f` off the async threads once it is its turn, and hands the turn
    /// back with the result for work that must follow inside it. Giving up
    /// while waiting leaves the queue; the turn travels with `f`, so a caller
    /// that goes away does not free it while `f` still runs.
    async fn run<T, F>(&self, f: F) -> Result<(T, OwnedSemaphorePermit), Problem>
    where
        T: Send + 'static,
        F: FnOnce() -> T + Send + 'static,
    {
        let turn = tokio::time::timeout(self.wait, self.semaphore().acquire_owned())
            .await
            .map_err(|_| Problem::busy())?
            .map_err(|e| Problem::internal(&e.into()))?;
        let work = tokio::task::spawn_blocking(move || (f(), turn));
        tokio::time::timeout(self.time, work)
            .await
            .map_err(|_| Problem::busy())?
            .map_err(|e| Problem::internal(&e.into()))
    }
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/studio/compositions/{id}/pages/{page}/preview",
            get(preview),
        )
        .route("/studio/compositions/{id}/export", post(export))
        .route("/studio/templates/tip/starter", get(starter))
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

#[derive(serde::Deserialize)]
struct StarterQuery {
    /// The story size (1080 by 1920) instead of the post (1080 by 1350).
    #[serde(default)]
    story: bool,
}

/// `{trade, document}`: a new five-page `tip` carousel with the example for
/// the trade of the industry pack this site was set up with. Nothing is
/// written; the caller creates the record.
async fn starter(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Query(q): Query<StarterQuery>,
) -> Result<Json<Value>, Problem> {
    if let Decision::Deny { .. } = state.policy.check(&user, &format!("{TYPE}:write")) {
        return Err(Problem::forbidden());
    }
    if !state.modules.is_enabled("studio") {
        return Err(Problem::module_disabled());
    }
    let packs: Vec<String> = sqlx::query_scalar("SELECT DISTINCT pack_id FROM pack_seed")
        .fetch_all(&state.pool)
        .await
        .map_err(|e| Problem::internal(&e.into()))?;
    let trade = packs
        .iter()
        .map(|p| trade_of_pack(p))
        .find(|t| *t != "neutral")
        .unwrap_or("neutral");
    let canvas = Canvas {
        width: 1080,
        height: if q.story { 1920 } else { 1350 },
    };
    Ok(Json(
        json!({"trade": trade, "document": starter_tip(trade, canvas)}),
    ))
}

/// One page as a PNG, and the turn it was drawn in.
async fn draw(
    composition: Arc<Composition>,
    page: u32,
    brand: Arc<Brand>,
) -> Result<(Vec<u8>, OwnedSemaphorePermit), Problem> {
    let (png, turn) = DrawQueue::shared()
        .run(move || TakumiRenderer::shared().render_site_page(&composition, page, &brand))
        .await?;
    Ok((png.map_err(render_problem)?, turn))
}

/// The tag of one page's picture: a hash of everything the page draws (not of
/// the record's version) and the renderer's revision.
fn etag(composition: &Composition, page: u32, brand: &Brand) -> Result<String, Problem> {
    let drawn = composition
        .page_stamp(page, brand)
        .map_err(render_problem)?;
    let hash: String = Sha256::digest(drawn)
        .iter()
        .take(16)
        .map(|b| format!("{b:02x}"))
        .collect();
    Ok(format!("\"r{RENDER_REVISION}-{hash}\""))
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
    let (composition, _) = load(&state, &user, &[&format!("{TYPE}:read")], &id).await?;
    let brand = Arc::new(studio_brand::of(&state, &composition).await?);
    let tag = etag(&composition, page, &brand)?;
    let held = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.split(',').any(|t| t.trim() == tag));
    if held {
        return Ok((StatusCode::NOT_MODIFIED, preview_headers(&tag)).into_response());
    }
    let (png, _) = draw(Arc::new(composition), page, brand).await?;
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
/// Each page takes its own turn and keeps it until the page is stored.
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
    // Read once, so every page of one export has the same look.
    let brand = Arc::new(studio_brand::of(&state, &composition).await?);
    let storage = &state.files.storage;
    let cap = state.config.storage.site_cap_bytes;
    let mut files: Vec<Value> = Vec::with_capacity(pages as usize);
    let mut failed = None;
    for page in 0..pages {
        let one = async {
            // Held to the end of this block: the store decodes the PNG.
            let (png, _turn) = draw(composition.clone(), page, brand.clone()).await?;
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
        let mut tx = karb_core::db::begin_write_in(&state.pool).await?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn queue(wait: Duration) -> Arc<DrawQueue> {
        Arc::new(DrawQueue::new(wait, Duration::from_secs(60)))
    }

    #[tokio::test]
    async fn a_caller_that_goes_away_keeps_the_turn_until_its_work_ends() {
        let q = queue(Duration::from_millis(50));
        let (started, has_started) = tokio::sync::oneshot::channel();
        let (finish, may_finish) = mpsc::channel::<()>();
        let caller = tokio::spawn({
            let q = q.clone();
            async move {
                q.run(move || {
                    started.send(()).ok();
                    may_finish.recv().ok();
                })
                .await
                .map(drop)
            }
        });
        has_started.await.unwrap();
        caller.abort();
        assert!(caller.await.unwrap_err().is_cancelled());
        // Still drawing: the next one is told to come back.
        let busy = q.run(|| ()).await.map(drop).unwrap_err();
        assert_eq!(busy.into_response().status(), StatusCode::TOO_MANY_REQUESTS);
        finish.send(()).unwrap();
        let turn = tokio::time::timeout(Duration::from_secs(10), q.semaphore().acquire_owned());
        assert!(turn.await.is_ok());
    }

    #[tokio::test]
    async fn waiting_callers_take_turns_in_order_and_one_that_leaves_is_skipped() {
        let q = queue(Duration::from_secs(60));
        let held = q.semaphore().acquire_owned().await.unwrap();
        let ran = Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut callers = Vec::new();
        for n in 0..4 {
            let (q, ran) = (q.clone(), ran.clone());
            callers.push(tokio::spawn(async move {
                q.run(move || ran.lock().unwrap().push(n)).await.map(drop)
            }));
            // Let it join the queue before the next one does.
            tokio::task::yield_now().await;
        }
        callers[1].abort();
        drop(held);
        for (n, c) in callers.into_iter().enumerate() {
            assert_eq!(c.await.is_ok(), n != 1);
        }
        assert_eq!(*ran.lock().unwrap(), [0, 2, 3]);
    }
}
