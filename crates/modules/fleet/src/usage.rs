//! `fleet_site_day`: one line per site per day of what the site used, built
//! from each host report (metering). Days are Tehran days. No personal data.
//! A line is deleted [`KEEP_DAYS`] days after its day.
//!
//! Processor time, slowings and restarts arrive as counters of the site's
//! current run. A day holds what they grew by; when a counter started again
//! (a restart, an upgrade, a reboot) the new value is counted, so what the
//! old run used after its last report is lost, never counted twice. The first
//! report of a site counts nothing.

use karb_core::sdk::{anyhow, sqlx};
use karb_fleet_proto::{SiteUsage, StatusReport};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::collections::BTreeMap;

/// How long a day's line is kept.
pub const KEEP_DAYS: u64 = 400;
/// How many days one look back returns.
pub const MONTH_DAYS: i64 = 31;

pub(crate) const SETUP: &str = "
CREATE TABLE IF NOT EXISTS fleet_site_day (
    host_id TEXT NOT NULL,
    site TEXT NOT NULL,
    day TEXT NOT NULL,
    line_json TEXT NOT NULL,
    PRIMARY KEY (host_id, site, day)
);
";

/// One day of one site. A number no report has carried is `None`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SiteDay {
    pub day: String,
    /// The last report counted into this line.
    pub at: String,
    /// Memory at the last report, and the most seen at any report of the day.
    pub memory_bytes: Option<u64>,
    pub memory_most_bytes: Option<u64>,
    /// The most since the site's unit last started, which may be before today.
    pub memory_peak_bytes: Option<u64>,
    pub memory_high_bytes: Option<u64>,
    pub memory_max_bytes: Option<u64>,
    /// How often the memory limit slowed the site today.
    pub slowed: u64,
    pub cpu_used_nsec: u64,
    pub cpu_quota_percent: Option<u64>,
    /// Automatic restarts today.
    pub restarts: u64,
    pub data_bytes: Option<u64>,
    pub files_bytes: Option<u64>,
    pub database_bytes: Option<u64>,
}

impl SiteDay {
    /// What is near its limit: `memory_slowed`, `memory_peak`, `cpu`,
    /// `restarts`. Disk has no limit per site.
    pub fn warnings(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.slowed > 0 {
            out.push("memory_slowed");
        }
        if matches!((self.memory_peak_bytes, self.memory_high_bytes), (Some(p), Some(h)) if p >= h)
        {
            out.push("memory_peak");
        }
        // 80% of what the quota allows in a whole day.
        if self
            .cpu_quota_percent
            .is_some_and(|q| q > 0 && self.cpu_used_nsec >= q.saturating_mul(691_200_000_000))
        {
            out.push("cpu");
        }
        if self.restarts > 0 {
            out.push("restarts");
        }
        out
    }
}

/// A stored line: the day, and the counters as last reported.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Line {
    #[serde(flatten)]
    day: SiteDay,
    run: Option<String>,
    cpu_nsec: Option<u64>,
    slowed_total: Option<u64>,
    restarts_total: Option<u64>,
}

/// The Tehran day (+03:30, no summer time) of an RFC 3339 instant.
pub fn day_of(at: &str) -> Option<String> {
    let t = chrono::DateTime::parse_from_rfc3339(at).ok()?;
    let tehran = chrono::FixedOffset::east_opt(3 * 3600 + 1800)?;
    Some(t.with_timezone(&tehran).format("%Y-%m-%d").to_string())
}

fn grown(same_run: bool, before: Option<u64>, now: Option<u64>) -> u64 {
    match (before, now) {
        (Some(before), Some(now)) if same_run && now >= before => now - before,
        (Some(_), Some(now)) => now,
        _ => 0,
    }
}

