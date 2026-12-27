//! `fleet_host_report`: the latest answer from each host agent, one row per
//! host. A successful poll replaces the report (a site removed from a host
//! disappears); a failed poll keeps the last good report and `last_ok_at`
//! so the dashboard can show "last seen".
//!
//! EXPERIMENT (issue #719), not for `dev`: behind [`FleetStore`] the rows are
//! JSON files, one per host, in `fleet_host_report/` beside the database
//! file, and the module creates no table for them. `SqliteFleetStore` keeps
//! its name and constructor so that callers and tests compile unchanged.

use karb_core::sdk::{anyhow, async_trait, sqlx};
use karb_fleet_proto::StatusReport;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::path::PathBuf;
use std::sync::Mutex;

/// The host report needs no DDL here.
pub const SETUP: &str = "";

#[derive(Debug, Clone, PartialEq)]
pub struct HostRow {
    pub host_id: String,
    pub received_at: String,
    pub ok: bool,
    pub error: Option<String>,
    pub report: Option<StatusReport>,
    pub last_ok_at: Option<String>,
}

#[async_trait]
pub trait FleetStore: Send + Sync {
    async fn record_ok(&self, host_id: &str, at: &str, report: &StatusReport)
    -> anyhow::Result<()>;
    async fn record_err(&self, host_id: &str, at: &str, error: &str) -> anyhow::Result<()>;
    /// Every host's latest row, ordered by host id.
    async fn latest(&self) -> anyhow::Result<Vec<HostRow>>;
}

pub struct SqliteFleetStore {
    /// For usage metering, which is not part of [`FleetStore`].
    pool: SqlitePool,
    dir: PathBuf,
}

/// One host's file. `report_json` stays text, as the column was, so a report
/// that no longer parses is read the same way.
#[derive(Serialize, Deserialize)]
struct Stored {
    host_id: String,
    received_at: String,
    ok: bool,
    error: Option<String>,
    report_json: Option<String>,
    last_ok_at: Option<String>,
}

/// A change is read then replaced, one writer at a time within the process.
static WRITE: Mutex<()> = Mutex::new(());

impl SqliteFleetStore {
    pub fn new(pool: SqlitePool) -> Self {
        let dir = pool
            .connect_options()
            .get_filename()
            .with_file_name("fleet_host_report");
        Self { pool, dir }
    }

    /// The host id in hex, so any id is a plain file name.
    fn path(&self, host_id: &str) -> PathBuf {
        let name: String = host_id.bytes().map(|b| format!("{b:02x}")).collect();
        self.dir.join(format!("{name}.json"))
    }

    fn change(&self, host_id: &str, f: impl FnOnce(&mut Stored)) -> anyhow::Result<()> {
        let _held = WRITE.lock().unwrap_or_else(|e| e.into_inner());
        std::fs::create_dir_all(&self.dir)?;
        let path = self.path(host_id);
        let mut row = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Stored {
                host_id: host_id.to_owned(),
                received_at: String::new(),
                ok: false,
                error: None,
                report_json: None,
                last_ok_at: None,
            },
            Err(e) => return Err(e.into()),
        };
        f(&mut row);
        let next = path.with_extension("tmp");
        std::fs::write(&next, serde_json::to_vec(&row)?)?;
        std::fs::rename(&next, &path)?;
        Ok(())
    }
}

fn host_row(r: Stored) -> HostRow {
    let mut error = r.error;
    let report = match r.report_json {
        None => None,
        Some(s) => match serde_json::from_str::<StatusReport>(&s) {
            Ok(v) => Some(v),
            Err(e) => {
                let note = format!("stored report unreadable: {e}");
                error = Some(match error {
                    Some(prev) => format!("{prev}; {note}"),
                    None => note,
                });
                None
            }
        },
    };
    HostRow {
        host_id: r.host_id,
        received_at: r.received_at,
        ok: r.ok,
        error,
        report,
        last_ok_at: r.last_ok_at,
    }
}

#[async_trait]
impl FleetStore for SqliteFleetStore {
    async fn record_ok(
        &self,
        host_id: &str,
        at: &str,
        report: &StatusReport,
    ) -> anyhow::Result<()> {
        let json = serde_json::to_string(report)?;
        self.change(host_id, |row| {
            row.received_at = at.to_owned();
            row.ok = true;
            row.error = None;
            row.report_json = Some(json);
            row.last_ok_at = Some(at.to_owned());
        })?;
        // The report is stored either way: metering never silences a host.
        if let Err(e) = crate::usage::record(&self.pool, host_id, at, report).await {
            tracing::warn!(host = %host_id, error = %e, "fleet usage not counted");
        }
        Ok(())
    }

    async fn record_err(&self, host_id: &str, at: &str, error: &str) -> anyhow::Result<()> {
        self.change(host_id, |row| {
            row.received_at = at.to_owned();
            row.ok = false;
            row.error = Some(error.to_owned());
        })
    }

    async fn latest(&self) -> anyhow::Result<Vec<HostRow>> {
        let files = match std::fs::read_dir(&self.dir) {
            Ok(files) => files,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e.into()),
        };
        let mut out = Vec::new();
        for file in files {
            let path = file?.path();
            if path.extension().is_some_and(|x| x == "json") {
                out.push(host_row(serde_json::from_slice(&std::fs::read(path)?)?));
            }
        }
        out.sort_by(|a, b| a.host_id.cmp(&b.host_id));
        Ok(out)
    }
}

/// One site request with a host job in flight, as the job follower reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct RequestRow {
    pub id: String,
    pub version: i64,
    pub data: crate::SiteRequest,
}

/// Every request whose host job is in flight (`accepted`, `provisioning`,
/// `suspending`, `resuming`, `connecting`) or whose domain's certificate is
/// still awaited, oldest change first. A row that does not
/// parse (edited by hand into a wrong shape) is skipped, never half-read.
pub async fn active_requests(pool: &SqlitePool) -> anyhow::Result<Vec<RequestRow>> {
    let rows: Vec<(String, i64, String)> = sqlx::query_as(
        "SELECT id, version, data FROM fleet_fleet_site_request
         WHERE json_extract(data, '$.state')
               IN ('accepted', 'provisioning', 'suspending', 'resuming', 'connecting')
            OR (json_extract(data, '$.state') = 'ready'
                AND json_extract(data, '$.certificate') = 'waiting')
         ORDER BY updated_at, id",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|(id, version, data)| {
            serde_json::from_str(&data)
                .ok()
                .map(|data| RequestRow { id, version, data })
        })
        .collect())
}
