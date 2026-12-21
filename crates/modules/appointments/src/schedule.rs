//! A booking's own run-once jobs (#702): `hold:<id>` runs
//! `appointment.hold.expire` when its hold lapses, and `remind:<id>` runs
//! `appointment.remind` at its reminder time. The `Booking` hooks call
//! [`sync`] on every write, inside the write's own transaction, so placing a
//! hold, booking, confirming, cancelling, moving (a reschedule or an edit)
//! and deleting all keep the jobs in step, whatever path wrote the booking.
//! The daily `appointment.run_due` still catches a booking without a job.
//!
//! Keys hold the booking id only (a UUID), never personal data.

use crate::messages::location_tz;
use crate::occupancy::db_time;
use crate::switches::Effective;
use chrono::{DateTime, Duration, NaiveDate, TimeZone, Utc};
use karb_core::sdk::{
    Ctx, Lane, Once, SqliteConnection, Value, anyhow, at, cancel_key, json, sqlx,
};

const MODULE: &str = "appointments";
/// The permissions the booking jobs run with.
const PERMS: &[&str] = &["appointment:system"];
pub(crate) const EXPIRE: &str = "appointment.hold.expire";
pub(crate) const REMIND: &str = "appointment.remind";

/// The time each live key was last scheduled for, so a rewrite that does not
/// move it leaves its job alone, and one that does cancels and reschedules.
pub const SETUP: &str =
    "CREATE TABLE IF NOT EXISTS appointments_job_at (key TEXT PRIMARY KEY, run_at TEXT NOT NULL);";

/// The statuses that get the day-before reminder (as `run_due` always had).
pub(crate) const REMINDED: &[&str] = &["booked", "confirmed"];

fn time(v: &Value) -> Option<DateTime<Utc>> {
    v.as_str()
        .and_then(|t| DateTime::parse_from_rfc3339(t).ok())
        .map(|t| t.with_timezone(&Utc))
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
/// (not booked or confirmed, already reminded, reminder off) or when its own
/// local day has begun: `run_due` never reminded a same-day booking.
pub(crate) async fn reminder_at(
    conn: &mut SqliteConnection,
    data: &Value,
    now: DateTime<Utc>,
) -> Option<DateTime<Utc>> {
    if !data["status"]
        .as_str()
        .is_some_and(|s| REMINDED.contains(&s))
        || !data["reminded_at"].is_null()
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
    let tz = location_tz(conn, data["location"].as_str().unwrap_or_default()).await;
    let day_start = tz
        .from_local_datetime(&day.and_hms_opt(0, 0, 0)?)
        .earliest()?
        .with_timezone(&Utc);
    if now >= day_start {
        return None;
    }
    let local = (day - Duration::days(1)).and_hms_opt(u32::from(eff.reminder_hour), 0, 0)?;
    Some(
        tz.from_local_datetime(&local)
            .earliest()?
            .with_timezone(&Utc),
    )
}

/// Brings the booking's two jobs in line with its data.
pub(crate) async fn sync(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    id: &str,
    data: &Value,
) -> anyhow::Result<()> {
    let hold = hold_at(data);
    put(conn, ctx, &format!("hold:{id}"), EXPIRE, id, hold).await?;
    let remind = reminder_at(conn, data, ctx.clock.now()).await;
    put(conn, ctx, &format!("remind:{id}"), REMIND, id, remind).await
}

/// Cancels both jobs of a deleted booking.
pub(crate) async fn drop_all(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    id: &str,
) -> anyhow::Result<()> {
    put(conn, ctx, &format!("hold:{id}"), EXPIRE, id, None).await?;
    put(conn, ctx, &format!("remind:{id}"), REMIND, id, None).await
}

/// One key: none wanted cancels it; a new time cancels the pending job and
/// schedules the new one; the same time keeps the live job (`at` returns it).
async fn put(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    key: &str,
    command: &str,
    id: &str,
    want: Option<DateTime<Utc>>,
) -> anyhow::Result<()> {
    let recorded: Option<String> =
        sqlx::query_scalar("SELECT run_at FROM appointments_job_at WHERE key = ?")
            .bind(key)
            .fetch_optional(&mut *conn)
            .await?;
    let Some(t) = want else {
        if recorded.is_some() {
            cancel_key(conn, ctx, MODULE, key).await?;
            sqlx::query("DELETE FROM appointments_job_at WHERE key = ?")
                .bind(key)
                .execute(&mut *conn)
                .await?;
        }
        return Ok(());
    };
    let run_at = db_time(t);
    if recorded.as_deref() != Some(run_at.as_str()) {
        cancel_key(conn, ctx, MODULE, key).await?;
    }
    at(
        conn,
        ctx,
        MODULE,
        Once {
            key,
            command,
            input: &json!({ "booking": id }),
            perms: PERMS,
            at: t,
            lane: Lane::Default,
            attempts: 5,
        },
    )
    .await?;
    if recorded.as_deref() != Some(run_at.as_str()) {
        sqlx::query(
            "INSERT INTO appointments_job_at (key, run_at) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET run_at = ?2",
        )
        .bind(key)
        .bind(&run_at)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}
