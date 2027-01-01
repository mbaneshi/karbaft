//! The `fleet-poller` task: one request is looked at (`fleet.follow`) at
//! once when a person acts on it. The status round and the rest of the watch
//! are the fleet module's jobs.

use crate::app::AppState;
use crate::supervise::supervise_on;
use karb_core::events::Event;
use karb_fleet_proto::StatusReport;
use karb_module_fleet::{FleetStore, HostRow, KEEP_PERMISSION, SqliteFleetStore};
use serde_json::{Value, json};
use std::sync::Arc;
use tokio::sync::Notify;
use tokio::sync::broadcast::error::RecvError;

pub const POLLER_TASK: &str = "fleet-poller";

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

/// `fleet.follow` as the system actor. A command that did not run (the
/// module is off) is only noted.
async fn follow(state: &AppState, input: Value) {
    let mut actor = karb_core::auth::Actor::job(&[]);
    actor.perms = vec!["fleet_site_request:write".to_owned()];
    let ctx = karb_core::ctx::Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    if let Err(e) = state.commands.run(&ctx, "fleet.follow", input).await {
        tracing::debug!(error = %e.code(), "fleet: not looked");
    }
}

/// Starts `fleet-poller` on the state's task board: a request is looked at
/// as soon as a person acts on it, which a job would do only when its lane
/// next wakes. Then it wakes the slow lane, where the watch's first look
/// waits. A panic restarts it (H0-5).
pub fn spawn_poller(state: &AppState, wake: Arc<Notify>) {
    let app = state.clone();
    supervise_on(&state.tasks, POLLER_TASK, move || {
        let (app, wake) = (app.clone(), wake.clone());
        async move {
            let mut changes = app.bus.subscribe();
            loop {
                let change = changes.recv().await;
                app.maintenance.open().await;
                match change {
                    Ok(Event::EntityChanged { type_, id, .. }) if type_ == "fleet_site_request" => {
                        follow(&app, json!({"request": id})).await;
                        wake.notify_one();
                    }
                    // Missed some: look at all of them.
                    Err(RecvError::Lagged(_)) => follow(&app, json!({})).await,
                    // The bus lives as long as the state does.
                    _ => {}
                }
            }
        }
    });
}
