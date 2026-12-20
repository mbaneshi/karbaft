//! The inbox over HTTP: everything that waits for the signed-in person, from
//! the kernel's proposals and changesets and from modules. Decisions go through
//! `POST /v1/commands/{name}` with an item's own `approve` or `reject` call.

use crate::{api::auth::CurrentUser, app::AppState};
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderValue, header},
    response::IntoResponse,
    routing::get,
};
use karb_core::ctx::Ctx;

pub fn routes() -> Router<AppState> {
    Router::new().route("/inbox", get(list))
}

/// `{items, failed}`. There is no permission check here: each source returns
/// nothing to an actor that may not read it. No total is sent, because the
/// kernel's count is not gated by permission.
async fn list(State(state): State<AppState>, CurrentUser(user): CurrentUser) -> impl IntoResponse {
    let ctx = Ctx {
        lang: None,
        actor: user,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    // Drafts and proposal inputs are personal data: never kept by a cache.
    (
        [(header::CACHE_CONTROL, HeaderValue::from_static("no-store"))],
        Json(state.inbox.waiting(&ctx).await),
    )
}
