//! The `fleet-poller` task: every `poll_secs`, `GET /v1/status` on each
//! configured host, then store the report or the error kind; then one round
//! of the job follower (`super::jobs`).

use super::jobs::follow_jobs;
use super::transport::{Transport, TransportError};
use crate::app::AppState;
use crate::supervise::supervise_on;
use karb_core::capability::SmsSender;
use karb_core::clock::to_db;
use karb_core::config::{ControlRoomConfig, FleetHost};
use karb_fleet_proto::{PROTOCOL, StatusReport};
use karb_module_fleet::FleetStore;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::MissedTickBehavior;

pub const POLLER_TASK: &str = "fleet-poller";
pub const STATUS_PATH: &str = "/v1/status";
/// Stored when a report parses but names another protocol or host.
pub const MISMATCH: &str = "mismatch";

/// One round, host by host. A host's failure is stored as its error kind
/// (`unreachable`, `auth`, `http <code>`, `decode` or `mismatch`) and never
/// stops the others; store errors are logged.
pub async fn poll_once(t: &dyn Transport, store: &dyn FleetStore, hosts: &[FleetHost], now: &str) {
    for host in hosts {
        let outcome = match t.get(host, STATUS_PATH).await {
            Ok(body) => serde_json::from_slice::<StatusReport>(&body)
                .map_err(|e| TransportError::Decode(e.to_string()).kind()),
            Err(e) => Err(e.kind()),
        };
        // A report from another protocol, or from another host (a mistyped
        // tunnel address reaching a different agent that trusts the same
        // key), is never filed under this host.
        let outcome = outcome.and_then(|r| {
            if r.protocol != PROTOCOL || r.host_id != host.id {
                Err(MISMATCH.to_owned())
            } else {
                Ok(r)
            }
        });
        let stored = match &outcome {
            Ok(report) => store.record_ok(&host.id, now, report).await,
            Err(kind) => {
                // The kind only: no body, no key, no signed header.
                tracing::warn!(host = %host.id, error = %kind, "fleet poll failed");
                store.record_err(&host.id, now, kind).await
            }
        };
        if let Err(e) = stored {
            tracing::warn!(host = %host.id, error = %e, "fleet poll result not stored");
        }
    }
}

/// Starts `fleet-poller` on the state's task board: a round at start-up,
/// then every `poll_secs`. Each round polls every host's status, then
/// follows the site requests' host jobs. A panic restarts it (H0-5).
pub fn spawn_poller(
    state: &AppState,
    cfg: &ControlRoomConfig,
    transport: Arc<dyn Transport>,
    store: Arc<dyn FleetStore>,
    sms: SmsSender,
) {
    let hosts = Arc::new(cfg.hosts.clone());
    let every = Duration::from_secs(cfg.poll_secs);
    let app = state.clone();
    supervise_on(&state.tasks, POLLER_TASK, move || {
        let (hosts, transport, store, app, sms) = (
            hosts.clone(),
            transport.clone(),
            store.clone(),
            app.clone(),
            sms.clone(),
        );
        async move {
            let mut tick = tokio::time::interval(every);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                let now = to_db(app.clock.now());
                poll_once(transport.as_ref(), store.as_ref(), &hosts, &now).await;
                follow_jobs(&app, transport.as_ref(), &hosts, &sms).await;
            }
        }
    });
}
