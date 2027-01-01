//! `GET /v1/fleet/status` (#190): each configured host agent's latest report,
//! as it was stored. Needs `fleet:read`. Only the control room has the
//! address; elsewhere, and with the module off, it is a 404.

use crate::Room;
use crate::settings::ControlRoomSettings;
use crate::store::report_table;
use crate::usage::{day_of, day_of_host};
use karb_core::sdk::{
    Address, Answer, Find, Refuse, Request, Value, Who, async_trait, json, to_db,
};
use karb_fleet_proto::StatusReport;
use std::collections::HashMap;

/// `provision_zone` is not set: a new site would have no address.
pub const BLOCKER_ZONE: &str = "zone";
/// No SMS provider is configured: the owner's setup link has no way out.
pub const BLOCKER_SMS: &str = "sms";

/// What keeps an accepted request from being sent to its host, in a fixed
/// order; empty when nothing does. The follower and `/v1/fleet/status` both
/// read it, so the dashboard says what the log says (#354).
pub fn provision_blockers(zone: Option<&str>, sms_ready: bool) -> Vec<&'static str> {
    let mut missing = Vec::new();
    if zone.is_none() {
        missing.push(BLOCKER_ZONE);
    }
    if !sms_ready {
        missing.push(BLOCKER_SMS);
    }
    missing
}

/// A stored row, as the answer shows it.
fn row(r: &Value) -> Value {
    let mut error = r["error"].as_str().map(str::to_owned);
    let report = r["report_json"].as_str().and_then(|s| {
        serde_json::from_str::<StatusReport>(s)
            .map_err(|e| {
                let note = format!("stored report unreadable: {e}");
                error = Some(match error.take() {
                    Some(prev) => format!("{prev}; {note}"),
                    None => note,
                });
            })
            .ok()
    });
    json!({
        "host_id": r["host_id"],
        "received_at": r["received_at"],
        "ok": r["ok"].as_bool().unwrap_or_else(|| r["ok"].as_i64() == Some(1)),
        "error": error,
        "report": report,
        "last_ok_at": r["last_ok_at"],
    })
}

/// A configured host nothing has been heard of yet.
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

/// `{ stale_after_secs, hosts: [HostRow…], zone, provision_blockers }`: one
/// entry per configured host, in config order, then those that call in. Rows
/// of hosts no longer configured are left out.
pub(crate) struct Status(pub(crate) Room);

#[async_trait]
impl Address for Status {
    fn path(&self) -> &'static str {
        "/v1/fleet/status"
    }

    fn who(&self) -> Who {
        Who::Person(&["fleet:read"])
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let room = &self.0;
        let now = req.now();
        let mut read = req.read().await?;
        let mut rows: HashMap<String, Value> = read
            .rows(&report_table(), &Find::all())
            .await?
            .into_iter()
            .filter_map(|r| Some((r["host_id"].as_str()?.to_owned(), row(&r))))
            .collect();
        let mut take = |id: &str| rows.remove(id).unwrap_or_else(|| not_yet(id));
        let mut hosts: Vec<Value> = room.polled.iter().map(|id| take(id)).collect();
        let settings: Option<ControlRoomSettings> = read.settings().await.ok();
        // Hosts that call the control room (outbound mode) follow the polled
        // ones, in registration order. `last_seen` is their last check-in and
        // `silent` says it is older than `stale_after_secs`.
        for h in settings.iter().flat_map(|s| s.outbound_hosts.iter()) {
            if room.polled.contains(&h.id) {
                continue;
            }
            let mut v = take(&h.id);
            let seen = v["received_at"].as_str().map(str::to_owned);
            let silent = seen
                .as_deref()
                .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok())
                .is_some_and(|t| (now - t.to_utc()).num_seconds() > room.stale_after_secs as i64);
            v["transport"] = json!("outbound");
            v["last_seen"] = json!(seen);
            v["silent"] = json!(silent);
            hosts.push(v);
        }
        // `today`, `{site: day}`: what each site has used since midnight in
        // Tehran. Left out when no site of the host reports usage.
        if let Some(day) = day_of(&to_db(now)) {
            for h in &mut hosts {
                let host = h["host_id"].as_str().unwrap_or_default().to_owned();
                let lines = day_of_host(&mut read, &host, &day).await?;
                if !lines.is_empty() {
                    h["today"] = lines.into();
                }
            }
        }
        // The domain new sites get (`<site>.<zone>`), so the dashboard can
        // build a demo's address; `null` until the operator sets it.
        let zone = settings.and_then(|s| s.provision_zone);
        let sms = room.sms_ready.get().copied().unwrap_or(false);
        let body = json!({
            "stale_after_secs": room.stale_after_secs,
            "hosts": hosts,
            "zone": zone,
            "provision_blockers": provision_blockers(zone.as_deref(), sms),
        });
        Ok(Answer::Data { status: 200, body })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blockers_name_only_what_is_missing() {
        assert_eq!(provision_blockers(None, false), [BLOCKER_ZONE, BLOCKER_SMS]);
        assert_eq!(provision_blockers(None, true), [BLOCKER_ZONE]);
        assert_eq!(provision_blockers(Some("example.ir"), false), [BLOCKER_SMS]);
        assert!(provision_blockers(Some("example.ir"), true).is_empty());
    }
}
