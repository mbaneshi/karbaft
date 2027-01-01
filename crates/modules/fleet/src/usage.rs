//! `fleet_site_day`: one line per site per day of what the site used, built
//! from each host report (metering). Days are Tehran days. No personal data.
//! A line is deleted [`KEEP_DAYS`] days after its day.
//!
//! Processor time, slowings and restarts arrive as counters of the site's
//! current run. A day holds what they grew by; when a counter started again
//! (a restart, an upgrade, a reboot) the new value is counted, so what the
//! old run used after its last report is lost, never counted twice. The first
//! report of a site counts nothing.

use karb_core::sdk::{
    Column, Command, CommandError, Db, Find, Read, SideTable, Value, anyhow, json, sqlx,
};
use karb_fleet_proto::{SiteUsage, StatusReport};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::collections::BTreeMap;

/// How long a day's line is kept.
pub const KEEP_DAYS: u64 = 400;
/// How many days one look back returns.
pub const MONTH_DAYS: i64 = 31;

/// One line a site a day, with the columns the table had before it was declared.
pub(crate) fn days_table() -> SideTable {
    let line = Column::Machine {
        max: 4096,
        made_by: "the control room, from the host's numbers",
    };
    SideTable::new("fleet_site_day")
        .key("host_id", Column::Id)
        .key("site", Column::Id)
        .key("day", Column::Day)
        .required("line_json", line)
        .kept_for_ever("400 days: older ones are dropped with the next new day")
        .unlogged("usage counted from each report")
}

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
    /// A day's line as the dashboard reads it, with what is near its limit.
    pub fn to_json(&self) -> Value {
        let mut v = json!(self);
        v["warnings"] = json!(self.warnings());
        v
    }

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

/// The longest day's line the table takes.
const LINE_MAX: usize = 4096;

/// Whether the key column takes a host's own name for a site.
fn fits_key(name: &str) -> bool {
    let refused = |c: char| c.is_whitespace() || c.is_control();
    !name.is_empty() && name.len() <= 100 && !name.contains(refused)
}

/// Counts one host report into the day's lines. A site without `usage` (an
/// old host) gets none.
pub(crate) async fn record(
    db: &Db,
    host_id: &str,
    at: &str,
    report: &StatusReport,
) -> anyhow::Result<()> {
    let Some(day) = day_of(at) else {
        return Ok(());
    };
    let mut new_day = false;
    let table = days_table();
    let mut tx = db.write(crate::store::KeepReport::NAME).await?;
    let mut skipped = Vec::new();
    for site in &report.sites {
        let Some(u) = &site.usage else { continue };
        // What the table would refuse is left out alone: the whole report's
        // count is one write.
        if !fits_key(&site.site) {
            skipped.push(site.site.as_str());
            continue;
        }
        let latest = Find::all()
            .eq("host_id", host_id)
            .eq("site", site.site.as_str())
            .order_by("day")
            .descending()
            .limit(1);
        let prev = tx.rows(&table, &latest).await?;
        let prev: Option<Line> = prev
            .first()
            .and_then(|row| row["line_json"].as_str())
            .and_then(|j| serde_json::from_str(j).ok());
        // A report older than what is already counted adds nothing.
        if prev.as_ref().is_some_and(|p| p.day.at.as_str() > at) {
            continue;
        }
        new_day |= prev.as_ref().is_none_or(|p| p.day.day != day);
        let line = serde_json::to_string(&next(prev, &day, at, u))?;
        if line.len() > LINE_MAX {
            skipped.push(site.site.as_str());
            continue;
        }
        let line = json!(line);
        let key = [("site", json!(site.site)), ("day", json!(day))];
        let values = [key[0].clone(), key[1].clone(), ("line_json", line.clone())];
        if !tx.add_row(&table, host_id, &values).await? {
            let this = Find::all()
                .eq("host_id", host_id)
                .eq("site", site.site.as_str())
                .eq("day", day.as_str());
            tx.set_rows(&table, &this, &[("line_json", line)]).await?;
        }
    }
    for site in skipped {
        tracing::warn!(host = %host_id, ?site, "fleet usage: a site not counted");
    }
    if new_day
        && let Some(oldest) = chrono::NaiveDate::parse_from_str(&day, "%Y-%m-%d")
            .ok()
            .and_then(|d| d.checked_sub_days(chrono::Days::new(KEEP_DAYS)))
    {
        let old = Find::all().lt("day", oldest.format("%Y-%m-%d").to_string());
        tx.drop_rows(&table, &old).await?;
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
pub(crate) async fn month(
    read: &mut Read,
    host_id: &str,
    site: &str,
) -> Result<Vec<SiteDay>, CommandError> {
    let find = Find::all()
        .eq("host_id", host_id)
        .eq("site", site)
        .order_by("day")
        .descending()
        .limit(MONTH_DAYS as u32);
    let rows = read.rows(&days_table(), &find).await?;
    let lines = rows.iter().filter_map(|r| r["line_json"].as_str());
    Ok(lines
        .filter_map(|j| serde_json::from_str::<Line>(j).ok())
        .map(|line| line.day)
        .collect())
}
