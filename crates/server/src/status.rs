//! `karb status` (#58, D2): the operator's full picture of one site,
//! read from its database without writing to it.
//!
//! `/readyz` answers one question for a load balancer or a deploy: can this
//! process serve? This report answers the operator's: what needs attention?
//! It holds what `/readyz` deliberately leaves out: outbox backlog and
//! failures, configured providers, backup age. Its level is `healthy`,
//! `degraded` or `critical` (exit 0 / 1 / 2). A provider or outbox problem
//! is `degraded`, never `critical` by itself: the site still serves.

use chrono::{DateTime, Utc};
use karb_core::{
    backup, clock, config::Config, db, eventlog, notify::NotifySettings, retention, settings,
};
use sqlx::SqlitePool;
use std::fmt;
use std::path::Path;

/// A due message waiting this long means deliveries are stuck.
pub const OUTBOX_MAX_WAIT_MINUTES: i64 = 15;
/// The heartbeat (written every 30 s by a running server) older than this
/// means the server is down or cannot write.
pub const HEARTBEAT_MAX_AGE_SECS: i64 = 90;
/// Backups run daily; older than this is overdue.
pub const BACKUP_MAX_AGE_HOURS: i64 = 26;

/// The modules whose visitor requests tell the owner (`notify::owner`): a
/// contact form (leads) and a purchase request (shop).
pub const REQUEST_MODULES: &[&str] = &["leads", "shop"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Healthy,
    Degraded,
    Critical,
}

impl Level {
    pub fn exit_code(self) -> i32 {
        match self {
            Level::Healthy => 0,
            Level::Degraded => 1,
            Level::Critical => 2,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Level::Healthy => "healthy",
            Level::Degraded => "degraded",
            Level::Critical => "critical",
        }
    }
}

/// One line of the report and how much it matters.
#[derive(Debug, Clone)]
pub struct Item {
    pub name: &'static str,
    pub level: Level,
    pub detail: String,
}

#[derive(Debug, Clone, Default)]
pub struct Report {
    pub items: Vec<Item>,
}

impl Report {
    pub fn level(&self) -> Level {
        self.items
            .iter()
            .map(|i| i.level)
            .max()
            .unwrap_or(Level::Healthy)
    }

    fn push(&mut self, name: &'static str, level: Level, detail: impl Into<String>) {
        self.items.push(Item {
            name,
            level,
            detail: detail.into(),
        });
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for i in &self.items {
            writeln!(f, "{:<10} {:<9} {}", i.name, i.level.as_str(), i.detail)?;
        }
        write!(f, "overall    {}", self.level().as_str())
    }
}

/// Opens the site's database read-only and reports on it. A database that
/// cannot be opened is itself a critical finding.
pub async fn report(config: &Config, backup_dir: Option<&Path>, now: DateTime<Utc>) -> Report {
    match db::open_read_only(&config.data_dir).await {
        Ok(pool) => collect(&pool, config, backup_dir, now).await,
        Err(e) => {
            let mut r = Report::default();
            r.push("database", Level::Critical, format!("{e:#}"));
            r
        }
    }
}

