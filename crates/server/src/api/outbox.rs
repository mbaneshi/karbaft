//! `GET /v1/outbox/failures` (H0-9, K7): messages that failed for good, and
//! those that were sent and did not arrive, for the owner. Metadata only, never the message text; retry is the
//! `outbox.retry` command (`POST /v1/commands/outbox.retry`).

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{Query, State},
    routing::get,
};
use karb_core::{outbox, policy::Decision};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new().route("/outbox/failures", get(failures))
}

#[derive(Deserialize)]
struct Params {
    limit: Option<i64>,
}

/// `{items, total, undelivered, waiting, waiting_since}`: newest first, `limit`
/// 1..=200 (default 50). `total` counts the failed ones, `undelivered` the rest.
async fn failures(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Query(p): Query<Params>,
) -> Result<Json<Value>, Problem> {
    // Reading failures is for whoever may retry them: the owner.
    if let Decision::Deny { .. } = state.policy.check(&user, "outbox:retry") {
        return Err(Problem::forbidden());
    }
    let limit = p.limit.unwrap_or(50).clamp(1, 200);
    let now = state.clock.now();
    let items = outbox::failures(&state.pool, now, limit)
        .await
        .map_err(|e| Problem::internal(&e))?;
    let total = outbox::failed_count(&state.pool)
        .await
        .map_err(|e| Problem::internal(&e))?;
    let undelivered = outbox::undelivered_count(&state.pool, now)
        .await
        .map_err(|e| Problem::internal(&e))?;
    let (waiting, waiting_since) = crate::status::outbox_waiting(&state.pool)
        .await
        .map_err(|e| Problem::internal(&e.into()))?;
    Ok(Json(json!({
        "items": items,
        "total": total,
        "undelivered": undelivered,
        "waiting": waiting,
        "waiting_since": waiting_since,
    })))
}
