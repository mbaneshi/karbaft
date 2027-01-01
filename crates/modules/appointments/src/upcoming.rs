//! `appointment.upcoming`: the bookings that are still ahead, soonest first,
//! or the past ones, newest first. Read only. The same rules as the day view:
//! a visitor is refused, and an agent sees no patient name or full mobile.

use crate::sql::upcoming::{Listed, listed, waiting};
use crate::staff::mask;
use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Tz;
use karb_core::sdk::jalali::{day_label, persian_digits};
use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Ctx, Db, Read, async_trait, zone_in,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The moments the lists go by, not the texts: a booking may be stored in
/// another zone's hours. With the status, a search for live ones among those
/// that are over reads no booking.
pub(crate) const SETUP: &str = "
CREATE INDEX IF NOT EXISTS appointments_booking_end
    ON appointments_booking (unixepoch(json_extract(data, '$.end_at')));
CREATE INDEX IF NOT EXISTS appointments_booking_start
    ON appointments_booking (unixepoch(json_extract(data, '$.start_at')),
                             json_extract(data, '$.status'));
";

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
        let mut read = self.db.read().await?;
        answer(&mut read, &input, ctx.clock.now(), redact).await
    }
}

/// The command's answer, and a dashboard page's (`reads.rs`). `redact`: for an
/// agent, without the patient's name and full mobile.
pub(crate) async fn answer(
    read: &mut Read,
    input: &UpcomingInput,
    now: DateTime<Utc>,
    redact: bool,
) -> Result<UpcomingOut, CommandError> {
    let limit = match input.limit {
        0 => 50,
        n => n.min(MAX_ROWS),
    };
    let now = now.timestamp();
    let rows = listed(read, now, input.past, input.live, limit).await?;
    let waiting = waiting(read, now).await?;
    let site = zone_in(read.conn()).await?;

    let shown = |b: Listed| {
        let g = |k: &str| b.data[k].as_str().unwrap_or_default().to_owned();
        let zone = b.zone.parse::<Tz>().unwrap_or(site);
        let date = g("local_date");
        let mobile = g("mobile");
        UpcomingBooking {
            day_label: NaiveDate::parse_from_str(&date, "%Y-%m-%d")
                .map(day_label)
                .unwrap_or_default(),
            start_label: DateTime::parse_from_rfc3339(&g("start_at"))
                .map(|t| persian_digits(&t.with_timezone(&zone).format("%H:%M").to_string()))
                .unwrap_or_default(),
            date,
            name: if redact {
                "بیمار".to_owned()
            } else {
                g("name")
            },
            mobile: if redact { mask(&mobile) } else { mobile },
            status: g("status"),
            tracking_code: g("tracking_code"),
            id: b.id,
            service: b.service,
            provider: b.provider,
            updated_at: b.updated_at,
        }
    };
    let bookings = rows.into_iter().map(shown).collect();
    Ok(UpcomingOut {
        bookings,
        waiting: u32::try_from(waiting).unwrap_or(u32::MAX),
    })
}
