//! `fleet.poll`: `GET /v1/status` on each configured host, and the report or
//! the kind of failure kept. The program decides when.

use crate::Room;
use crate::store::{FleetStore, KEEP_PERMISSION, KeepInput, KeepReport};
use karb_core::sdk::{
    Autonomy, Caller, Command, CommandError, Ctx, Db, Value, anyhow, async_trait, json, to_db,
};
use karb_fleet_net::{FleetHost, Transport, TransportError};
use karb_fleet_proto::{PROTOCOL, StatusReport};
use schemars::JsonSchema;
use serde::Deserialize;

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

struct Kept<'a>(&'a Db);

impl Kept<'_> {
    async fn keep(
        &self,
        host: &str,
        at: &str,
        report: Option<&StatusReport>,
        error: Option<&str>,
    ) -> anyhow::Result<()> {
        let report = report.map(serde_json::to_value).transpose()?;
        let input = KeepInput {
            host: host.to_owned(),
            at: at.to_owned(),
            report,
            error: error.map(str::to_owned),
        };
        Ok(KeepReport::keep(self.0, input).await?)
    }
}

#[async_trait]
impl FleetStore for Kept<'_> {
    async fn record_ok(
        &self,
        host_id: &str,
        at: &str,
        report: &StatusReport,
    ) -> anyhow::Result<()> {
        self.keep(host_id, at, Some(report), None).await
    }

    async fn record_err(&self, host_id: &str, at: &str, error: &str) -> anyhow::Result<()> {
        self.keep(host_id, at, None, Some(error)).await
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PollInput {}

pub struct Poll {
    pub(crate) db: Db,
    pub(crate) room: Option<Room>,
}

#[async_trait]
impl Command for Poll {
    const NAME: &'static str = "fleet.poll";
    const DESCRIPTION: &'static str = "System only: ask every host for its status.";
    const PERMISSION: &'static str = KEEP_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    const CALLERS: &'static [Caller] = Caller::JOBS;
    type Input = PollInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _: PollInput) -> Result<Value, CommandError> {
        if let Some(room) = &self.room
            && let Some(t) = room.transport.as_deref()
        {
            let now = to_db(ctx.clock.now());
            poll_once(t, &Kept(&self.db), &room.hosts, &now).await;
        }
        Ok(json!({}))
    }
}
