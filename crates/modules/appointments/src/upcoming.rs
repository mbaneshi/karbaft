//! `appointment.upcoming`: the bookings that are still ahead, soonest first,
//! or the past ones, newest first. Read only. The same rules as the day view:
//! a visitor is refused, and an agent sees no patient name or full mobile.

use crate::hold::other;
use crate::staff::mask;
use chrono::{DateTime, NaiveDate};
use chrono_tz::Tz;
use karb_core::sdk::jalali::{day_label, persian_digits};
use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Ctx, Db, Value, async_trait, sqlx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Most rows one call returns.
const MAX_ROWS: u32 = 200;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct UpcomingInput {
    /// The bookings that are over, newest first, in place of the ones ahead.
    #[serde(default)]
    pub past: bool,
    /// Leave out cancelled, attended and missed bookings.
    #[serde(default)]
    pub live: bool,
    /// How many rows; 0 means 50.
    #[serde(default)]
    pub limit: u32,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct UpcomingBooking {
    pub id: String,
    /// `YYYY-MM-DD`, the local date.
    pub date: String,
    pub day_label: String,
    pub start_label: String,
    pub service: String,
    pub provider: String,
    pub name: String,
    pub mobile: String,
    pub status: String,
    pub tracking_code: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct UpcomingOut {
    pub bookings: Vec<UpcomingBooking>,
    /// Bookings ahead that wait for a confirmation, however many rows were asked for.
    pub waiting: u32,
}

pub struct Upcoming {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Upcoming {
    const NAME: &'static str = "appointment.upcoming";
    const DESCRIPTION: &'static str = "The bookings still ahead, soonest first (or the past ones, newest first), with day, time, service, provider and status, and how many wait for a confirmation. For an agent the patient's name and mobile are hidden.";
    const PERMISSION: &'static str = "booking:read";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    fn reads(&self) -> bool {
        true
    }
    type Input = UpcomingInput;
    type Output = UpcomingOut;

    async fn execute(&self, ctx: &Ctx, input: UpcomingInput) -> Result<UpcomingOut, CommandError> {
        // As `appointment.day`: the schedule is personal data.
        if ctx.actor.kind == ActorKind::Visitor {
            return Err(CommandError::Forbidden {
                reason: "visitors may not read the schedule".to_owned(),
            });
        }
        let redact = ctx.actor.kind == ActorKind::Agent;
        let limit = match input.limit {
            0 => 50,
            n => n.min(MAX_ROWS),
        };
        let now = ctx.clock.now().timestamp();
        let (end, order) = if input.past {
            ("< ?1", "DESC")
        } else {
            (">= ?1", "ASC")
        };
        let statuses = if input.live {
            "IN ('booked','confirmed','pending_approval','pending_payment')"
        } else {
            "<> 'held'"
        };
        let sql = format!(
            "SELECT id, data, updated_at FROM appointments_booking
             WHERE unixepoch(json_extract(data, '$.end_at')) {end}
               AND json_extract(data, '$.status') {statuses}
             ORDER BY unixepoch(json_extract(data, '$.start_at')) {order}, id
             LIMIT ?2"
        );
        let mut read = self.db.read().await?;
        let conn = read.conn();
        let rows: Vec<(String, String, String)> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(now)
            .bind(limit)
            .fetch_all(&mut *conn)
            .await
            .map_err(other)?;
        let waiting: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM appointments_booking
             WHERE unixepoch(json_extract(data, '$.end_at')) >= ?1
               AND json_extract(data, '$.status') = 'pending_approval'",
        )
        .bind(now)
        .fetch_one(&mut *conn)
        .await
        .map_err(other)?;
        let services: HashMap<String, String> = sqlx::query_as::<_, (String, String)>(
            "SELECT id, json_extract(data, '$.name') FROM appointments_service",
        )
        .fetch_all(&mut *conn)
        .await
        .map_err(other)?
        .into_iter()
        .collect();
        let providers: HashMap<String, String> = sqlx::query_as::<_, (String, String)>(
            "SELECT id, json_extract(data, '$.name') FROM appointments_provider",
        )
        .fetch_all(&mut *conn)
        .await
        .map_err(other)?
        .into_iter()
        .collect();
        let zones: HashMap<String, Tz> = sqlx::query_as::<_, (String, String)>(
            "SELECT id, json_extract(data, '$.timezone') FROM appointments_location",
        )
        .fetch_all(&mut *conn)
        .await
        .map_err(other)?
        .into_iter()
        .filter_map(|(id, z)| z.parse::<Tz>().ok().map(|z| (id, z)))
        .collect();

        let mut bookings = Vec::with_capacity(rows.len());
        for (id, text, updated_at) in rows {
            let d: Value = serde_json::from_str(&text).map_err(other)?;
            let g = |k: &str| d[k].as_str().unwrap_or_default().to_owned();
            let zone = zones
                .get(&g("location"))
                .copied()
                .unwrap_or(chrono_tz::Asia::Tehran);
            let date = g("local_date");
            let mobile = g("mobile");
            bookings.push(UpcomingBooking {
                id,
                day_label: NaiveDate::parse_from_str(&date, "%Y-%m-%d")
                    .map(day_label)
                    .unwrap_or_default(),
                start_label: DateTime::parse_from_rfc3339(&g("start_at"))
                    .map(|t| persian_digits(&t.with_timezone(&zone).format("%H:%M").to_string()))
                    .unwrap_or_default(),
                date,
                service: services.get(&g("service")).cloned().unwrap_or_default(),
                provider: providers.get(&g("provider")).cloned().unwrap_or_default(),
                name: if redact {
                    "بیمار".to_owned()
                } else {
                    g("name")
                },
                mobile: if redact { mask(&mobile) } else { mobile },
                status: g("status"),
                tracking_code: g("tracking_code"),
                updated_at,
            });
        }
        Ok(UpcomingOut {
            bookings,
            waiting: u32::try_from(waiting).unwrap_or(u32::MAX),
        })
    }
}
