//! `GET /v1/inbound/status`: the failure view for provider events (slice F2c). Counts by status,
//! the route's counters, and the latest failed events by id, provider, event id and time, never by
//! what the sender wrote. Needs `inbound:read` (admin's `*:*`).

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{Json, Router, extract::State, routing::get};
use karb_core::command::CommandError;
use karb_core::policy::Decision;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// How many failed events the view lists.
const LATEST: i64 = 50;

pub fn routes() -> Router<AppState> {
    Router::new().route("/inbound/status", get(status))
}

async fn status(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Value>, Problem> {
    if let Decision::Deny { .. } = state.policy.check(&user, "inbound:read") {
        return Err(Problem::forbidden());
    }
    let by_status: Vec<(String, i64)> =
        sqlx::query_as("SELECT status, count(*) FROM inbound_event GROUP BY status")
            .fetch_all(&state.pool)
            .await
            .map_err(|e| Problem::from(CommandError::Other(e.into())))?;
    let failed: Vec<(String, String, String, String)> = sqlx::query_as(
        "SELECT id, provider, event_id, received_at FROM inbound_event
         WHERE status = 'failed' ORDER BY received_at DESC LIMIT ?",
    )
    .bind(LATEST)
    .fetch_all(&state.pool)
    .await
    .map_err(|e| Problem::from(CommandError::Other(e.into())))?;
    Ok(Json(json!({
        "by_status": by_status.into_iter().collect::<BTreeMap<_, _>>(),
        "counters": state.inbound.counts(),
        "failed": failed
            .into_iter()
            .map(|(id, provider, event_id, received_at)| {
                json!({ "id": id, "provider": provider, "event_id": event_id, "received_at": received_at })
            })
            .collect::<Vec<_>>(),
    })))
}
