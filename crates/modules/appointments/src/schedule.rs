//! A booking's own run-once jobs (#702): `hold:<id>` runs
//! `appointment.hold.expire` when its hold lapses, and `remind:<id>` runs
//! `appointment.remind` at its reminder time. The `Booking` hooks call
//! [`sync`] on every write, inside the write's own transaction, so placing a
//! hold, booking, confirming, cancelling, moving (a reschedule or an edit)
//! and deleting all keep the jobs in step, whatever path wrote the booking.
//! The hourly `appointment.run_due` calls [`sync`] too, for every booking
//! that still wants a job, so one without (made before the upgrade, written
//! around the hooks, or whose job was lost) gets one; and drops, by [`forget`],
//! the records of bookings that no longer want one.
//!
//! Keys hold the booking id only (a UUID), never personal data.

use crate::occupancy::db_time;
use crate::own::place_zone;
use crate::switches::Effective;
use chrono::{DateTime, Duration, LocalResult, NaiveDate, NaiveDateTime, TimeZone, Utc};
use chrono_tz::Tz;
use karb_core::sdk::{
    Column, CommandError, Find, Lane, Once, RecordHook, SideTable, Tx, Value, anyhow, json,
};

/// The permissions the booking jobs run with.
const PERMS: &[&str] = &["appointment:system"];
pub(crate) const EXPIRE: &str = "appointment.hold.expire";
pub(crate) const REMIND: &str = "appointment.remind";

/// The time each live key was last scheduled for and the job that holds it,
/// so a rewrite that does not move it leaves its job alone, and one that does
/// cancels and reschedules.
pub const SETUP: &str = "CREATE TABLE IF NOT EXISTS appointments_job_at (key TEXT PRIMARY KEY, run_at TEXT NOT NULL, job_id TEXT NOT NULL);";

/// The same table, declared.
pub(crate) fn jobs() -> SideTable {
    SideTable::new("appointments_job_at")
        .key("key", Column::Id)
        .required("run_at", Column::Moment)
        .required("job_id", Column::Id)
        .kept_for_ever(
            "not for ever: a booking's rows go with it, by its hooks and the hourly pass; \
             the key is `hold:` or `remind:` and its id, so `goes_with` can't find them",
        )
}

/// The statuses that get the day-before reminder (as `run_due` always had).
pub(crate) const REMINDED: &[&str] = &["booked", "confirmed"];

fn time(v: &Value) -> Option<DateTime<Utc>> {
    v.as_str()
        .and_then(|t| DateTime::parse_from_rfc3339(t).ok())
        .map(|t| t.with_timezone(&Utc))
}

/// A local wall-clock time in `tz` as UTC. In a gap (clocks moved forward)
/// it is the same wall time one hour later, the first valid time after the
/// gap for a one-hour shift; when the clock repeats, the first occurrence.
fn local_to_utc(tz: Tz, t: NaiveDateTime) -> Option<DateTime<Utc>> {
    let at = match tz.from_local_datetime(&t) {
        LocalResult::Single(a) | LocalResult::Ambiguous(a, _) => a,
        LocalResult::None => tz
            .from_local_datetime(&(t + Duration::hours(1)))
            .earliest()?,
    };
    Some(at.with_timezone(&Utc))
}

/// When a held booking's hold lapses.
fn hold_at(data: &Value) -> Option<DateTime<Utc>> {
    if data["status"].as_str() != Some("held") {
        return None;
    }
    time(&data["hold_expires_at"])
}

/// When the booking is to be reminded: the local day before its date at the
/// reminder hour, in its location's timezone. None when it gets no reminder
/// (not booked or confirmed, already reminded, no number, reminder off) or when
/// its own local day has begun: `run_due` never reminded a same-day booking.
pub(crate) async fn reminder_at(
    hook: &mut RecordHook<'_>,
    data: &Value,
    now: DateTime<Utc>,
) -> Option<DateTime<Utc>> {
    if !data["status"]
        .as_str()
        .is_some_and(|s| REMINDED.contains(&s))
        || !data["reminded_at"].is_null()
        || data["mobile"].as_str().is_none_or(str::is_empty)
    {
        return None;
    }
    let eff = serde_json::from_value::<Effective>(data["switches"].clone()).ok()?;
    if !eff.reminder {
        return None;
    }
    let day = data["local_date"]
        .as_str()
        .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())?;
    let tz = zone(hook, data["location"].as_str().unwrap_or_default()).await;
    let day_start = local_to_utc(tz, day.and_hms_opt(0, 0, 0)?)?;
    if now >= day_start {
        return None;
    }
    let local = (day - Duration::days(1)).and_hms_opt(u32::from(eff.reminder_hour), 0, 0)?;
    local_to_utc(tz, local)
}

