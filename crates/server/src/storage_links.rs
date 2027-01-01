//! The public link to one stored file, `GET /s/{token}`: a share link; spends
//! one download, then redirects to a short-lived download URL. Site media,
//! `/media/{id}`, is `karb-files`' own address.

use crate::app::AppState;
use crate::module_pages::caller_ctx;
use crate::problem::Problem;
use crate::storage::problem;
use axum::{
    Router,
    extract::{Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use karb_core::auth::Actor;

pub fn routes() -> Router<AppState> {
    Router::new().route("/s/{token}", get(share))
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
    let ctx = caller_ctx(&state, Actor::visitor(Vec::new()));
    let (_, url) = state
        .files
        .storage
        .redeem_share(&ctx, &token)
        .await
        .map_err(problem)?;
    redirect(&url.url, "no-store")
}