pub async fn collect(
    pool: &SqlitePool,
    config: &Config,
    backup_dir: Option<&Path>,
    now: DateTime<Utc>,
) -> Report {
    let mut r = Report::default();

    match db::migration_status(pool).await {
        Ok((a, c)) if a == c => r.push("migrations", Level::Healthy, format!("{a} of {c} applied")),
        Ok((a, c)) => r.push(
            "migrations",
            Level::Critical,
            format!("{a} of {c} applied: run `karb migrate`"),
        ),
        Err(e) => r.push("migrations", Level::Critical, format!("unreadable: {e:#}")),
    }

    let heartbeat: Result<Option<String>, _> =
        sqlx::query_scalar("SELECT at FROM heartbeat WHERE id = 1")
            .fetch_optional(pool)
            .await;
    match heartbeat.map(|t| t.as_deref().and_then(parse)) {
        Ok(Some(at)) => {
            let age = (now - at).num_seconds().max(0);
            if age <= HEARTBEAT_MAX_AGE_SECS {
                r.push("heartbeat", Level::Healthy, format!("written {age} s ago"));
            } else {
                r.push(
                    "heartbeat",
                    Level::Critical,
                    format!("written {age} s ago: the server is down or cannot write"),
                );
            }
        }
        Ok(None) => r.push(
            "heartbeat",
            Level::Critical,
            "never written: the server has not run",
        ),
        Err(e) => r.push("heartbeat", Level::Critical, format!("unreadable: {e}")),
    }

    match eventlog::verify(pool).await {
        Ok(v) => match v.first_bad_seq {
            None => r.push(
                "audit",
                Level::Healthy,
                format!("chain ok, {} events", v.rows),
            ),
            Some(seq) => r.push(
                "audit",
                Level::Critical,
                format!("chain broken at seq {seq}"),
            ),
        },
        Err(e) => r.push("audit", Level::Critical, format!("verify failed: {e:#}")),
    }

    let has_messenger = config.bale.is_some();
    outbox(&mut r, pool, now, has_messenger).await;
    run_once_jobs(&mut r, pool, now).await;
    stored_country(&mut r, pool).await;

    let ai: Vec<&str> = config.ai.iter().map(|a| a.id.as_str()).collect();
    r.push(
        "providers",
        Level::Healthy,
        format!(
            "messenger: {}; ai: {}",
            if has_messenger { "bale" } else { "none" },
            if ai.is_empty() {
                "none".to_owned()
            } else {
                ai.join(", ")
            }
        ),
    );

    sms(&mut r, pool, config).await;

    match alerts(pool, config).await {
        Ok(a) if a.unheard() => r.push(
            "alerts",
            Level::Degraded,
            "requests arrive but nobody is alerted: link a Bale chat or set a mobile \
             on the Notifications page (/settings/notify)",
        ),
        Ok(a) => r.push("alerts", Level::Healthy, a.to_string()),
        Err(e) => r.push("alerts", Level::Degraded, format!("unreadable: {e:#}")),
    }

    held_back_prices(&mut r, pool, config).await;

    key_files(&mut r, config);

    r.push(
        "tasks",
        Level::Healthy,
        "restarts are not observable from here; see the service log",
    );

    match backup_dir {
        None => r.push("backup", Level::Healthy, "not checked (pass --backup-dir)"),
        Some(dir) => match backup::latest(dir) {
            Ok(Some(at)) => {
                let hours = (now - at).num_hours();
                let level = if hours > BACKUP_MAX_AGE_HOURS {
                    Level::Degraded
                } else {
                    Level::Healthy
                };
                r.push("backup", level, format!("latest taken {hours} h ago"));
            }
            Ok(None) => r.push("backup", Level::Degraded, "no backup found"),
            Err(e) => r.push("backup", Level::Degraded, format!("unreadable: {e}")),
        },
    }

    r
}

/// The outbox's numbers behind the `outbox` line (also on the owner's
/// overview, `GET /v1/overview`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutboxCounts {
    pub pending: i64,
    /// Minutes since the oldest due pending message was due.
    pub oldest_due_minutes: Option<i64>,
    pub failed_24h: i64,
    pub failed: i64,
}

impl OutboxCounts {
    /// Whether deliveries look stuck (a due message waited too long).
    pub fn stuck(&self) -> bool {
        self.oldest_due_minutes
            .is_some_and(|m| m >= OUTBOX_MAX_WAIT_MINUTES)
    }
}

pub async fn outbox_counts(pool: &SqlitePool, now: DateTime<Utc>) -> sqlx::Result<OutboxCounts> {
    let (pending, oldest_due, failed_24h, failed): (i64, Option<String>, i64, i64) =
        sqlx::query_as(
            "SELECT
            (SELECT COUNT(*) FROM outbox WHERE status = 'pending'),
            (SELECT MIN(next_at) FROM outbox WHERE status = 'pending' AND next_at <= ?1),
            (SELECT COUNT(*) FROM outbox WHERE status = 'failed' AND next_at > ?2),
            (SELECT COUNT(*) FROM outbox WHERE status = 'failed')",
        )
        .bind(clock::to_db(now))
        .bind(clock::to_db(now - chrono::Duration::hours(24)))
        .fetch_one(pool)
        .await?;
    Ok(OutboxCounts {
        pending,
        oldest_due_minutes: oldest_due
            .as_deref()
            .and_then(parse)
            .map(|t| (now - t).num_minutes().max(0)),
        failed_24h,
        failed,
    })
}

/// Messages still waiting to be sent (new ones and failed attempts that will
/// be tried again): how many, and when the oldest was queued. While there is
/// one, no screen may say every message was sent.
pub async fn outbox_waiting(pool: &SqlitePool) -> sqlx::Result<(i64, Option<String>)> {
    karb_core::outbox::waiting(pool).await
}

