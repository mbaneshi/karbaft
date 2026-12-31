//! `appointment.run_due`: the hourly safety pass (the module's declared job
//! `appointments.due`). Each hold and each reminder has its own run-once job
//! (`schedule`); this pass catches any booking without one, such as those
//! made before the jobs existed: it expires lapsed holds and sends the
//! day-before reminder, once, in each location's own timezone. Hold
//! correctness never depends on it: a lapsed hold already frees its cells for
//! every reader (§5.4); this only tidies the status and drops the code.
//!
//! Also here: the jobs' own commands `appointment.hold.expire` and
//! `appointment.remind`, which go through the same code as the pass, and
//! `appointment.low_slots`, the owner's alert, every five minutes.

use crate::messages::{location_tz, queue_reminder, reminder_note};
use crate::occupancy::db_time;
use crate::schedule::{self, REMINDED};
use crate::switches::Effective;
use chrono::{DateTime, Duration, NaiveDate, Timelike, Utc};
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Lang, SqliteConnection, Tx, Value, anyhow,
    async_trait, base_lang_in, sqlx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Rows handled per run; the rest wait for the next run.
const BATCH: i64 = 500;
/// Bookings the hourly pass checks for a missing job per run, nearest first.
const BACKFILL: i64 = 5_000;

/// One row per local day on which the "slots running short" alert went out,
/// so it goes out once a day, not every five minutes.
pub const SETUP: &str = "CREATE TABLE IF NOT EXISTS appointments_slot_alert (day TEXT PRIMARY KEY, sent_at TEXT NOT NULL);";

/// Defaults of the low-slots alert.
const LOW_THRESHOLD: u32 = 6;
const LOW_DAYS: u32 = 7;

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunDueInput {}

#[derive(Debug, Serialize, JsonSchema)]
pub struct RunDueOut {
    /// Holds set to `expired` by this run.
    pub expired: u32,
    /// Reminders queued by this run.
    pub reminded: u32,
    /// "Slots running short" owner alerts queued by this run (0 or 1).
    pub slot_alerts: u32,
}

pub struct RunDue {
    pub(crate) db: Db,
}