/// Brings the booking's two jobs in line with its data. Returns whether it
/// changed anything.
pub(crate) async fn sync(
    hook: &mut RecordHook<'_>,
    id: &str,
    data: &Value,
    now: DateTime<Utc>,
) -> anyhow::Result<bool> {
    let hold = hold_at(data);
    let a = put(hook, &format!("hold:{id}"), EXPIRE, id, hold).await?;
    let remind = reminder_at(hook, data, now).await;
    let b = put(hook, &format!("remind:{id}"), REMIND, id, remind).await?;
    Ok(a || b)
}

/// Cancels both jobs of a deleted booking.
pub(crate) async fn drop_all(hook: &mut RecordHook<'_>, id: &str) -> anyhow::Result<()> {
    put(hook, &format!("hold:{id}"), EXPIRE, id, None).await?;
    put(hook, &format!("remind:{id}"), REMIND, id, None).await?;
    Ok(())
}

/// Drops the record under `key` when its booking is gone or no longer wants
/// that job at `now` (its job finished, the row was removed around the hooks,
/// or a reminder's booking has started). Returns whether it did; `false` too
/// when a hook dropped it since the key was read.
pub(crate) async fn forget(tx: &mut Tx, key: &str, now: &str) -> Result<bool, CommandError> {
    let (job, id) = key.split_once(':').unwrap_or(("", key));
    // By `get`: a booking that holds `null` wants nothing, it is no error here.
    let booking = tx.records().get("booking", id).await?;
    if booking.is_some_and(|b| keeps(job, &b["data"], now)) {
        return Ok(false);
    }
    let own = Find::all().eq("key", key);
    Ok(tx.drop_rows(&jobs(), &own).await? > 0)
}

/// Whether a booking still wants the `job` (`hold`, else its reminder) it has
/// a record of: `sql::due::TO_FORGET` says the same.
fn keeps(job: &str, data: &Value, now: &str) -> bool {
    let status = data["status"].as_str().unwrap_or_default();
    if job == "hold" {
        return status == "held";
    }
    REMINDED.contains(&status)
        && data["reminded_at"].is_null()
        && data["start_at"].as_str().is_some_and(|start| start > now)
}

/// One key: none wanted cancels it; a new time cancels the pending job and
/// schedules the new one; the same time keeps the live job (`at` returns it)
/// or, when that job has finished, schedules a fresh one. The record moves
/// to a new time only when `at` returned a job other than the recorded one:
/// a recorded job still running holds the key, so the new time is left for
/// the next write or the hourly pass. Returns whether it changed anything.
async fn put(
    hook: &mut RecordHook<'_>,
    key: &str,
    command: &str,
    id: &str,
    want: Option<DateTime<Utc>>,
) -> anyhow::Result<bool> {
    let recorded = hook.row(&jobs(), key).await?;
    let Some(t) = want else {
        if recorded.is_none() {
            return Ok(false);
        }
        hook.cancel_key(key).await?;
        let own = Find::all().eq("key", key);
        let gone = hook.drop_rows(&jobs(), &own).await?;
        anyhow::ensure!(gone == 1, "{key}: {gone} records of its job were dropped");
        return Ok(true);
    };
    let run_at = db_time(t);
    let same_time = recorded.as_ref().is_some_and(|r| r["run_at"] == run_at);
    let mut changed = false;
    if !same_time {
        changed = hook.cancel_key(key).await?;
    }
    let once = Once {
        key,
        command,
        input: &json!({ "booking": id }),
        perms: PERMS,
        at: t,
        lane: Lane::Default,
        attempts: 5,
    };
    let job = hook.at(once).await?;
    if recorded.as_ref().is_some_and(|r| r["job_id"] == job) {
        // The recorded job is still live: at this time it is the right one;
        // at another, it is running and the new time waits.
        return Ok(changed);
    }
    let now = [("run_at", json!(run_at)), ("job_id", json!(job))];
    let written = match recorded {
        None => hook.add_row(&jobs(), key, &now).await?,
        Some(_) => hook.set_row(&jobs(), key, &now).await?,
    };
    anyhow::ensure!(written, "{key}: the record of its job was not written");
    Ok(true)
}

/// The timezone of the booking's place, else the site's.
async fn zone(hook: &mut RecordHook<'_>, place: &str) -> Tz {
    if let Some(tz) = place_zone(&mut hook.records(), place).await {
        return tz;
    }
    let site = hook.site().await.ok().and_then(|site| site.zone().ok());
    site.unwrap_or(chrono_tz::Asia::Tehran)
}
