//! `GET /v1/fleet/status` (#190): each configured host agent's latest
//! report, as the control room's poller stored it. Needs `fleet:read`
//! (admin's `*:*`). Only the control room serves it: on any other site
//! (no `[control_room]`) it is a 404, like an unknown route.

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use karb_core::policy::Decision;
use karb_module_fleet::{FleetStore, HostRow, SqliteFleetStore};
use serde_json::{Value, json};
use std::collections::HashMap;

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

/// A configured host the poller has not reached yet.
fn not_yet(host_id: &str) -> Value {
    json!({
        "host_id": host_id,
        "received_at": null,
        "ok": false,
        "error": null,
        "report": null,
        "last_ok_at": null,
    })
}

/// `{ stale_after_secs, hosts: [HostRow…], zone }`: one entry per configured host,
/// in config order. Rows of hosts no longer configured are left out.
async fn status(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Value>, Problem> {
    // The session comes first, as on every API route (the bot_api route
    // invariant); a signed-in user on a customer site then gets a 404.
    let Some(cr) = state.config.control_room.as_ref() else {
        return Err(Problem::new(
            StatusCode::NOT_FOUND,
            "not_found",
            "not found",
        ));
    };
    if let Decision::Deny { .. } = state.policy.check(&user, "fleet:read") {
        return Err(Problem::forbidden());
    }
    let mut rows: HashMap<String, HostRow> = SqliteFleetStore::new(state.pool.clone())
        .latest()
        .await
        .map_err(|e| Problem::internal(&e))?
        .into_iter()
        .map(|r| (r.host_id.clone(), r))
        .collect();
    let hosts: Vec<Value> = cr
        .hosts
        .iter()
        .map(|h| {
            rows.remove(&h.id)
                .map(row)
                .unwrap_or_else(|| not_yet(&h.id))
        })
        .collect();
    // The domain new sites get (`<site>.<zone>`), so the dashboard can build
    // a demo's address; `null` until the operator sets it.
    let zone = state
        .settings
        .get_typed::<crate::fleet::ControlRoomSettings>()
        .await
        .ok()
        .and_then(|s| s.provision_zone);
    Ok(Json(
        json!({ "stale_after_secs": cr.stale_after_secs, "hosts": hosts, "zone": zone }),
    ))
}