fn other(e: impl Into<anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

#[async_trait]
impl Command for RunDue {
    const NAME: &'static str = "appointment.run_due";
    const DESCRIPTION: &'static str = "Expire lapsed holds and queue the day-before reminder SMS (once per booking, from the reminder hour in the location's timezone). System only.";
    const PERMISSION: &'static str = "appointment:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = RunDueInput;
    type Output = RunDueOut;

    async fn execute(&self, ctx: &Ctx, _input: RunDueInput) -> Result<RunDueOut, CommandError> {
        let now = ctx.clock.now();
        let now_db = db_time(now);
        let mut tx = self.db.write(Self::NAME).await?;

        // 1. Lapsed holds → expired (the update hook frees the cells).
        let held: Vec<(String, String, i64)> = sqlx::query_as(
            "SELECT id, data, version FROM appointments_booking
             WHERE json_extract(data, '$.status') = 'held'
               AND json_extract(data, '$.hold_expires_at') <= ?
             ORDER BY id LIMIT ?",
        )
        .bind(&now_db)
        .bind(BATCH)
        .fetch_all(tx.conn())
        .await
        .map_err(other)?;
        let mut expired = 0;
        for (id, text, version) in held {
            let data: Value = serde_json::from_str(&text).map_err(other)?;
            expire_one(&mut tx, ctx, &id, data, version).await?;
            expired += 1;
        }

        // 2. Reminders. Candidates: not yet reminded, still ahead, and on a
        // date that is tomorrow somewhere near UTC; each is then checked in
        // its location's own timezone.
        let utc_today = now.date_naive();
        let (lo, hi) = (utc_today, utc_today + Duration::days(2));
        let due: Vec<(String, String, i64)> = sqlx::query_as(
            "SELECT id, data, version FROM appointments_booking
             WHERE json_extract(data, '$.status') IN ('booked', 'confirmed')
               AND json_extract(data, '$.reminded_at') IS NULL
               AND json_extract(data, '$.start_at') > ?
               AND json_extract(data, '$.local_date') BETWEEN ? AND ?
             ORDER BY id LIMIT ?",
        )
        .bind(&now_db)
        .bind(lo.format("%Y-%m-%d").to_string())
        .bind(hi.format("%Y-%m-%d").to_string())
        .bind(BATCH)
        .fetch_all(tx.conn())
        .await
        .map_err(other)?;
        let mut reminded = 0;
        for (id, text, version) in due {
            let data: Value = serde_json::from_str(&text).map_err(other)?;
            if remind_one(&mut tx, ctx, now, &id, data, version).await? {
                reminded += 1;
            }
        }
        // 3. Backfill: every booking that still wants a job gets one, at
        // whatever hour this pass runs (a reminder is sent by its own job at
        // its own time); then the records of finished keys go.
        let live: Vec<(String, String)> = sqlx::query_as(
            "SELECT id, data FROM appointments_booking
             WHERE (json_extract(data, '$.status') = 'held'
                    AND json_extract(data, '$.hold_expires_at') > ?1)
                OR (json_extract(data, '$.status') IN ('booked', 'confirmed')
                    AND json_extract(data, '$.reminded_at') IS NULL
                    AND json_extract(data, '$.start_at') > ?1)
             ORDER BY json_extract(data, '$.start_at'), id LIMIT ?2",
        )
        .bind(&now_db)
        .bind(BACKFILL)
        .fetch_all(tx.conn())
        .await
        .map_err(other)?;
        let mut scheduled = false;
        for (id, text) in live {
            let data: Value = serde_json::from_str(&text).map_err(other)?;
            scheduled |= schedule::sync(tx.conn(), ctx, &id, &data)
                .await
                .map_err(other)?;
        }
        let forgot = schedule::forget(tx.conn(), &now_db).await.map_err(other)?;
        if scheduled || forgot > 0 {
            tx.audit(
                ctx,
                karb_core::sdk::Audit {
                    entity_type: "booking_jobs",
                    entity_id: "daily",
                    event: "booking_jobs.synced",
                    changed: &["jobs"],
                },
            )
            .await?;
        }
        // Kept here as well: the alert goes out at most once a local day.
        let slot_alerts = low_slots(&mut tx, ctx, now).await?;
        tx.commit().await?;
        Ok(RunDueOut {
            expired,
            reminded,
            slot_alerts,
        })
    }
}

/// Sets a lapsed hold to `expired` and drops its code (the update hook frees
/// the cells and ends its job). The caller has checked it is `held` and past
/// its `hold_expires_at`.
async fn expire_one(
    tx: &mut Tx,
    ctx: &Ctx,
    id: &str,
    mut data: Value,
    version: i64,
) -> Result<(), CommandError> {
    data["status"] = Value::from("expired");
    tx.update(ctx, "booking", id, data, version).await?;
    sqlx::query("DELETE FROM appointments_hold_code WHERE booking_id = ?")
        .bind(id)
        .execute(tx.conn())
        .await
        .map_err(other)?;
    Ok(())
}

/// Whether the booking's day is tomorrow in its location's timezone.
pub(crate) async fn is_eve(
    conn: &mut SqliteConnection,
    booking: &Value,
    now: DateTime<Utc>,
) -> bool {
    let tz = location_tz(conn, booking["location"].as_str().unwrap_or_default()).await;
    let tomorrow = now.with_timezone(&tz).date_naive() + Duration::days(1);
    booking["local_date"]
        .as_str()
        .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
        == Some(tomorrow)
}

