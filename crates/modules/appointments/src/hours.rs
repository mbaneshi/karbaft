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
use crate::model::{
    AvailabilityOverride, AvailabilityRule, Booking, Location, OverrideKind, Provider, Weekday,
};
use crate::own::{stored_settings, versioned};
use chrono::{DateTime, Datelike, Utc};
use chrono_tz::Tz;
use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Ctx, Db, Entity, Find, Read, Records, Tx,
    async_trait, json, sqlx, zone_in,
};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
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
    /// Rules with dates and one-off openings not yet over. They can open
    /// times outside the weekly hours, and setting the hours leaves them.
    pub extra_openings: usize,
    /// Switched-off doctors who still hold weekly hours of their own. Setting
    /// for every doctor leaves them as they are.
    pub inactive_with_hours: usize,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetInput {}

pub struct Get {
    pub(crate) db: Db,
}

/// A record with its id and version.
type Stored<T> = (String, i64, T);

/// Every record of a type, the oldest first; one that can't be read as `T` is
/// an error.
pub(crate) async fn load<T: Entity + DeserializeOwned>(
    records: &mut Records<'_>,
) -> Result<Vec<Stored<T>>, CommandError> {
    let rows = records.find(T::TYPE, &Find::all()).await?;
    let typed = |row| {
        let (id, data, version) = versioned(row)?;
        Ok((id, version, serde_json::from_value(data).map_err(other)?))
    };
    rows.into_iter().map(typed).collect()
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

/// Dated rules and "open" overrides still in force on or after `today`.
async fn extra_openings(
    records: &mut Records<'_>,
    today: &str,
    rules: &[(String, i64, AvailabilityRule)],
) -> Result<usize, CommandError> {
    let over = |until: &Option<String>| until.as_deref().is_some_and(|u| u < today);
    let rules = rules
        .iter()
        .filter(|(_, _, r)| r.provider.is_some() && dated(r) && !over(&r.valid_until))
        .count();
    let opened = load::<AvailabilityOverride>(records).await?;
    let opened = opened
        .iter()
        .filter(|(_, _, o)| o.kind == OverrideKind::Open && o.until.as_str() >= today)
        .count();
    Ok(rules + opened)
}

async fn read_hours(records: &mut Records<'_>, today: &str) -> Result<Hours, CommandError> {
    let providers = load::<Provider>(records).await?;
    let rules = load::<AvailabilityRule>(records).await?;
    let inactive_with_hours = providers
        .iter()
        .filter(|(id, _, p)| !p.active && !week_of(id, &rules).is_empty())
        .count();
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
    Ok(Hours {
        extra_openings: extra_openings(records, today, &rules).await?,
        providers,
        same,
        inactive_with_hours,
    })
}

#[async_trait]
impl Command for Get {
    const NAME: &'static str = "appointment.hours.get";
    const DESCRIPTION: &'static str = "The weekly working hours of each active doctor, as days with one or two time ranges, and whether all doctors share the same hours. Read only.";
    const PERMISSION: &'static str = "availability_rule:read";
    // A person's yes, like `hours.set`: letting an agent read a clinic's hours
    // on its own is a separate safety review (h0_safety).
    const AUTONOMY: Autonomy = Autonomy::Ask;
    fn reads(&self) -> bool {
        true
    }
    type Input = GetInput;
    type Output = Hours;

    async fn execute(&self, ctx: &Ctx, _: GetInput) -> Result<Hours, CommandError> {
        if ctx.actor.kind == ActorKind::Visitor {
            return Err(CommandError::Forbidden {
                reason: "visitors may not read the schedule".to_owned(),
            });
        }
        Get::answer(&mut self.db.read().await?, ctx.clock.now()).await
    }
}

impl Get {
    /// The command's answer, and a dashboard page's (`reads.rs`).
    pub(crate) async fn answer(read: &mut Read, now: DateTime<Utc>) -> Result<Hours, CommandError> {
        let today = today(read, now).await?;
        read_hours(&mut read.records(), &today).await
    }
}

/// The day it is at the site, as records write a date.
pub(crate) async fn today(read: &mut Read, now: DateTime<Utc>) -> Result<String, CommandError> {
    let today = now.with_timezone(&zone_in(read.conn()).await?);
    Ok(today.format("%Y-%m-%d").to_string())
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
    /// Days asked for that the booking settings (the site's or a doctor's
    /// closed days) keep closed. Saving is refused while there are any.
    pub closed_days: Vec<Weekday>,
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
    const DESCRIPTION: &'static str = "Set the weekly working hours in one step: the open days and one or two time ranges, for every active doctor or for one. Replaces that doctor's weekly rules. Never cancels a booking (those outside the new hours are counted and kept) and never touches a rule that has a start or end date. Refused while a chosen day is closed in the booking settings. With check_only it answers what would change and writes nothing.";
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
        let providers = load::<Provider>(&mut tx.records()).await?;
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
        let rules = load::<AvailabilityRule>(&mut tx.records()).await?;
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
        let bookings_outside = outside(&mut tx, ctx.clock.now(), &targets, &days, &spans).await?;
        // A day the settings keep closed would save and then offer nothing.
        let site = stored_settings(&mut tx.records()).await?;
        let closed_for = |p: &Provider| {
            p.switches
                .closed_weekdays
                .clone()
                .or_else(|| site.closed_weekdays.clone())
                .unwrap_or_else(|| vec![Weekday::Fri])
        };
        let closed_days: Vec<Weekday> = days
            .iter()
            .copied()
            .filter(|d| targets.iter().any(|(_, p)| closed_for(p).contains(d)))
            .collect();
        let mut out = SetOut {
            saved: false,
            providers: targets.len(),
            changed,
            bookings_outside,
            closed_days,
            dated_rules_kept,
        };
        if input.check_only {
            return Ok(out);
        }
        if !out.closed_days.is_empty() {
            return Err(field(
                "/days",
                "closed",
                "a chosen day is closed in the booking settings",
            ));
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
/// SQL still: with `Find` it reads every coming booking whole and takes twice
/// as long (19 ms against 11 at 2,000 bookings). It runs inside the write, so
/// `src/sql`, which takes a `Read`, is not its place yet.
async fn outside(
    tx: &mut Tx,
    now: DateTime<Utc>,
    targets: &[(String, Provider)],
    days: &[Weekday],
    spans: &[(u32, u32)],
) -> Result<usize, CommandError> {
    let zones: BTreeMap<String, Tz> = load::<Location>(&mut tx.records())
        .await?
        .into_iter()
        .filter_map(|(id, _, l)| l.timezone.parse().ok().map(|tz| (id, tz)))
        .collect();
    let site = zone_in(tx.conn()).await?;
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT data FROM appointments_booking
         WHERE json_extract(data, '$.status') IN
               ('held','booked','confirmed','pending_approval','pending_payment')
           AND json_extract(data, '$.start_at') > ?1
           AND NOT (json_extract(data, '$.status') = 'held'
                    AND COALESCE(json_extract(data, '$.hold_expires_at'), '') < ?1)",
    )
    .bind(now.to_rfc3339())
    .fetch_all(tx.conn())
    .await
    .map_err(other)?;
    // Ranges that touch are one stretch of free time.
    let spans: Vec<(u32, u32)> = match spans {
        [(a, b), (c, d)] if b == c => vec![(*a, *d)],
        other => other.to_vec(),
    };
    let mut count = 0;
    for (data,) in rows {
        let b: Booking = serde_json::from_str(&data).map_err(other)?;
        let Some(provider) = b.provider.as_deref() else {
            continue;
        };
        if !targets.iter().any(|(id, _)| id == provider) {
            continue;
        }
        let tz = zones.get(&b.location).copied().unwrap_or(site);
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