async fn outbox(r: &mut Report, pool: &SqlitePool, now: DateTime<Utc>, has_messenger: bool) {
    let counts = match outbox_counts(pool, now).await {
        Ok(c) => c,
        Err(e) => {
            r.push("outbox", Level::Degraded, format!("unreadable: {e}"));
            return;
        }
    };
    let OutboxCounts {
        pending,
        oldest_due_minutes,
        failed_24h,
        failed,
    } = counts;
    // Every terminal failure stays listed until retried (K7, H0-9); only a
    // recent one makes the site degraded.
    let mut detail =
        format!("{pending} pending, {failed_24h} failed in 24 h, {failed} failed in all");
    if failed > 0 {
        detail.push_str(" (listed at /v1/outbox/failures, retry with outbox.retry)");
    }
    if let Some(m) = oldest_due_minutes {
        detail.push_str(&format!(", oldest due {m} min ago"));
    }
    let stuck = counts.stuck();
    if pending > 0 && !has_messenger {
        detail.push_str("; no messenger configured, messages wait");
    }
    let level = if failed_24h > 0 || stuck || (pending > 0 && !has_messenger) {
        Level::Degraded
    } else {
        Level::Healthy
    };
    r.push("outbox", level, detail);
}

/// The run-once jobs that used up their attempts, while retention keeps
/// them. Like the outbox, only a recent one makes the site degraded. Command
/// names and counts only: a job's key and input hold a record's id.
async fn run_once_jobs(r: &mut Report, pool: &SqlitePool, now: DateTime<Utc>) {
    let rows: sqlx::Result<Vec<(String, i64, i64)>> = sqlx::query_as(
        "SELECT command, COUNT(*), SUM(finished_at > ?) FROM job_once
         WHERE status = 'failed' GROUP BY command ORDER BY command",
    )
    .bind(clock::to_db(now - chrono::Duration::hours(24)))
    .fetch_all(pool)
    .await;
    let rows = match rows {
        Ok(rows) => rows,
        Err(e) => {
            r.push("jobs", Level::Degraded, format!("unreadable: {e}"));
            return;
        }
    };
    let failed: i64 = rows.iter().map(|(_, n, _)| n).sum();
    let recent: i64 = rows.iter().map(|(_, _, n)| n).sum();
    let mut detail = format!(
        "{recent} failed in 24 h, {failed} failed in {} days",
        retention::JOB_ONCE_DAYS
    );
    if failed > 0 {
        let names: Vec<String> = rows.iter().map(|(c, n, _)| format!("{c} {n}")).collect();
        detail.push_str(&format!(" ({})", names.join(", ")));
    }
    let level = if recent > 0 {
        Level::Degraded
    } else {
        Level::Healthy
    };
    r.push("jobs", level, detail);
}

/// A line only when the stored country cannot be read. Never its value.
async fn stored_country(r: &mut Report, pool: &SqlitePool) {
    let read = match pool.acquire().await {
        Ok(mut conn) => settings::country_in(&mut conn).await.is_ok(),
        Err(_) => false,
    };
    if !read {
        r.push(
            "country",
            Level::Degraded,
            "the stored country cannot be read",
        );
    }
}

/// Whether an owner alert has somewhere to go (#321). On 2026-12-14 a form
/// stored requests while the Notifications page was empty, and nothing said
/// so.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alerts {
    /// A module in [`REQUEST_MODULES`] is switched on.
    pub takes_requests: bool,
    /// A Bale chat is linked.
    pub bale: bool,
    /// A mobile is set, whether or not the site can send it an SMS.
    pub number: bool,
    /// A mobile is set and the site has an SMS provider to reach it.
    pub sms: bool,
}

impl Alerts {
    /// Requests arrive but nobody is alerted.
    pub fn unheard(&self) -> bool {
        self.takes_requests && !self.bale && !self.sms
    }

    /// Unheard although the owner did their part: a mobile is set and the
    /// site has no SMS provider to send to it.
    pub fn no_provider(&self) -> bool {
        self.unheard() && self.number
    }
}

impl fmt::Display for Alerts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let target = match (self.bale, self.sms) {
            (true, true) => "bale, sms",
            (true, false) => "bale",
            (false, true) => "sms",
            (false, false) => "none",
        };
        write!(f, "owner target: {target}")?;
        if !self.takes_requests {
            write!(f, "; no module takes visitor requests")?;
        }
        Ok(())
    }
}

