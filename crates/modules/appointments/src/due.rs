//! `appointment.run_due`: the periodic system task (every 5 minutes, from
//! the server). It expires lapsed holds and sends the day-before reminder,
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

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunDueInput {}

#[derive(Debug, Serialize, JsonSchema)]
pub struct RunDueOut {
    /// Holds set to `expired` by this run.
    pub expired: u32,
    /// Reminders queued by this run.
    pub reminded: u32,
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
        tx.commit().await?;
        Ok(RunDueOut { expired, reminded })
    }
}
