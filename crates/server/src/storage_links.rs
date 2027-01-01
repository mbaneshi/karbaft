//! The public links to stored files, none under `/v1`:
//! - `GET /s/{token}`: a share link; spends one download, then redirects to
//!   a short-lived download URL;
//! - `GET /media/{id}?w=640`: site media, redirected to the closest variant
//!   (WebP, or JPEG for photos; see `karb_files::media`).

use crate::app::AppState;
use crate::problem::Problem;
use crate::storage::problem;
use axum::{
    Router,
    extract::{Path, Query, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/s/{token}", get(share))
        .route("/media/{id}", get(media))
}

fn redirect(url: &str, cache: &'static str) -> Result<Response, Problem> {
    let mut r = StatusCode::FOUND.into_response();
    r.headers_mut().insert(
        header::LOCATION,
        HeaderValue::from_str(url).map_err(|e| Problem::internal(&e.into()))?,
    );
    r.headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    r.headers_mut().insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    Ok(r)
}

/// A share link: one download spent, then a redirect to the file.
async fn share(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> Result<Response, Problem> {
    let (_, url) = state
        .files
        .storage
        .redeem_share(&token, state.clock.as_ref())
        .await
        .map_err(problem)?;
    redirect(&url.url, "no-store")
}

#[derive(serde::Deserialize)]
struct MediaQuery {
    w: Option<u32>,
}

/// Site media: the variant closest to `w` (default 1280).
async fn media(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<MediaQuery>,
) -> Result<Response, Problem> {
    let url = state
        .files
        .storage
        .media_url(&id, q.w.unwrap_or(1280).min(4096), state.clock.now())
        .await
        .map_err(problem)?;
    redirect(&url.url, "public, max-age=300")
}