pub async fn alerts(pool: &SqlitePool, config: &Config) -> anyhow::Result<Alerts> {
    let marks = vec!["?"; REQUEST_MODULES.len()].join(", ");
    let sql =
        format!("SELECT COUNT(*) FROM site_modules WHERE enabled = 1 AND module IN ({marks})");
    let mut q = sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(sql));
    for m in REQUEST_MODULES {
        q = q.bind(*m);
    }
    let on = q.fetch_one(pool).await?;
    let stored: Option<String> =
        sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'notify'"#)
            .fetch_optional(pool)
            .await?;
    let notify: NotifySettings = match stored {
        Some(v) => settings::typed_group(serde_json::from_str(&v)?)?,
        None => NotifySettings::default(),
    };
    let set = |v: &Option<String>| v.as_deref().is_some_and(|s| !s.trim().is_empty());
    Ok(Alerts {
        takes_requests: on > 0,
        bale: set(&notify.bale_chat_id),
        number: set(&notify.sms_phone),
        sms: set(&notify.sms_phone) && !config.sms.is_empty(),
    })
}

/// The `sms` line: providers in failover order, and since when the phone
/// gateway has been failing (#318, recorded by `sms_alarm`).
async fn sms(r: &mut Report, pool: &SqlitePool, config: &Config) {
    if config.sms.is_empty() {
        r.push("sms", Level::Healthy, "none");
        return;
    }
    let order: Vec<&str> = config.sms.iter().map(|s| s.provider.as_str()).collect();
    let mut detail = format!("{} (failover order)", order.join(", "));
    let mut level = Level::Healthy;
    if order.contains(&"smsgate") {
        match crate::sms_alarm::recorded_failing(pool, "smsgate").await {
            Ok(None) => {}
            Ok(Some(since)) => {
                level = Level::Degraded;
                detail.push_str(&format!(
                    "; smsgate failing since {since}: check the phone (battery, network, app)"
                ));
            }
            Err(e) => {
                level = Level::Degraded;
                detail.push_str(&format!("; smsgate state unreadable: {e}"));
            }
        }
    }
    r.push("sms", level, detail);
}

/// Prices of the config file that wait for the operator's word.
async fn held_back_prices(r: &mut Report, pool: &SqlitePool, config: &Config) {
    let Some(list) = config.wallet.as_ref().and_then(|w| w.prices.as_ref()) else {
        return;
    };
    // An unreadable table is the migrations line's finding.
    let held = karb_core::entitlement::held_back(pool)
        .await
        .unwrap_or_default();
    let waiting: Vec<String> = held
        .into_iter()
        .filter(|m| {
            let name = format!("feature:module:{m}");
            list.units.iter().any(|u| u.capability == name)
        })
        .collect();
    if !waiting.is_empty() {
        r.push(
            "prices",
            Level::Degraded,
            format!(
                "[wallet.prices] not applied to {} (off at the upgrade): run `karb wallet \
                 prices set --config <config> --file <list> --off-modules grant|sell`",
                waiting.join(", ")
            ),
        );
    }
}

/// Each provider key file (#128) must be readable and non-empty, or that
/// provider fails at the next start. Reports the path and the reason, never
/// the content.
fn key_files(r: &mut Report, config: &Config) {
    let mut files: Vec<(&str, &Path)> = config
        .sms
        .iter()
        .map(|s| ("[[sms]] key_file", s.key_file.as_path()))
        .collect();
    if let Some(s3) = &config.storage.s3 {
        files.push(("[storage.s3] secret_key_file", s3.secret_key_file.as_path()));
    }
    if files.is_empty() {
        r.push("keys", Level::Healthy, "no key files configured");
        return;
    }
    let mut bad = Vec::new();
    for (what, path) in &files {
        match std::fs::read(path) {
            Ok(b) if b.iter().all(u8::is_ascii_whitespace) => {
                bad.push(format!("{what} {} is empty", path.display()))
            }
            Ok(_) => {}
            Err(e) => bad.push(format!(
                "{what} {} unreadable: {}",
                path.display(),
                e.kind()
            )),
        }
    }
    if bad.is_empty() {
        r.push("keys", Level::Healthy, format!("{} readable", files.len()));
    } else {
        r.push(
            "keys",
            Level::Degraded,
            format!("{} (see deploy/README.md, provider keys)", bad.join("; ")),
        );
    }
}

fn parse(t: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(t)
        .ok()
        .map(|t| t.with_timezone(&Utc))
}
