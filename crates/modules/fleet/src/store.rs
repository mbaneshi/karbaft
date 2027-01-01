//! `fleet_host_report`: the latest answer from each host agent, one row per
//! host. A successful poll replaces the report (a site removed from a host
//! disappears); a failed poll keeps the last good report and `last_ok_at`
//! so the dashboard can show "last seen".

use karb_core::sdk::{
    Autonomy, Caller, Column, Command, CommandError, Ctx, Db, Find, SideTable, Tx, Value, anyhow,
    async_trait, json, sqlx,
};
use karb_fleet_proto::StatusReport;
use schemars::JsonSchema;
use serde::Deserialize;
use sqlx::{Row, SqlitePool};

/// What the program needs to keep a report; no person's role asks for it.
pub const KEEP_PERMISSION: &str = "fleet_report:write";

/// The longest report kept: all the poller reads of an answer (`BODY_LIMIT` of
/// the transport); the check-in route takes less.
pub const REPORT_MAX: usize = 1024 * 1024;

/// One row a host, with the columns the table had before it was declared.
fn reports() -> SideTable {
    let error = Column::Machine {
        max: 64,
        made_by: "the poller: the kind of failure",
    };
    let report = Column::Machine {
        // [`REPORT_MAX`], written out: `column_sources` reads no name of a size.
        max: 1_048_576,
        made_by: "the host agent",
    };
    SideTable::new("fleet_host_report")
        .key("host_id", Column::Id)
        .required("received_at", Column::Moment)
        .required("ok", Column::Flag)
        .optional("error", error)
        .optional("report_json", report)
        .optional("last_ok_at", Column::Moment)
        .kept_for_ever("one row a host, the latest answer")
        .unlogged("what a poller saw, every minute")
}

/// The table as the module declares it.
pub(crate) fn report_table() -> SideTable {
    reports()
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KeepInput {
    pub host: String,
    /// When the answer came, RFC 3339.
    pub at: String,
    /// The host's report; or
    pub report: Option<Value>,
    /// the kind of failure.
    pub error: Option<String>,
}

/// The row of a host that answered at `at`.
pub(crate) fn seen(
    at: &str,
    report: &StatusReport,
) -> Result<Vec<(&'static str, Value)>, CommandError> {
    let json = serde_json::to_string(report).map_err(anyhow::Error::from)?;
    Ok(vec![
        ("received_at", json!(at)),
        ("ok", json!(true)),
        ("error", Value::Null),
        ("report_json", json!(json)),
        ("last_ok_at", json!(at)),
    ])
}

/// Writes `values` in the host's one row, and commits.
pub(crate) async fn put(
    mut tx: Tx,
    host: &str,
    values: &[(&'static str, Value)],
) -> Result<(), CommandError> {
    let table = reports();
    if !tx.add_row(&table, host, values).await? {
        tx.set_rows(&table, &Find::all().eq("host_id", host), values)
            .await?;
    }
    tx.commit().await
}

/// The report is stored either way: metering never silences a host.
pub(crate) async fn counted(
    tx: Result<Tx, CommandError>,
    host: &str,
    at: &str,
    report: &StatusReport,
) {
    let counted = async { crate::usage::record(tx?, host, at, report).await };
    if let Err(e) = counted.await {
        tracing::warn!(host = %host, error = %e, "fleet usage not counted");
    }
}

pub struct KeepReport {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for KeepReport {
    const NAME: &'static str = "fleet.report.keep";
    const DESCRIPTION: &'static str = "System only: keep what a host's agent answered.";
    const PERMISSION: &'static str = KEEP_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    const CALLERS: &'static [Caller] = Caller::JOBS;
    type Input = KeepInput;
    type Output = Value;

    async fn execute(&self, _: &Ctx, input: KeepInput) -> Result<Value, CommandError> {
        let KeepInput {
            host,
            at,
            report,
            error,
        } = input;
        let (values, report) = match (report, error) {
            (Some(report), None) => {
                let report: StatusReport =
                    serde_json::from_value(report).map_err(anyhow::Error::from)?;
                (seen(&at, &report)?, Some(report))
            }
            // A failed poll keeps the last good report and `last_ok_at`.
            (None, Some(error)) => {
                let values = vec![
                    ("received_at", json!(at)),
                    ("ok", json!(false)),
                    ("error", json!(error)),
                ];
                (values, None)
            }
            _ => return Err(anyhow::anyhow!("a report or an error").into()),
        };
        let tx = self.db.write(Self::NAME).await?;
        put(tx, &host, &values).await?;
        if let Some(report) = report {
            counted(self.db.write(Self::NAME).await, &host, &at, &report).await;
        }
        Ok(json!({}))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HostRow {
    pub host_id: String,
    pub received_at: String,
    pub ok: bool,
    pub error: Option<String>,
    pub report: Option<StatusReport>,
    pub last_ok_at: Option<String>,
}

/// Where the server keeps what hosts answer, and reads it back. Writing is
/// [`KeepReport`]'s alone: the server implements this by running it.
#[async_trait]
pub trait FleetStore: Send + Sync {
    async fn record_ok(&self, host_id: &str, at: &str, report: &StatusReport)
    -> anyhow::Result<()>;
    async fn record_err(&self, host_id: &str, at: &str, error: &str) -> anyhow::Result<()>;
    /// Every host's latest row, ordered by host id.
    async fn latest(&self) -> anyhow::Result<Vec<HostRow>>;
}

/// Reads of the latest answers.
pub struct SqliteFleetStore {
    pool: SqlitePool,
}

impl SqliteFleetStore {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Every host's latest row, ordered by host id.
    pub async fn latest(&self) -> anyhow::Result<Vec<HostRow>> {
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
