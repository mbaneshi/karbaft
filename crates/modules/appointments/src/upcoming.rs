//! `appointment.upcoming`: the bookings that are still ahead, soonest first,
//! or the past ones, newest first. Read only. The same rules as the day view:
//! a visitor is refused, and an agent sees no patient name or full mobile.

use crate::own::{parts, texts, zones};
use crate::staff::mask;
use chrono::{DateTime, Duration, NaiveDate};
use karb_core::sdk::jalali::{day_label, persian_digits};
use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Ctx, Db, Find, Value, async_trait, zone_in,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;

/// The statuses of a booking that is still to happen.
const LIVE: &[&str] = &["booked", "confirmed", "pending_approval", "pending_payment"];

/// The second in `field` of a found booking; `None` when it is no moment.
fn moment(booking: &Value, field: &str) -> Option<i64> {
    let text = booking["data"][field].as_str()?;
    Some(DateTime::parse_from_rfc3339(text).ok()?.timestamp())
}

/// How far back the past ones are read at first.
const RECENT_DAYS: i64 = 60;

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
        let now = ctx.clock.now();
        // A moment may be stored in any zone's hours: its text is within a day
        // of now's, so the text only narrows, and the moment decides.
        let day = |n: i64| (now + Duration::days(n)).format("%Y-%m-%d").to_string();
        let over = |b: &Value| moment(b, "end_at").map(|t| t < now.timestamp());
        let wait = Find::all()
            .eq("status", "pending_approval")
            .ge("end_at", day(-2));

        let mut read = self.db.read().await?;
        let mut records = read.records();
        let shown = |b: &Value| {
            let status = b["data"]["status"].as_str();
            over(b) == Some(input.past) && status.is_some_and(|s| !input.live || LIVE.contains(&s))
        };
        let asked = Find::all().ne("status", "held");
        let mut rows = if input.past {
            // The newest are asked for: the last weeks usually hold enough.
            let behind = asked.le("end_at", day(2));
            let recent = behind.clone().ge("end_at", day(-RECENT_DAYS));
            let mut rows = records.find("booking", &recent).await?;
            rows.retain(shown);
            // Whatever was left out started before this.
            let sure = (now - Duration::days(RECENT_DAYS - 2)).timestamp();
            let newer = |b: &&Value| moment(b, "start_at").is_some_and(|t| t >= sure);
            if rows.iter().filter(newer).count() < limit as usize {
                rows = records.find("booking", &behind).await?;
                rows.retain(shown);
            }
            rows
        } else {
            let ahead = asked.ge("end_at", day(-2));
            let mut rows = records.find("booking", &ahead).await?;
            rows.retain(shown);
            rows
        };
        rows.sort_by_cached_key(|b| {
            let start = moment(b, "start_at");
            let soonest = (!input.past).then_some(start);
            let id = b["id"].as_str().unwrap_or_default().to_owned();
            (soonest, input.past.then_some(Reverse(start)), id)
        });
        rows.truncate(limit as usize);
        let waiting = records.find("booking", &wait).await?;
        let waiting = waiting.iter().filter(|b| over(b) == Some(false)).count();
        let services = texts(&mut records, "service", "name").await?;
        let providers = texts(&mut records, "provider", "name").await?;
        let zones = zones(&mut records).await?;
        let site = zone_in(read.conn()).await?;

        let mut bookings = Vec::with_capacity(rows.len());
        for row in rows {
            let updated_at = row["updated_at"].as_str().unwrap_or_default().to_owned();
            let (id, d) = parts(row)?;
            let g = |k: &str| d[k].as_str().unwrap_or_default().to_owned();
            let zone = zones.get(&g("location")).copied().unwrap_or(site);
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