fn next(prev: Option<Line>, day: &str, at: &str, u: &SiteUsage) -> Line {
    let prev = prev.unwrap_or_default();
    let same_run = u.run.is_none() || u.run == prev.run;
    let cpu = grown(same_run, prev.cpu_nsec, u.cpu_nsec);
    let slowed = grown(same_run, prev.slowed_total, u.memory_slowed);
    // systemd keeps this count across automatic restarts, each a new run, so
    // only a count that went down has started again.
    let restarts = grown(true, prev.restarts_total, u.restarts);
    let old = if prev.day.day == day {
        prev.day
    } else {
        SiteDay::default()
    };
    Line {
        day: SiteDay {
            day: day.to_owned(),
            at: at.to_owned(),
            memory_bytes: u.memory_bytes.or(old.memory_bytes),
            memory_most_bytes: u.memory_bytes.max(old.memory_most_bytes),
            memory_peak_bytes: u.memory_peak_bytes.max(old.memory_peak_bytes),
            memory_high_bytes: u.memory_high_bytes.or(old.memory_high_bytes),
            memory_max_bytes: u.memory_max_bytes.or(old.memory_max_bytes),
            slowed: old.slowed.saturating_add(slowed),
            cpu_used_nsec: old.cpu_used_nsec.saturating_add(cpu),
            cpu_quota_percent: u.cpu_quota_percent.or(old.cpu_quota_percent),
            restarts: old.restarts.saturating_add(restarts),
            data_bytes: u.data_bytes.or(old.data_bytes),
            files_bytes: u.files_bytes.or(old.files_bytes),
            database_bytes: u.database_bytes.or(old.database_bytes),
        },
        run: u.run.clone().or(prev.run),
        cpu_nsec: u.cpu_nsec.or(prev.cpu_nsec),
        slowed_total: u.memory_slowed.or(prev.slowed_total),
        restarts_total: u.restarts.or(prev.restarts_total),
    }
}

/// Counts one host report into the day's lines. A site without `usage` (an
/// old host) gets none.
pub(crate) async fn record(
    pool: &SqlitePool,
    host_id: &str,
    at: &str,
    report: &StatusReport,
) -> anyhow::Result<()> {
    let Some(day) = day_of(at) else {
        return Ok(());
    };
    let mut new_day = false;
    // The first thing this does is read, then it writes. A deferred
    // transaction that reads first and asks for the write lock afterwards is
    // refused at once ("database is locked", no waiting) when another writer
    // committed in between. So the write lock is taken at the start, and a
    // second report waits its `busy_timeout` instead. Limit: this has no turn
    // in the write queue (#608); the sdk has no queued write on a pool, and a
    // few hosts reporting about once a minute need no more.
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    for site in &report.sites {
        let Some(u) = &site.usage else { continue };
        let prev: Option<(String,)> = sqlx::query_as(
            "SELECT line_json FROM fleet_site_day WHERE host_id = ?1 AND site = ?2
             ORDER BY day DESC LIMIT 1",
        )
        .bind(host_id)
        .bind(&site.site)
        .fetch_optional(&mut *tx)
        .await?;
        let prev: Option<Line> = prev.and_then(|(j,)| serde_json::from_str(&j).ok());
        // A report older than what is already counted adds nothing.
        if prev.as_ref().is_some_and(|p| p.day.at.as_str() > at) {
            continue;
        }
        new_day |= prev.as_ref().is_none_or(|p| p.day.day != day);
        let line = next(prev, &day, at, u);
        sqlx::query(
            "INSERT INTO fleet_site_day (host_id, site, day, line_json) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(host_id, site, day) DO UPDATE SET line_json = excluded.line_json",
        )
        .bind(host_id)
        .bind(&site.site)
        .bind(&day)
        .bind(serde_json::to_string(&line)?)
        .execute(&mut *tx)
        .await?;
    }
    if new_day
        && let Some(oldest) = chrono::NaiveDate::parse_from_str(&day, "%Y-%m-%d")
            .ok()
            .and_then(|d| d.checked_sub_days(chrono::Days::new(KEEP_DAYS)))
    {
        sqlx::query("DELETE FROM fleet_site_day WHERE day < ?1")
            .bind(oldest.format("%Y-%m-%d").to_string())
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

fn days(rows: Vec<(String, String)>) -> impl Iterator<Item = (String, SiteDay)> {
    rows.into_iter().filter_map(|(site, j)| {
        let line: Line = serde_json::from_str(&j).ok()?;
        Some((site, line.day))
    })
}

/// Every site of a host that has a line for `day`.
pub async fn of_day(
    pool: &SqlitePool,
    host_id: &str,
    day: &str,
) -> anyhow::Result<BTreeMap<String, SiteDay>> {
    let rows = sqlx::query_as(
        "SELECT site, line_json FROM fleet_site_day WHERE host_id = ?1 AND day = ?2",
    )
    .bind(host_id)
    .bind(day)
    .fetch_all(pool)
    .await?;
    Ok(days(rows).collect())
}

/// The last [`MONTH_DAYS`] lines of one site, newest first.
pub async fn month(pool: &SqlitePool, host_id: &str, site: &str) -> anyhow::Result<Vec<SiteDay>> {
    let rows = sqlx::query_as(
        "SELECT site, line_json FROM fleet_site_day WHERE host_id = ?1 AND site = ?2
         ORDER BY day DESC LIMIT ?3",
    )
    .bind(host_id)
    .bind(site)
    .bind(MONTH_DAYS)
    .fetch_all(pool)
    .await?;
    Ok(days(rows).map(|(_, d)| d).collect())
}
