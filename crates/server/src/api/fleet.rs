//! `GET /v1/fleet/status` (#190): each host agent's latest report, as the
//! control room's poller stored it. Needs `fleet:read` (admin's `*:*`).

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{Json, Router, extract::State, routing::get};
use karb_core::{config::ControlRoomConfig, policy::Decision};
use karb_module_fleet::{FleetStore, HostRow, SqliteFleetStore};
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new().route("/fleet/status", get(status))
}

fn row(r: HostRow) -> Value {
    json!({
        "host_id": r.host_id,
        "received_at": r.received_at,
        "ok": r.ok,
        "error": r.error,
        "report": r.report,
        "last_ok_at": r.last_ok_at,
    })
}

/// `{ stale_after_secs, hosts: [HostRow…] }`, hosts ordered by id.
async fn status(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Value>, Problem> {
    if let Decision::Deny { .. } = state.policy.check(&user, "fleet:read") {
        return Err(Problem::forbidden());
    }
    let stale_after_secs = state
        .config
        .control_room
        .as_ref()
        .map(|c| c.stale_after_secs)
        .unwrap_or_else(ControlRoomConfig::default_stale_after_secs);
    let hosts = SqliteFleetStore::new(state.pool.clone())
        .latest()
        .await
        .map_err(|e| Problem::internal(&e))?;
    let hosts: Vec<Value> = hosts.into_iter().map(row).collect();
    Ok(Json(
        json!({ "stale_after_secs": stale_after_secs, "hosts": hosts }),
    ))
}
