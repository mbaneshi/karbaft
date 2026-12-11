//! `fleet_host_report`: the latest answer from each host agent, one row per
//! host. A successful poll replaces the report (a site removed from a host
//! disappears); a failed poll keeps the last good report and `last_ok_at`
//! so the dashboard can show "last seen".

use karb_core::sdk::{anyhow, async_trait, sqlx};
use karb_fleet_proto::StatusReport;
use sqlx::{Row, SqlitePool};

/// Module-owned DDL, idempotent, run by the engine at every boot.
pub const SETUP: &str = "
CREATE TABLE IF NOT EXISTS fleet_host_report (
    host_id TEXT PRIMARY KEY,
    received_at TEXT NOT NULL,
    ok INTEGER NOT NULL,
    error TEXT,
    report_json TEXT,
    last_ok_at TEXT
);
";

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
    pool: SqlitePool,
}

impl SqliteFleetStore {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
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
        sqlx::query(
            "INSERT INTO fleet_host_report (host_id, received_at, ok, error, report_json, last_ok_at)
             VALUES (?1, ?2, 1, NULL, ?3, ?2)
             ON CONFLICT(host_id) DO UPDATE SET
               received_at = excluded.received_at, ok = 1, error = NULL,
               report_json = excluded.report_json, last_ok_at = excluded.last_ok_at",
        )
        .bind(host_id)
        .bind(at)
        .bind(json)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn record_err(&self, host_id: &str, at: &str, error: &str) -> anyhow::Result<()> {
        sqlx::query(
            "INSERT INTO fleet_host_report (host_id, received_at, ok, error)
             VALUES (?1, ?2, 0, ?3)
             ON CONFLICT(host_id) DO UPDATE SET
               received_at = excluded.received_at, ok = 0, error = excluded.error",
        )
        .bind(host_id)
        .bind(at)
        .bind(error)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn latest(&self) -> anyhow::Result<Vec<HostRow>> {
        let rows = sqlx::query(
            "SELECT host_id, received_at, ok, error, report_json, last_ok_at
             FROM fleet_host_report ORDER BY host_id",
        )
        .fetch_all(&self.pool)
        .await?;
        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            let mut error: Option<String> = r.try_get("error")?;
            let raw: Option<String> = r.try_get("report_json")?;
            let report = match raw {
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
            out.push(HostRow {
                host_id: r.try_get("host_id")?,
                received_at: r.try_get("received_at")?,
                ok: r.try_get::<i64, _>("ok")? != 0,
                error,
                report,
                last_ok_at: r.try_get("last_ok_at")?,
            });
        }
        Ok(out)
    }
}
