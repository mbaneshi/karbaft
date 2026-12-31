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

use crate::hold::drop_code;
use crate::messages::{queue_reminder, reminder_note};
use crate::occupancy::db_time;
use crate::own::zone_of_place;
use crate::schedule::{self, REMINDED};
use crate::sql::due::{to_forget, to_remind, wants_a_job};
use crate::switches::Effective;
use chrono::{DateTime, Duration, NaiveDate, Timelike, Utc};
use karb_core::sdk::{
    Autonomy, Column, Command, CommandError, Ctx, Db, Find, Lang, SideTable, Tx, Value, anyhow,
    async_trait, base_lang_in,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Rows handled per run; the rest wait for the next run.
const BATCH: u32 = 500;
/// Bookings the hourly pass checks for a missing job per run, nearest first.
const BACKFILL: u32 = 5_000;
/// How many of them one write looks at.
const AT_ONCE: usize = 100;

/// One row per local day on which the "slots running short" alert went out,
/// so it goes out once a day, not every five minutes.
pub const SETUP: &str = "CREATE TABLE IF NOT EXISTS appointments_slot_alert (day TEXT PRIMARY KEY, sent_at TEXT NOT NULL);";

/// The same table, declared.
pub(crate) fn alerts() -> SideTable {
    SideTable::new("appointments_slot_alert")
        .key("day", Column::Day)
        .required("sent_at", Column::Moment)
        .kept_for_ever("one day and one moment for each day with an alert, nobody's data")
}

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

        // Who has to be looked at is read before the write is opened, so that
        // nobody else waits for it. By then a booking may have changed: each
        // is read again inside the write and checked again. What became due in
        // between is for the next pass.
        let mut read = self.db.read().await?;
        let over = Find::all()
            .eq("status", "held")
            .le("hold_expires_at", now_db.as_str())
            .order_by("id")
            .limit(BATCH);
        let over = read.records().find("booking", &over).await?;
        // On a date that is tomorrow somewhere near UTC.
        let day = |n| (now.date_naive() + Duration::days(n)).to_string();
        let near = to_remind(&mut read, &now_db, [day(0), day(2)], BATCH).await?;
        let wanting = wants_a_job(&mut read, &now_db, BACKFILL).await?;
        let stale = to_forget(&mut read, &now_db, BACKFILL).await?;
        drop(read);

        let mut tx = self.db.write(Self::NAME).await?;
        // 1. Lapsed holds → expired (the update hook frees the cells).
        let mut expired = 0;
        for id in over.iter().filter_map(|row| row["id"].as_str()) {
            if let Some((data, version)) = load(&mut tx, id).await?
                && lapsed(&data, &now_db)
            {
                expire_one(&mut tx, ctx, id, data, version).await?;
                expired += 1;
            }
        }
        // 2. Reminders, each checked in its location's own timezone.
        let mut reminded = 0;
        for id in &near {
            if let Some((data, version)) = load(&mut tx, id).await?
                && remind_one(&mut tx, ctx, now, id, data, version).await?
            {
                reminded += 1;
            }
        }
        // Kept here as well: the alert goes out at most once a local day.
        let slot_alerts = low_slots(&mut tx, ctx, now).await?;
        tx.commit().await?;

        // 3. The records of jobs that no booking wants any more. In small
        // writes, as the backfill below.
        for some in stale.chunks(AT_ONCE) {
            let mut tx = self.db.write(Self::NAME).await?;
            let mut forgot = false;
            for key in some {
                forgot |= schedule::forget(&mut tx, key, &now_db).await?;
            }
            if forgot {
                synced(&mut tx, ctx).await?;
            }
            tx.commit().await?;
        }

        // 4. Backfill: every booking that still wants a job gets one, at
        // whatever hour this pass runs (a reminder is sent by its own job at
        // its own time). In small writes: there may be thousands to look at,
        // and somebody who books meanwhile gets their turn in between.
        for some in wanting.chunks(AT_ONCE) {
            let mut tx = self.db.write(Self::NAME).await?;
            let mut scheduled = false;
            for id in some {
                if let Some((data, _)) = load(&mut tx, id).await?
                    && still_wants_a_job(&data, &now_db)
                {
                    scheduled |= schedule::sync(&mut tx.hook(ctx, "booking")?, id, &data, now)
                        .await
                        .map_err(other)?;
                }
            }
            if scheduled {
                synced(&mut tx, ctx).await?;
            }
            tx.commit().await?;
        }
        Ok(RunDueOut {
            expired,
            reminded,
            slot_alerts,
        })
    }
}

/// Logs that the bookings' own jobs were brought in line.
async fn synced(tx: &mut Tx, ctx: &Ctx) -> Result<(), CommandError> {
    let what = karb_core::sdk::Audit {
        entity_type: "booking_jobs",
        entity_id: "daily",
        event: "booking_jobs.synced",
        changed: &["jobs"],
    };
    tx.audit(ctx, what).await
}

/// Whether `at` in a booking's data is after `now`; texts of one form.
fn after(at: &Value, now: &str) -> bool {
    at.as_str().is_some_and(|at| at > now)
}

/// A hold whose time is over at `now`.
fn lapsed(data: &Value, now: &str) -> bool {
    let until = data["hold_expires_at"].as_str();
    data["status"] == "held" && until.is_some_and(|until| until <= now)
}

/// Whether the booking wants a job at `now`: a hold its end, a booking its
/// reminder.
fn still_wants_a_job(data: &Value, now: &str) -> bool {
    match data["status"].as_str() {
        Some("held") => after(&data["hold_expires_at"], now),
        Some(status) => {
            REMINDED.contains(&status)
                && data["reminded_at"].is_null()
                && after(&data["start_at"], now)
        }
        None => false,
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
    drop_code(tx, id).await?;
    Ok(())
}

/// Whether the booking's day is tomorrow in its location's timezone.
pub(crate) async fn is_eve(tx: &mut Tx, booking: &Value, now: DateTime<Utc>) -> bool {
    let tz = zone_of_place(tx, booking["location"].as_str().unwrap_or_default()).await;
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
        || !after(&data["start_at"], &now_db)
    {
        return Ok(false);
    }
    let Ok(eff) = serde_json::from_value::<Effective>(data["switches"].clone()) else {
        return Ok(false);
    };
    if !eff.reminder {
        return Ok(false);
    }
    let tz = zone_of_place(tx, data["location"].as_str().unwrap_or_default()).await;
    if now.with_timezone(&tz).hour() < u32::from(eff.reminder_hour) || !is_eve(tx, &data, now).await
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
    crate::own::booking(&mut tx.records(), id).await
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
        let lapsed = lapsed(&data, &now_db);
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
    let by_id = Find::all().order_by("id");
    let rows = tx.records().find("service", &by_id).await?;
    let mut shortest: Option<(u32, String, String)> = None;
    for mut row in rows {
        let Ok(svc) = serde_json::from_value::<Service>(row["data"].take()) else {
            continue;
        };
        let id = row["id"].as_str().unwrap_or_default().to_owned();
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
    let tz = zone_of_place(tx, &location).await;
    let today = now.with_timezone(&tz).date_naive();
    let key = today.format("%Y-%m-%d").to_string();
    if tx.row(&alerts(), &key).await?.is_some() {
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
    let sent = [("sent_at", db_time(now).into())];
    if !tx.add_row(&alerts(), &key, &sent).await? {
        return Err(other(anyhow::anyhow!("today's alert is sent already")));
    }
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
