//! `appointment.run_due`: the periodic system task (every 5 minutes, run by
//! the module's declared job `appointments.due`). It expires lapsed holds and sends the day-before reminder,
//! once, in each location's own timezone. Hold correctness never depends
//! on it: a lapsed hold already frees its cells for every reader (§5.4);
//! this only tidies the status and drops the code.

use crate::messages::{location_tz, queue_reminder};
use crate::occupancy::db_time;
use crate::switches::Effective;
use chrono::{Duration, NaiveDate, Timelike};
use karb_core::sdk::{Autonomy, Command, CommandError, Ctx, Db, Value, anyhow, async_trait, sqlx};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Rows handled per run; the rest wait for the next run five minutes on.
const BATCH: i64 = 500;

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
            let mut data: Value = serde_json::from_str(&text).map_err(other)?;
            data["status"] = Value::from("expired");
            tx.update(ctx, "booking", &id, data, version).await?;
            sqlx::query("DELETE FROM appointments_hold_code WHERE booking_id = ?")
                .bind(&id)
                .execute(tx.conn())
                .await
                .map_err(other)?;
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
            let mut data: Value = serde_json::from_str(&text).map_err(other)?;
            let Ok(eff) = serde_json::from_value::<Effective>(data["switches"].clone()) else {
                continue;
            };
            if !eff.reminder {
                continue;
            }
            let tz = location_tz(tx.conn(), data["location"].as_str().unwrap_or_default()).await;
            let local = now.with_timezone(&tz);
            let tomorrow = local.date_naive() + Duration::days(1);
            let day = data["local_date"]
                .as_str()
                .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok());
            if day != Some(tomorrow) || local.hour() < u32::from(eff.reminder_hour) {
                continue;
            }
            queue_reminder(&mut tx, ctx, &data).await?;
            data["reminded_at"] = Value::from(now_db.as_str());
            tx.update(ctx, "booking", &id, data, version).await?;
            reminded += 1;
        }
        let slot_alerts = low_slots(&mut tx, ctx, now).await?;
        tx.commit().await?;
        Ok(RunDueOut {
            expired,
            reminded,
            slot_alerts,
        })
    }
}

/// The owner's "free times are running short" alert, at most once a local day.
/// It counts the free start times of the shortest online service over the next
/// `low_slots_days` and alerts when the count is under `low_slots_threshold`.
/// Nothing is counted (and nothing sent) unless the site switched it on and an
/// owner channel is chosen.
async fn low_slots(
    tx: &mut karb_core::sdk::Tx,
    ctx: &Ctx,
    now: chrono::DateTime<chrono::Utc>,
) -> Result<u32, CommandError> {
    use crate::browse::{service_ctx_as, settings, starts_on};
    use crate::model::Service;
    use crate::switches::{OwnerAlert, resolve};
    let site = settings(tx.conn()).await?;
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
    let tz = location_tz(tx.conn(), &location).await;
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
    for n in 0..i64::from(days) {
        let day = today + Duration::days(n);
        // Each provider on its own: "any provider" may be switched off.
        for (provider, _, _) in &cx.providers {
            free += starts_on(tx.conn(), &cx, Some(provider), now, day)
                .await?
                .len() as u32;
        }
    }
    if free >= site.low_slots_threshold.unwrap_or(LOW_THRESHOLD) {
        return Ok(0);
    }
    let text = crate::messages::low_slots_text(free, days);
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
