//! The `fleet-poller` task: every `poll_secs`, `GET /v1/status` on each
//! configured host, then store the report or the error kind; then one round
//! of the job follower (`super::jobs`). Between rounds the same task follows
//! a request at once when a person acts on it, and the running jobs every
//! [`PROGRESS_EVERY`].

use super::jobs::{Round, follow, follow_jobs};
use super::{Transport, TransportError};
use crate::app::AppState;
use crate::supervise::supervise_on;
use karb_core::capability::SmsSender;
use karb_core::clock::to_db;
use karb_core::config::{ControlRoomConfig, FleetHost};
use karb_core::events::Event;
use karb_fleet_proto::{PROTOCOL, StatusReport};
use karb_module_fleet::{FleetStore, HostRow, KEEP_PERMISSION, SqliteFleetStore};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast::error::RecvError;
use tokio::time::MissedTickBehavior;

pub const POLLER_TASK: &str = "fleet-poller";
pub const STATUS_PATH: &str = "/v1/status";
/// How often a running job is asked for its steps. A host that cannot be
/// reached is then left to the next status round.
pub const PROGRESS_EVERY: Duration = Duration::from_secs(5);
/// Stored when a report parses but names another protocol or host.
pub const MISMATCH: &str = "mismatch";

/// Keeps what hosts answer by the fleet module's own command, run by the
/// program.
pub struct ReportStore {
    pool: sqlx::SqlitePool,
    commands: Arc<karb_core::command::Commands>,
}

impl ReportStore {
    pub fn new(pool: sqlx::SqlitePool, commands: Arc<karb_core::command::Commands>) -> Self {
        Self { pool, commands }
    }

    async fn keep(&self, input: serde_json::Value) -> anyhow::Result<()> {
        let actor = karb_core::auth::Actor::job(&[KEEP_PERMISSION]);
        let ctx = karb_core::ctx::Ctx::system(actor);
        let run = self.commands.run(&ctx, "fleet.report.keep", input);
        run.await.map_err(anyhow::Error::from)?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl FleetStore for ReportStore {
    async fn record_ok(
        &self,
        host_id: &str,
        at: &str,
        report: &StatusReport,
    ) -> anyhow::Result<()> {
        self.keep(serde_json::json!({"host": host_id, "at": at, "report": report}))
            .await
    }

    async fn record_err(&self, host_id: &str, at: &str, error: &str) -> anyhow::Result<()> {
        self.keep(serde_json::json!({"host": host_id, "at": at, "error": error}))
            .await
    }

    async fn latest(&self) -> anyhow::Result<Vec<HostRow>> {
        SqliteFleetStore::new(self.pool.clone()).latest().await
    }
}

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
            let mut changes = app.bus.subscribe();
            let mut tick = tokio::time::interval(every);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            let mut progress = tokio::time::interval(PROGRESS_EVERY);
            progress.set_missed_tick_behavior(MissedTickBehavior::Delay);
            let mut reached = true;
            let t = transport.as_ref();
            loop {
                app.maintenance.open().await;
                tokio::select! {
                    _ = tick.tick() => {
                        let now = to_db(app.clock.now());
                        poll_once(t, store.as_ref(), &hosts, &now).await;
                        follow_jobs(&app, t, &hosts, &sms).await;
                        reached = true;
                    }
                    change = changes.recv() => match change {
                        Ok(Event::EntityChanged { type_, id, .. }) if type_ == "fleet_site_request" => {
                            follow(&app, t, &hosts, &sms, Round::Asked(&id)).await;
                        }
                        // Missed some: look at all of them.
                        Err(RecvError::Lagged(_)) => follow_jobs(&app, t, &hosts, &sms).await,
                        // The bus lives as long as the state does.
                        _ => {}
                    },
                    _ = progress.tick(), if reached => {
                        reached = follow(&app, t, &hosts, &sms, Round::Working).await;
                    }
                }
            }
        }
    });
}
