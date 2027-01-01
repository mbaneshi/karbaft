//! The `fleet-poller` task: when the fleet module's two commands run. Every
//! `poll_secs` a status round (`fleet.poll`) and then a look at the site
//! requests (`fleet.follow`); between rounds one request at once when a
//! person acts on it, and those a host is working on every [`PROGRESS_EVERY`].

use crate::app::AppState;
use crate::supervise::supervise_on;
use karb_core::events::Event;
use karb_fleet_proto::StatusReport;
use karb_module_fleet::{FleetStore, HostRow, KEEP_PERMISSION, SqliteFleetStore};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast::error::RecvError;
use tokio::time::MissedTickBehavior;

pub const POLLER_TASK: &str = "fleet-poller";
/// How often a running job is asked for its steps. A host that cannot be
/// reached is then left to the next status round.
pub const PROGRESS_EVERY: Duration = Duration::from_secs(5);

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

    /// Every host's latest row, ordered by host id.
    pub async fn latest(&self) -> anyhow::Result<Vec<HostRow>> {
        SqliteFleetStore::new(self.pool.clone()).latest().await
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
}

/// One of the module's commands, as the system actor that holds `perm`. A
/// command that did not run (the module is off) answers null.
async fn run(state: &AppState, name: &str, perm: &str, input: Value) -> Value {
    let mut actor = karb_core::auth::Actor::job(&[]);
    actor.perms = vec![perm.to_owned()];
    let ctx = karb_core::ctx::Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    match state.commands.run(&ctx, name, input).await {
        Ok(out) => out,
        Err(e) => {
            tracing::debug!(command = name, error = %e.code(), "fleet: not run");
            Value::Null
        }
    }
}

/// [`run`] of `fleet.follow`. False when a host could not be reached.
async fn follow(state: &AppState, input: Value) -> bool {
    let perm = "fleet_site_request:write";
    let out = run(state, "fleet.follow", perm, input).await;
    out["reached"] == true
}

/// Starts `fleet-poller` on the state's task board: a round at start-up,
/// then every `poll_secs`. A panic restarts it (H0-5).
pub fn spawn_poller(state: &AppState, poll_secs: u64) {
    let every = Duration::from_secs(poll_secs);
    let app = state.clone();
    supervise_on(&state.tasks, POLLER_TASK, move || {
        let app = app.clone();
        async move {
            let mut changes = app.bus.subscribe();
            let mut tick = tokio::time::interval(every);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            let mut progress = tokio::time::interval(PROGRESS_EVERY);
            progress.set_missed_tick_behavior(MissedTickBehavior::Delay);
            let mut reached = true;
            loop {
                app.maintenance.open().await;
                tokio::select! {
                    _ = tick.tick() => {
                        run(&app, "fleet.poll", KEEP_PERMISSION, json!({})).await;
                        follow(&app, json!({})).await;
                        reached = true;
                    }
                    change = changes.recv() => match change {
                        Ok(Event::EntityChanged { type_, id, .. }) if type_ == "fleet_site_request" => {
                            follow(&app, json!({"request": id})).await;
                        }
                        // Missed some: look at all of them.
                        Err(RecvError::Lagged(_)) => {
                            follow(&app, json!({})).await;
                        }
                        // The bus lives as long as the state does.
                        _ => {}
                    },
                    _ = progress.tick(), if reached => {
                        reached = follow(&app, json!({"working": true})).await;
                    }
                }
            }
        }
    });
}