/// Queues the day-before reminder of booking `id` and stamps `reminded_at`
/// in the same transaction, when it is due at `now`: `booked` or `confirmed`,
/// not yet reminded, still ahead, reminder on, its date tomorrow in its
/// location's timezone and the reminder hour reached. `reminder` keeps the
/// queued message, or why there is none (the stamp then only says it was
/// dealt with). Returns whether it was. A second call finds `reminded_at` set
/// and sends nothing.
async fn remind_one(
    tx: &mut Tx,
    ctx: &Ctx,
    now: DateTime<Utc>,
    id: &str,
    mut data: Value,
    version: i64,
) -> Result<bool, CommandError> {
    let now_db = db_time(now);
    // A booking from before numbers were checked can hold none: there is no one
    // to remind, and stamping it would be refused and stop the whole pass.
    if data["mobile"].as_str().is_none_or(str::is_empty) {
        return Ok(false);
    }
    if !data["status"]
        .as_str()
        .is_some_and(|s| REMINDED.contains(&s))
        || !data["reminded_at"].is_null()
        || !data["start_at"]
            .as_str()
            .is_some_and(|t| t > now_db.as_str())
    {
        return Ok(false);
    }
    let Ok(eff) = serde_json::from_value::<Effective>(data["switches"].clone()) else {
        return Ok(false);
    };
    if !eff.reminder {
        return Ok(false);
    }
    let tz = location_tz(tx.conn(), data["location"].as_str().unwrap_or_default()).await;
    if now.with_timezone(&tz).hour() < u32::from(eff.reminder_hour)
        || !is_eve(tx.conn(), &data, now).await
    {
        return Ok(false);
    }
    let queued = queue_reminder(tx, ctx, &data).await?;
    data["reminder"] = reminder_note(queued, false);
    data["reminded_at"] = Value::from(now_db.as_str());
    tx.update(ctx, "booking", id, data, version).await?;
    Ok(true)
}

