//! Working hours in one step. The schedule keeps one `availability_rule` per
//! doctor, weekday and time range; an owner thinks "Saturday to Wednesday,
//! 16 to 20". `appointment.hours.get` reads the weekly rules back in that
//! shape, and `appointment.hours.set` replaces them for every doctor or for
//! one, in one transaction.
//!
//! What it never does: cancel or move a booking (those outside the new hours
//! are counted and kept), touch a rule with a start or end date (a seasonal
//! exception stays), or touch a resource's rules.

use crate::hold::{field, other};
use crate::model::{AvailabilityRule, Booking, Location, Provider, Weekday};
use chrono::{DateTime, Datelike, Utc};
use chrono_tz::Tz;
use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Ctx, Db, Entity, async_trait, json, sqlx,
};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sqlx::SqliteConnection;
use std::collections::BTreeMap;

const WEEK: [Weekday; 7] = [
    Weekday::Sat,
    Weekday::Sun,
    Weekday::Mon,
    Weekday::Tue,
    Weekday::Wed,
    Weekday::Thu,
    Weekday::Fri,
];

/// A time range within one day, `HH:MM` on a five-minute step.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
pub struct Range {
    pub start: String,
    pub end: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct DayHours {
    pub weekday: Weekday,
    pub ranges: Vec<Range>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ProviderHours {
    pub id: String,
    pub name: String,
    /// The weekly hours, Saturday first; a closed day is left out.
    pub days: Vec<DayHours>,
    /// Rules with a start or end date, which `appointment.hours.set` keeps.
    pub dated_rules: usize,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Hours {
    pub providers: Vec<ProviderHours>,
    /// True when every doctor has the same weekly hours.
    pub same: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetInput {}

pub struct Get {
    pub(crate) db: Db,
}

async fn load<T: DeserializeOwned>(
    conn: &mut SqliteConnection,
    table: &'static str,
) -> Result<Vec<(String, i64, T)>, CommandError> {
    let sql = format!("SELECT id, version, data FROM {table} ORDER BY created_at, id");
    let rows: Vec<(String, i64, String)> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_all(&mut *conn)
        .await
        .map_err(other)?;
    rows.into_iter()
        .map(|(id, v, d)| serde_json::from_str(&d).map(|t| (id, v, t)).map_err(other))
        .collect()
}

fn dated(r: &AvailabilityRule) -> bool {
    r.valid_from.is_some() || r.valid_until.is_some()
}

/// The weekly (undated) hours of one doctor, Saturday first.
fn week_of(provider: &str, rules: &[(String, i64, AvailabilityRule)]) -> Vec<DayHours> {
    WEEK.iter()
        .filter_map(|day| {
            let mut ranges: Vec<Range> = rules
                .iter()
                .map(|(_, _, r)| r)
                .filter(|r| {
                    r.provider.as_deref() == Some(provider) && r.weekday == *day && !dated(r)
                })
                .map(|r| Range {
                    start: r.start.clone(),
                    end: r.end.clone(),
                })
                .collect();
            ranges.sort();
            (!ranges.is_empty()).then_some(DayHours {
                weekday: *day,
                ranges,
            })
        })
        .collect()
}

async fn read_hours(conn: &mut SqliteConnection) -> Result<Hours, CommandError> {
    let providers = load::<Provider>(conn, "appointments_provider").await?;
    let rules = load::<AvailabilityRule>(conn, "appointments_availability_rule").await?;
    let providers: Vec<ProviderHours> = providers
        .into_iter()
        .filter(|(_, _, p)| p.active)
        .map(|(id, _, p)| ProviderHours {
            days: week_of(&id, &rules),
            dated_rules: rules
                .iter()
                .filter(|(_, _, r)| r.provider.as_deref() == Some(id.as_str()) && dated(r))
                .count(),
            name: p.name,
            id,
        })
        .collect();
    let same = providers.windows(2).all(|w| w[0].days == w[1].days);
    Ok(Hours { providers, same })
}

#[async_trait]
impl Command for Get {
    const NAME: &'static str = "appointment.hours.get";
    const DESCRIPTION: &'static str = "The weekly working hours of each active doctor, as days with one or two time ranges, and whether all doctors share the same hours. Read only.";
    const PERMISSION: &'static str = "availability_rule:read";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    type Input = GetInput;
    type Output = Hours;

    async fn execute(&self, ctx: &Ctx, _: GetInput) -> Result<Hours, CommandError> {
        if ctx.actor.kind == ActorKind::Visitor {
            return Err(CommandError::Forbidden {
                reason: "visitors may not read the schedule".to_owned(),
            });
        }
        let mut read = self.db.read().await?;
        read_hours(read.conn()).await
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetInput {
    /// One doctor's id; left out, the hours are set for every active doctor.
    #[serde(default)]
    pub provider: Option<String>,
    /// The open days. An empty list closes the week.
    pub days: Vec<Weekday>,
    /// One or two ranges, the same on each open day (two when the clinic
    /// closes at noon).
    pub ranges: Vec<Range>,
    /// True: answer what would change and write nothing.
    #[serde(default)]
    pub check_only: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct SetOut {
    /// False for `check_only`.
    pub saved: bool,
    /// The doctors whose hours were (or would be) set.
    pub providers: usize,
    /// Of those, the names of doctors whose hours differed from the new ones.
    pub changed: Vec<String>,
    /// Bookings still to come that lie outside the new hours. They are kept.
    pub bookings_outside: usize,
    /// Rules with a start or end date, left as they are.
    pub dated_rules_kept: usize,
}

pub struct Set {
    pub(crate) db: Db,
}

fn minutes(t: &str) -> Option<u32> {
    let (h, m) = t.split_once(':')?;
    let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
    (t.len() == 5 && h < 24 && m < 60 && m % 5 == 0).then_some(h * 60 + m)
}

/// The ranges in order, or the field error.
fn checked_ranges(ranges: &[Range]) -> Result<Vec<(u32, u32)>, CommandError> {
    if ranges.is_empty() || ranges.len() > 2 {
        return Err(field("/ranges", "count", "give one or two time ranges"));
    }
    let mut out = vec![];
    for (i, r) in ranges.iter().enumerate() {
        let at = |k: &str| format!("/ranges/{i}/{k}");
        let start = minutes(&r.start).ok_or_else(|| {
            field(
                &at("start"),
                "format",
                "a time is HH:MM on a five-minute step",
            )
        })?;
        let end = minutes(&r.end).ok_or_else(|| {
            field(
                &at("end"),
                "format",
                "a time is HH:MM on a five-minute step",
            )
        })?;
        if start >= end {
            return Err(field(&at("end"), "order", "a range ends after it starts"));
        }
        out.push((start, end));
    }
    out.sort_unstable();
    if out.len() == 2 && out[0].1 > out[1].0 {
        return Err(field(
            "/ranges/1/start",
            "overlap",
            "the two ranges overlap",
        ));
    }
    Ok(out)
}

fn weekday_of(d: chrono::Weekday) -> Weekday {
    WEEK.into_iter()
        .find(|w| w.to_chrono() == d)
        .unwrap_or(Weekday::Sat)
}

#[async_trait]
impl Command for Set {
    const NAME: &'static str = "appointment.hours.set";
    const DESCRIPTION: &'static str = "Set the weekly working hours in one step: the open days and one or two time ranges, for every active doctor or for one. Replaces that doctor's weekly rules. Never cancels a booking (those outside the new hours are counted and kept) and never touches a rule that has a start or end date. With check_only it answers what would change and writes nothing.";
    const PERMISSION: &'static str = "availability_rule:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = SetInput;
    type Output = SetOut;

    async fn execute(&self, ctx: &Ctx, input: SetInput) -> Result<SetOut, CommandError> {
        let spans = checked_ranges(&input.ranges)?;
        let mut days = input.days.clone();
        days.sort_by_key(|d| WEEK.iter().position(|w| w == d));
        days.dedup();
        let mut ranges = input.ranges.clone();
        ranges.sort();
        let wanted: Vec<DayHours> = days
            .iter()
            .map(|d| DayHours {
                weekday: *d,
                ranges: ranges.clone(),
            })
            .collect();

        let mut tx = self.db.write(Self::NAME).await?;
        let providers = load::<Provider>(tx.conn(), "appointments_provider").await?;
        let targets: Vec<(String, Provider)> = match input.provider.as_deref().map(str::trim) {
            Some(id) => {
                let found = providers.into_iter().find(|(p, _, _)| p == id);
                let Some((id, _, p)) = found else {
                    return Err(field("/provider", "unknown", "no such doctor"));
                };
                vec![(id, p)]
            }
            None => providers
                .into_iter()
                .filter(|(_, _, p)| p.active)
                .map(|(id, _, p)| (id, p))
                .collect(),
        };
        if targets.is_empty() {
            return Err(field("/provider", "none", "the site has no active doctor"));
        }
        let rules = load::<AvailabilityRule>(tx.conn(), "appointments_availability_rule").await?;
        let is_target = |r: &AvailabilityRule| {
            r.provider
                .as_deref()
                .is_some_and(|p| targets.iter().any(|(id, _)| id == p))
        };
        let changed: Vec<String> = targets
            .iter()
            .filter(|(id, _)| week_of(id, &rules) != wanted)
            .map(|(_, p)| p.name.clone())
            .collect();
        let dated_rules_kept = rules
            .iter()
            .filter(|(_, _, r)| is_target(r) && dated(r))
            .count();
        let bookings_outside = outside(tx.conn(), ctx.clock.now(), &targets, &days, &spans).await?;
        let mut out = SetOut {
            saved: false,
            providers: targets.len(),
            changed,
            bookings_outside,
            dated_rules_kept,
        };
        if input.check_only {
            return Ok(out);
        }
        for (id, version, r) in &rules {
            if is_target(r) && !dated(r) {
                tx.delete(ctx, AvailabilityRule::TYPE, id, *version).await?;
            }
        }
        for (provider, _) in &targets {
            for day in &days {
                for r in &ranges {
                    let data = json!({"provider": provider, "weekday": day,
                                      "start": r.start, "end": r.end});
                    tx.create(ctx, AvailabilityRule::TYPE, data).await?;
                }
            }
        }
        tx.commit().await?;
        out.saved = true;
        Ok(out)
    }
}

/// How many bookings still to come, of these doctors, lie outside the hours.
async fn outside(
    conn: &mut SqliteConnection,
    now: DateTime<Utc>,
    targets: &[(String, Provider)],
    days: &[Weekday],
    spans: &[(u32, u32)],
) -> Result<usize, CommandError> {
    let zones: BTreeMap<String, Tz> = load::<Location>(conn, "appointments_location")
        .await?
        .into_iter()
        .filter_map(|(id, _, l)| l.timezone.parse().ok().map(|tz| (id, tz)))
        .collect();
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT data FROM appointments_booking
         WHERE json_extract(data, '$.status') IN
               ('held','booked','confirmed','pending_approval','pending_payment')
           AND json_extract(data, '$.start_at') > ?",
    )
    .bind(now.to_rfc3339())
    .fetch_all(&mut *conn)
    .await
    .map_err(other)?;
    let mut count = 0;
    for (data,) in rows {
        let b: Booking = serde_json::from_str(&data).map_err(other)?;
        let Some(provider) = b.provider.as_deref() else {
            continue;
        };
        if !targets.iter().any(|(id, _)| id == provider) {
            continue;
        }
        let tz = zones
            .get(&b.location)
            .copied()
            .unwrap_or(chrono_tz::Asia::Tehran);
        let local = |t: &str| DateTime::parse_from_rfc3339(t).map(|t| t.with_timezone(&tz));
        let (Ok(start), Ok(end)) = (local(&b.start_at), local(&b.end_at)) else {
            continue;
        };
        let at = |t: DateTime<Tz>| {
            use chrono::Timelike as _;
            t.hour() * 60 + t.minute()
        };
        let (from, to) = (at(start), at(end));
        let open = days.contains(&weekday_of(start.weekday()))
            && start.date_naive() == end.date_naive()
            && spans.iter().any(|(a, z)| from >= *a && to <= *z);
        if !open {
            count += 1;
        }
    }
    Ok(count)
}
