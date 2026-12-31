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
//! **One place to draw.** Previews and exports share one `DrawQueue`: one
//! page is drawn at a time in the process, and an export keeps its turn while
//! the store decodes and writes that page. The rest wait in arrival order for
//! `DRAW_WAIT`, then get `server.busy` (429). A request that goes away does not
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
};
use karb_files::{Kind, SITE_SUBJECT, Scope};
use karb_module_studio::{
    Composition, DrawError, ExportError, Kept, RenderError, Shelf, TYPE, draw,
    export as export_pages, starter_for,
};
use serde_json::{Value, json};
use std::sync::Arc;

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

fn draw_problem(e: DrawError) -> Problem {
    match e {
        DrawError::Busy => Problem::busy(),
        DrawError::Page(e) => render_problem(e),
        DrawError::Failed(e) => Problem::internal(&anyhow::anyhow!(e)),
    }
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
    Ok(Json(starter_for(&packs, q.story)))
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
    let tag = composition.page_tag(page, &brand).map_err(render_problem)?;
    let held = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.split(',').any(|t| t.trim() == tag));
    if held {
        return Ok((StatusCode::NOT_MODIFIED, preview_headers(&tag)).into_response());
    }
    let (png, _) = draw(Arc::new(composition), page, brand)
        .await
        .map_err(draw_problem)?;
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

/// The site's own files as an export's shelf: subject `site`, kind `file`,
/// within the site's cap.
struct SiteShelf<'a> {
    state: &'a AppState,
    ctx: &'a Ctx,
}

impl Shelf for SiteShelf<'_> {
    type Error = Problem;

    async fn keep(&self, name: &str, png: Vec<u8>) -> Result<Kept, Problem> {
        let cap = self.state.config.storage.site_cap_bytes;
        let now = self.ctx.clock.now();
        let files = &self.state.files;
        files.check_site_cap(cap, png.len() as u64, now).await?;
        let kept = files
            .storage
            .put_small(self.ctx, SITE_SUBJECT, Kind::File, name, "image/png", png)
            .await
            .map_err(problem)?;
        Ok(Kept {
            id: kept.id,
            filename: kept.filename,
            size_bytes: kept.size_bytes,
        })
    }

    async fn take_back(&self, id: &str) -> bool {
        let storage = &self.state.files.storage;
        storage.delete(self.ctx, id, Scope::All).await.is_ok()
    }
}

fn export_problem(e: ExportError<Problem>) -> Problem {
    match e {
        ExportError::Draw(e) => draw_problem(e),
        ExportError::Keep(e) => e,
        ExportError::Partial(left) => {
            // The caller must know what is still in storage: ids, nothing else.
            tracing::warn!(left = left.len(), "studio export: stored pages left behind");
            Problem::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "studio.export.partial",
                format!(
                    "the export failed and these stored files could not be removed: {}",
                    left.join(", ")
                ),
            )
        }
    }
}

async fn store(
    state: AppState,
    ctx: Ctx,
    id: String,
    version: i64,
    composition: Arc<Composition>,
) -> Result<Value, Problem> {
    composition.pages_to_draw().map_err(render_problem)?;
    // Read once, so every page of one export has the same look.
    let brand = Arc::new(studio_brand::of(&state, &composition).await?);
    let shelf = SiteShelf {
        state: &state,
        ctx: &ctx,
    };
    let files = export_pages(&shelf, &id, version, composition, brand)
        .await
        .map_err(export_problem)?;
    let files: Vec<Value> = files
        .iter()
        .enumerate()
        .map(|(page, f)| {
            json!({
                "id": f.id, "page": page, "filename": f.filename, "size_bytes": f.size_bytes,
            })
        })
        .collect();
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
