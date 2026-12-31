//! `GET /v1/fleet/status` (#190): each configured host agent's latest
//! report, as the control room's poller stored it. Needs `fleet:read`
//! (admin's `*:*`). Only the control room serves it: on any other site
//! (no `[control_room]`) it is a 404, like an unknown route.

use crate::{
    api::auth::CurrentUser,
    app::AppState,
    fleet::{domain, public_ipv4},
    problem::Problem,
};
use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::{get, post},
};
use karb_core::policy::Decision;
use karb_module_fleet::{HostRow, SiteDay, SqliteFleetStore};
use karb_provider_fleet_http::resolve;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;

pub fn routes() -> Router<AppState> {
    // Plain route calls only (the route sweep in `tests/bot_api.rs` reads this
    // source). The check-in's replay cache, rate budget and
    // command queue are per app, carried by the `Extension`.
    Router::new()
        .route("/fleet/status", get(status))
        .route("/fleet/usage", get(usage))
        .route("/fleet/domain", get(domain_check))
        .route("/fleet/checkin", post(crate::fleet::checkin_handler))
        .layer(axum::Extension(crate::fleet::Outbound::new()))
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

/// A day's line as the dashboard reads it, with what is near its limit.
fn day_json(d: &SiteDay) -> Value {
    let mut v = json!(d);
    v["warnings"] = json!(d.warnings());
    v
}

/// Adds `today`, `{site: day}`, to a host's row: what each of its sites has
/// used since midnight in Tehran. Left out when no site of it reports usage.
async fn add_today(state: &AppState, row: &mut Value) -> Result<(), Problem> {
    let Some(day) = karb_module_fleet::day_of(&state.clock.now().to_rfc3339()) else {
        return Ok(());
    };
    let host = row["host_id"].as_str().unwrap_or_default().to_owned();
    let lines = karb_module_fleet::of_day(&state.pool, &host, &day)
        .await
        .map_err(|e| Problem::internal(&e))?;
    if !lines.is_empty() {
        row["today"] = lines
            .iter()
            .map(|(site, d)| (site.clone(), day_json(d)))
            .collect::<serde_json::Map<_, _>>()
            .into();
    }
    Ok(())
}

#[derive(serde::Deserialize)]
struct UsageQuery {
    host: String,
    site: String,
}

/// `GET /v1/fleet/usage?host=&site=`: `{ days }`, the last 31 days of one
/// site, newest first. The same door as `/fleet/status`.
async fn usage(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Query(q): Query<UsageQuery>,
) -> Result<Json<Value>, Problem> {
    if state.config.control_room.is_none() {
        return Err(Problem::new(
            StatusCode::NOT_FOUND,
            "not_found",
            "not found",
        ));
    }
    if let Decision::Deny { .. } = state.policy.check(&user, "fleet:read") {
        return Err(Problem::forbidden());
    }
    let days = karb_module_fleet::month(&state.pool, &q.host, &q.site)
        .await
        .map_err(|e| Problem::internal(&e))?;
    Ok(Json(
        json!({ "days": days.iter().map(day_json).collect::<Vec<_>>() }),
    ))
}

#[derive(Deserialize)]
struct DomainQuery {
    /// The site request's id.
    id: String,
    host: String,
}

/// What the business must put in its DNS for `host`, and what is there now.
/// Looks only; needs `fleet:lifecycle`, like the command that connects.
async fn domain_check(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Query(q): Query<DomainQuery>,
) -> Result<Json<domain::DomainCheck>, Problem> {
    if state.config.control_room.is_none() {
        return Err(not_found());
    }
    if let Decision::Deny { .. } = state.policy.check(&user, "fleet:lifecycle") {
        return Err(Problem::forbidden());
    }
    let host = q.host.trim().to_ascii_lowercase();
    if !karb_fleet_proto::valid_host(&host) {
        return Err(Problem::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid",
            "not a domain name",
        ));
    }
    let host_id: Option<String> = sqlx::query_scalar(
        "SELECT json_extract(data, '$.host_id') FROM fleet_fleet_site_request WHERE id = ?",
    )
    .bind(&q.id)
    .fetch_optional(&state.pool)
    .await
    .map_err(|e| Problem::internal(&e.into()))?;
    let Some(host_id) = host_id else {
        return Err(not_found());
    };
    let address = public_ipv4(&state.pool, &host_id).await;
    let [a, b] = domain::names(&host);
    let found = [resolve(&a).await, resolve(&b).await];
    let mut check = domain::judge(&host, address, found);
    domain::name_cdns(&mut check, &state.config.data_dir);
    Ok(Json(check))
}

fn not_found() -> Problem {
    Problem::new(StatusCode::NOT_FOUND, "not_found", "not found")
}

/// `{ stale_after_secs, hosts: [HostRow…], zone, provision_blockers }`: one
/// entry per configured host, in config order. Rows of hosts no longer
/// configured are left out. `provision_blockers` lists what keeps an accepted
/// site request waiting (`zone`, `sms`); empty when nothing does.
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
    let mut hosts: Vec<Value> = cr
        .hosts
        .iter()
        .map(|h| {
            rows.remove(&h.id)
                .map(row)
                .unwrap_or_else(|| not_yet(&h.id))
        })
        .collect();
    let settings = state
        .settings
        .get_typed::<crate::fleet::ControlRoomSettings>()
        .await
        .ok();
    // Hosts that call the control room (outbound mode) follow the polled
    // ones, in registration order. `last_seen` is their last check-in and
    // `silent` says it is older than `stale_after_secs`.
    let now = state.clock.now();
    for h in settings.iter().flat_map(|s| s.outbound_hosts.iter()) {
        if cr.hosts.iter().any(|p| p.id == h.id) {
            continue;
        }
        let mut v = rows
            .remove(&h.id)
            .map(row)
            .unwrap_or_else(|| not_yet(&h.id));
        let seen = v["received_at"].as_str().map(str::to_owned);
        let silent = seen
            .as_deref()
            .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok())
            .is_some_and(|t| (now - t.to_utc()).num_seconds() > cr.stale_after_secs as i64);
        v["transport"] = json!("outbound");
        v["last_seen"] = json!(seen);
        v["silent"] = json!(silent);
        hosts.push(v);
    }
    for h in &mut hosts {
        add_today(&state, h).await?;
    }
    // The domain new sites get (`<site>.<zone>`), so the dashboard can build
    // a demo's address; `null` until the operator sets it.
    let zone = settings.and_then(|s| s.provision_zone);
    let blockers =
        crate::fleet::provision_blockers(zone.as_deref(), state.phone_codes.sms.configured());
    Ok(Json(json!({
        "stale_after_secs": cr.stale_after_secs,
        "hosts": hosts,
        "zone": zone,
        "provision_blockers": blockers,
        "module_off": !state.modules.is_enabled(crate::pack::FLEET_MODULE),
    })))
}