/// The booking `id`'s data and version, if it still exists.
pub(crate) async fn load(tx: &mut Tx, id: &str) -> Result<Option<(Value, i64)>, CommandError> {
    let Some(mut row) = tx.records().get("booking", id).await? else {
        return Ok(None);
    };
    let version = row["version"].as_i64().unwrap_or_default();
    match row["data"].take() {
        Value::Null => Err(other(anyhow::anyhow!("booking {id}: its data is not JSON"))),
        data => Ok(Some((data, version))),
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BookingJobInput {
    /// The booking the job is for.
    pub booking: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct HoldExpired {
    /// True when this run set a lapsed hold to `expired`.
    pub expired: bool,
}

pub struct HoldExpire {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for HoldExpire {
    const NAME: &'static str = crate::schedule::EXPIRE;
    const DESCRIPTION: &'static str = "Expire one booking's hold once it has lapsed (the hold's own run-once job). Anything not held, or not yet lapsed, is left as it is. System only.";
    const PERMISSION: &'static str = "appointment:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = BookingJobInput;
    type Output = HoldExpired;

    async fn execute(
        &self,
        ctx: &Ctx,
        input: BookingJobInput,
    ) -> Result<HoldExpired, CommandError> {
        let now_db = db_time(ctx.clock.now());
        let mut tx = self.db.write(Self::NAME).await?;
        let Some((data, version)) = load(&mut tx, input.booking.trim()).await? else {
            return Ok(HoldExpired { expired: false });
        };
        let lapsed = data["status"].as_str() == Some("held")
            && data["hold_expires_at"]
                .as_str()
                .is_some_and(|t| t <= now_db.as_str());
        if lapsed {
            expire_one(&mut tx, ctx, input.booking.trim(), data, version).await?;
        }
        tx.commit().await?;
        Ok(HoldExpired { expired: lapsed })
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Reminded {
    /// True when this run queued the reminder.
    pub reminded: bool,
}

pub struct Remind {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Remind {
    const NAME: &'static str = crate::schedule::REMIND;
    const DESCRIPTION: &'static str = "Queue one booking's day-before reminder SMS (the reminder's own run-once job), once: nothing when it is no longer booked or confirmed, already reminded, or not due. System only.";
    const PERMISSION: &'static str = "appointment:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = BookingJobInput;
    type Output = Reminded;

    async fn execute(&self, ctx: &Ctx, input: BookingJobInput) -> Result<Reminded, CommandError> {
        let id = input.booking.trim();
        let mut tx = self.db.write(Self::NAME).await?;
        let Some((data, version)) = load(&mut tx, id).await? else {
            return Ok(Reminded { reminded: false });
        };
        let reminded = remind_one(&mut tx, ctx, ctx.clock.now(), id, data, version).await?;
        tx.commit().await?;
        Ok(Reminded { reminded })
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct LowSlotsOut {
    /// "Slots running short" owner alerts queued by this run (0 or 1).
    pub slot_alerts: u32,
}

pub struct LowSlots {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for LowSlots {
    const NAME: &'static str = "appointment.low_slots";
    const DESCRIPTION: &'static str = "Send the owner's \"free times are running short\" alert, at most once a local day, when the site switched it on. System only.";
    const PERMISSION: &'static str = "appointment:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = RunDueInput;
    type Output = LowSlotsOut;

    async fn execute(&self, ctx: &Ctx, _input: RunDueInput) -> Result<LowSlotsOut, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let slot_alerts = low_slots(&mut tx, ctx, ctx.clock.now()).await?;
        tx.commit().await?;
        Ok(LowSlotsOut { slot_alerts })
    }
}

/// The owner's "free times are running short" alert, at most once a local day.
/// It counts the free start times of the shortest online service over the next
/// `low_slots_days` and alerts when the count is under `low_slots_threshold`.
/// Nothing is counted (and nothing sent) unless the site switched it on and an
/// owner channel is chosen.
async fn low_slots(tx: &mut Tx, ctx: &Ctx, now: DateTime<Utc>) -> Result<u32, CommandError> {
    use crate::browse::{Calendars, service_ctx_as};
    use crate::model::Service;
    use crate::switches::{OwnerAlert, resolve};
    let site = crate::own::stored_settings(&mut tx.records()).await?;
    if site.low_slots_alert != Some(true) {
        return Ok(0);
    }
    let (bale, sms) = match site.owner_alert.unwrap_or_default() {
        OwnerAlert::Bale => (true, false),
        OwnerAlert::Sms => (false, true),
        OwnerAlert::Both => (true, true),
        OwnerAlert::None => return Ok(0),
    };
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT id, data FROM appointments_service ORDER BY id")
            .fetch_all(tx.conn())
            .await
            .map_err(other)?;
    let mut shortest: Option<(u32, String, String)> = None;
    for (id, text) in rows {
        let Ok(svc) = serde_json::from_str::<Service>(&text) else {
            continue;
        };
        let eff = resolve(&site, &svc.switches, None, svc.duration_min);
        if !svc.active || !eff.online {
            continue;
        }
        if shortest
            .as_ref()
            .is_none_or(|(d, _, _)| svc.duration_min < *d)
        {
            shortest = Some((svc.duration_min, id, svc.location.clone()));
        }
    }
    let Some((_, service, location)) = shortest else {
        return Ok(0);
    };
    let tz = crate::own::zone_of_place(tx, &location).await;
    let today = now.with_timezone(&tz).date_naive();
    let key = today.format("%Y-%m-%d").to_string();
    let sent: Option<String> =
        sqlx::query_scalar("SELECT day FROM appointments_slot_alert WHERE day = ?")
            .bind(&key)
            .fetch_optional(tx.conn())
            .await
            .map_err(other)?;
    if sent.is_some() {
        return Ok(0);
    }
    let Some(cx) = service_ctx_as(tx.conn(), &service, false).await? else {
        return Ok(0);
    };
    let days = site.low_slots_days.unwrap_or(LOW_DAYS).clamp(1, 30);
    let mut free: u32 = 0;
    let mut read = Calendars::load(tx.conn(), &cx, &cx.asked(None)).await?;
    let last = today + Duration::days(i64::from(days) - 1);
    read.read_taken(tx.conn(), now, today, last).await?;
    for n in 0..i64::from(days) {
        let day = today + Duration::days(n);
        // Each provider on its own: "any provider" may be switched off.
        for (provider, _, _) in &cx.providers {
            free += read.starts_on(&cx, Some(provider), now, day, false).len() as u32;
        }
    }
    if free >= site.low_slots_threshold.unwrap_or(LOW_THRESHOLD) {
        return Ok(0);
    }
    let text = if base_lang_in(tx.conn()).await.is_ok_and(|l| l == Lang::Pt) {
        crate::messages::low_slots_pt(free, days)
    } else {
        crate::messages::low_slots_text(free, days)
    };
    karb_core::sdk::notify::owner_via(tx.conn(), ctx, &text, bale, sms)
        .await
        .map_err(other)?;
    sqlx::query("INSERT INTO appointments_slot_alert (day, sent_at) VALUES (?, ?)")
        .bind(&key)
        .bind(db_time(now))
        .execute(tx.conn())
        .await
        .map_err(other)?;
    tx.audit(
        ctx,
        karb_core::sdk::Audit {
            entity_type: "slot_alert",
            entity_id: &key,
            event: "slot_alert.sent",
            changed: &["day"],
        },
    )
    .await?;
    Ok(1)
}
