//! `appointment.find_slots`: the visitor-facing read. It tells the public
//! booking page (and later the AI agent) which services, doctors, days and
//! times are free, by loading the entities and the occupancy grid and
//! handing them to the pure engine. It returns no personal data.

use crate::engine::{self, OverrideIn, RuleIn, Span, Want};
use crate::messages::location_tz;
use crate::model::{
    AvailabilityOverride, AvailabilityRule, OverrideKind, Provider, ProviderService, Question,
    ResourceUnit, Service, ServiceRequirement,
};
use crate::occupancy::db_time;
use crate::switches::{BookingSettings, Effective, PROVIDER_QUESTION, resolve};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Days, Duration, NaiveDate, NaiveTime, Utc};
use chrono_tz::Tz;
use karb_core::sdk::jalali::{day_label, persian_digits};
use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Ctx, Db, FieldErrors, Lang, SqliteConnection,
    anyhow, async_trait, base_lang_in, sqlx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::HashMap;

/// How many days the day list spans (the horizon may cut it shorter).
const DAYS_SHOWN: u64 = 14;

/// The most days `from`..`to` may span, both ends counted.
const MAX_RANGE_DAYS: i64 = 31;

/// How far ahead staff may book (the visitor horizon does not apply).
const STAFF_HORIZON_DAYS: u32 = 3650;

/// How many days `empty_note` looks through for a free one at most.
const MAX_SCAN_DAYS: u32 = 366;

#[derive(Debug, Default, Deserialize, JsonSchema)]
pub struct FindSlotsInput {
    /// A service id; omit to list the bookable services.
    pub service: Option<String>,
    /// A provider id, or `"any"` for whoever is free; omit to list providers.
    pub provider: Option<String>,
    /// A local day `YYYY-MM-DD`; omit to list days without times.
    pub day: Option<String>,
    /// The first local day `YYYY-MM-DD` to list; omitted with `to`: today.
    #[schemars(length(max = 10))]
    pub from: Option<String>,
    /// The last local day to list, at most 31 days from `from`; omitted with
    /// `from`: 14 days. With either of the two, `page` is not used.
    #[schemars(length(max = 10))]
    pub to: Option<String>,
    /// Which 14-day page of days to list (0 = from today). Omitted: the
    /// page holding `day`, or the first.
    #[serde(default)]
    pub page: Option<u32>,
    /// Staff mode (the dashboard's booking dialog): the online switches,
    /// notice and horizon do not apply. Honoured only for a person or the
    /// system holding `booking:write`; ignored for visitors and the agent.
    #[serde(default)]
    pub staff: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ServiceCard {
    pub id: String,
    pub name: String,
    pub duration_min: u32,
    pub price_text: String,
    pub questions: Vec<Question>,
    /// Whether booking it online needs the SMS code (its effective switch).
    pub sms_code: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ProviderCard {
    pub id: String,
    pub name: String,
    pub title: String,
    pub photo: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct DayCard {
    /// `YYYY-MM-DD`, local.
    pub date: String,
    /// Jalali weekday and date, Persian digits.
    pub label: String,
    pub free: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct SlotCard {
    /// RFC 3339 UTC start.
    pub start: String,
    /// Local `HH:MM`, Persian digits.
    pub label: String,
    /// Opaque; `appointment.hold` takes it back.
    pub token: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct FindSlotsOutput {
    pub services: Vec<ServiceCard>,
    pub providers: Vec<ProviderCard>,
    pub any_provider: bool,
    /// The site's word for the one a booking is with (booking settings).
    pub provider_label: String,
    /// The question asked before the visitor picks one (booking settings).
    pub provider_question: String,
    pub days: Vec<DayCard>,
    pub slots: Vec<SlotCard>,
    /// Nothing can be booked with what was asked for, anywhere within the
    /// horizon (not only on the listed days).
    pub empty_note: bool,
    /// The 14-day page `days` shows.
    pub page: u32,
    /// Earlier / later pages of days exist within the horizon.
    pub more_before: bool,
    pub more_after: bool,
}

/// URL-safe base64 of `service|provider-or-any|rfc3339`. Unsigned in v1:
/// hold re-checks everything. Signing comes with the AI tools.
pub fn slot_token(service: &str, provider: Option<&str>, start: DateTime<Utc>) -> String {
    let raw = format!(
        "{service}|{}|{}",
        provider.unwrap_or("any"),
        start.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
    );
    URL_SAFE_NO_PAD.encode(raw)
}

/// The inverse of [`slot_token`]; `None` for anything malformed. A provider
/// of `"any"` comes back as `None`.
pub fn parse_token(t: &str) -> Option<(String, Option<String>, DateTime<Utc>)> {
    let raw = String::from_utf8(URL_SAFE_NO_PAD.decode(t).ok()?).ok()?;
    let mut it = raw.splitn(3, '|');
    let (service, provider, start) = (it.next()?, it.next()?, it.next()?);
    if service.is_empty() || provider.is_empty() {
        return None;
    }
    let start = DateTime::parse_from_rfc3339(start)
        .ok()?
        .with_timezone(&Utc);
    let provider = (provider != "any").then(|| provider.to_owned());
    Some((service.to_owned(), provider, start))
}

fn invalid(msg: &str) -> CommandError {
    CommandError::Invalid(FieldErrors::root("invalid", msg.to_owned()))
}

fn other(e: sqlx::Error) -> CommandError {
    CommandError::Other(anyhow::Error::from(e))
}

/// One entity row, typed; `None` when absent.
async fn load<T: DeserializeOwned>(
    conn: &mut SqliteConnection,
    table: &str,
    id: &str,
) -> Result<Option<T>, CommandError> {
    let row: Option<(String,)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT data FROM {table} WHERE id = ?"
    )))
    .bind(id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(other)?;
    row.map(|(d,)| serde_json::from_str(&d).map_err(|e| CommandError::Other(e.into())))
        .transpose()
}

/// Every row of a table (oldest first), typed, with ids.
pub(crate) async fn load_all<T: DeserializeOwned>(
    conn: &mut SqliteConnection,
    table: &str,
    filter: &str,
    bind: Option<&str>,
) -> Result<Vec<(String, T)>, CommandError> {
    let binds: Vec<&str> = bind.into_iter().collect();
    load_where(conn, table, filter, &binds).await
}

/// [`load_all`] with any number of values in the filter.
async fn load_where<T: DeserializeOwned>(
    conn: &mut SqliteConnection,
    table: &str,
    filter: &str,
    binds: &[&str],
) -> Result<Vec<(String, T)>, CommandError> {
    let sql = format!("SELECT id, data FROM {table} {filter} ORDER BY created_at, id");
    let mut q = sqlx::query_as::<_, (String, String)>(sqlx::AssertSqlSafe(sql));
    for b in binds {
        q = q.bind((*b).to_owned());
    }
    let rows = q.fetch_all(&mut *conn).await.map_err(other)?;
    rows.into_iter()
        .map(|(id, d)| {
            serde_json::from_str(&d)
                .map(|v| (id, v))
                .map_err(|e| CommandError::Other(e.into()))
        })
        .collect()
}

/// The placeholders of an `IN` list of `n` values; an empty list matches nothing.
fn marks(n: usize) -> String {
    if n == 0 {
        "NULL".to_owned()
    } else {
        vec!["?"; n].join(", ")
    }
}

pub(crate) async fn settings(conn: &mut SqliteConnection) -> Result<BookingSettings, CommandError> {
    let row: Option<(String,)> =
        sqlx::query_as("SELECT data FROM appointments_booking_settings LIMIT 1")
            .fetch_optional(&mut *conn)
            .await
            .map_err(other)?;
    match row {
        Some((d,)) => serde_json::from_str(&d).map_err(|e| CommandError::Other(e.into())),
        None => Ok(BookingSettings::default()),
    }
}

fn time(s: &str) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(s, "%H:%M").ok()
}

fn date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
}

/// Everything about one service that the engine needs, loaded once.
pub(crate) struct ServiceCtx {
    pub service: Service,
    pub tz: Tz,
    pub site: BookingSettings,
    /// Active, online providers offering it: `(id, provider, duration)`.
    pub providers: Vec<(String, Provider, u32)>,
    /// `(pool, quantity)` the service occupies.
    pub requirements: Vec<(String, u32)>,
    /// Staff booking: the online switches, notice and horizon do not apply.
    pub staff: bool,
}

/// Loads a service and the providers that offer it and are bookable online.
/// `None` when the service is missing, inactive or switched off online.
/// With `staff`, the online switches are ignored (staff book services and
/// providers that are not bookable online).
pub(crate) async fn service_ctx_as(
    conn: &mut SqliteConnection,
    service_id: &str,
    staff: bool,
) -> Result<Option<ServiceCtx>, CommandError> {
    let Some(service) = load::<Service>(conn, "appointments_service", service_id).await? else {
        return Ok(None);
    };
    let site = settings(conn).await?;
    let online = resolve(&site, &service.switches, None, service.duration_min).online;
    if !service.active || !(online || staff) {
        return Ok(None);
    }
    let tz = location_tz(conn, &service.location).await;
    let links: Vec<(String, ProviderService)> = load_all(
        conn,
        "appointments_provider_service",
        "WHERE json_extract(data, '$.service') = ?",
        Some(service_id),
    )
    .await?;
    let requirements: Vec<(String, u32)> = load_all::<ServiceRequirement>(
        conn,
        "appointments_service_requirement",
        "WHERE json_extract(data, '$.service') = ?",
        Some(service_id),
    )
    .await?
    .into_iter()
    .map(|(_, r)| (r.pool, r.quantity))
    .collect();
    let ids: Vec<&str> = links.iter().map(|(_, l)| l.provider.as_str()).collect();
    let filter = format!("WHERE id IN ({})", marks(ids.len()));
    let found: HashMap<String, Provider> = load_where(conn, "appointments_provider", &filter, &ids)
        .await?
        .into_iter()
        .collect();
    let mut providers = Vec::new();
    for (_, link) in links {
        let Some(p) = found.get(&link.provider).cloned() else {
            continue;
        };
        let duration = link.duration_override_min.unwrap_or(service.duration_min);
        let eff = resolve(&site, &service.switches, Some(&p.switches), duration);
        if p.active && (eff.online || staff) {
            providers.push((link.provider, p, duration));
        }
    }
    Ok(Some(ServiceCtx {
        service,
        tz,
        site,
        providers,
        requirements,
        staff,
    }))
}

impl ServiceCtx {
    pub(crate) fn effective(&self, p: &Provider, duration: u32) -> Effective {
        resolve(
            &self.site,
            &self.service.switches,
            Some(&p.switches),
            duration,
        )
    }

    /// The furthest bookable day offset for one provider or, for `None`,
    /// for any of them.
    pub(crate) fn horizon_days(&self, provider: Option<&str>) -> u32 {
        self.providers
            .iter()
            .filter(|(id, _, _)| provider.is_none_or(|p| p == id))
            .map(|(_, p, d)| self.effective(p, *d).horizon_days)
            .max()
            .unwrap_or(0)
    }

    /// Whether "any provider" is offered for this service.
    pub(crate) fn any_allowed(&self) -> bool {
        self.providers.len() > 1
            && resolve(
                &self.site,
                &self.service.switches,
                None,
                self.service.duration_min,
            )
            .any_provider
    }
}

/// What the free starts of one service are read from. Each kind of thing is
/// read once, however many doctors, units and days are asked about.
pub(crate) struct Calendars {
    rules: Vec<AvailabilityRule>,
    overrides: Vec<AvailabilityOverride>,
    /// The active units of each pool the service needs, in the pool's order.
    pools: Vec<(u32, Vec<String>)>,
    /// The calendars read: the asked providers and those units.
    ids: Vec<String>,
    /// Taken cells of each calendar, in time order: `(stored text, instant)`.
    taken: HashMap<String, Vec<(String, DateTime<Utc>)>>,
}

impl Calendars {
    /// Hours, absences and units, without what is taken.
    pub(crate) async fn load(
        conn: &mut SqliteConnection,
        cx: &ServiceCtx,
        providers: &[&str],
    ) -> Result<Self, CommandError> {
        let pool_ids: Vec<&str> = cx.requirements.iter().map(|(p, _)| p.as_str()).collect();
        let units: Vec<(String, ResourceUnit)> = if pool_ids.is_empty() {
            Vec::new()
        } else {
            let filter = format!(
                "WHERE json_extract(data, '$.pool') IN ({})",
                marks(pool_ids.len())
            );
            load_where(conn, "appointments_resource_unit", &filter, &pool_ids).await?
        };
        let pools: Vec<(u32, Vec<String>)> = cx
            .requirements
            .iter()
            .map(|(pool, qty)| {
                let of_pool = units.iter().filter(|(_, u)| u.active && u.pool == *pool);
                (*qty, of_pool.map(|(id, _)| id.clone()).collect())
            })
            .collect();
        let mut ids: Vec<String> = providers.iter().map(|p| (*p).to_owned()).collect();
        ids.extend(pools.iter().flat_map(|(_, u)| u.iter().cloned()));
        ids.sort();
        ids.dedup();

        let binds: Vec<&str> = ids.iter().chain(&ids).map(String::as_str).collect();
        let list = marks(ids.len());
        let filter = format!(
            "WHERE json_extract(data, '$.provider') IN ({list}) OR json_extract(data, '$.unit') IN ({list})"
        );
        let rules = load_where(conn, "appointments_availability_rule", &filter, &binds)
            .await?
            .into_iter()
            .map(|(_, r)| r)
            .collect();
        let overrides = load_all(
            conn,
            "appointments_availability_override",
            "WHERE json_extract(data, '$.location') = ?",
            Some(&cx.service.location),
        )
        .await?
        .into_iter()
        .map(|(_, o)| o)
        .collect();
        Ok(Self {
            rules,
            overrides,
            pools,
            ids,
            taken: HashMap::new(),
        })
    }

    /// Reads the non-expired occupied cells around the days `first..=last`,
    /// for every calendar. They already include other bookings' buffer cells.
    pub(crate) async fn read_taken(
        &mut self,
        conn: &mut SqliteConnection,
        now: DateTime<Utc>,
        first: NaiveDate,
        last: NaiveDate,
    ) -> Result<(), CommandError> {
        let from = first.and_time(NaiveTime::MIN).and_utc() - Duration::days(1);
        let to = last.and_time(NaiveTime::MIN).and_utc() + Duration::days(2);
        let sql = format!(
            "SELECT calendar_id, cell_start FROM appointments_occupancy
             WHERE calendar_id IN ({}) AND cell_start >= ? AND cell_start < ?
               AND (expires_at IS NULL OR expires_at > ?)
             ORDER BY calendar_id, cell_start",
            marks(self.ids.len())
        );
        let mut q = sqlx::query_as::<_, (String, String)>(sqlx::AssertSqlSafe(sql));
        for id in &self.ids {
            q = q.bind(id.clone());
        }
        let rows = q
            .bind(db_time(from))
            .bind(db_time(to))
            .bind(db_time(now))
            .fetch_all(&mut *conn)
            .await
            .map_err(other)?;
        self.taken.clear();
        for (calendar, cell) in rows {
            let Ok(t) = DateTime::parse_from_rfc3339(&cell) else {
                continue;
            };
            let at = t.with_timezone(&Utc);
            self.taken.entry(calendar).or_default().push((cell, at));
        }
        Ok(())
    }

    /// The taken cells of one calendar around `day`, merged into spans.
    fn busy(&self, calendar: &str, day: NaiveDate) -> Vec<Span> {
        let Some(cells) = self.taken.get(calendar) else {
            return Vec::new();
        };
        let mid = day.and_time(NaiveTime::MIN).and_utc();
        let (from, to) = (
            db_time(mid - Duration::days(1)),
            db_time(mid + Duration::days(2)),
        );
        let first = cells.partition_point(|(c, _)| *c < from);
        let mut out: Vec<Span> = Vec::new();
        for (_, start) in cells[first..].iter().take_while(|(c, _)| *c < to) {
            let (start, end) = (*start, *start + Duration::minutes(5));
            match out.last_mut() {
                Some(l) if start <= l.end => l.end = l.end.max(end),
                _ => out.push(Span { start, end }),
            }
        }
        out
    }

    /// The requirement units' calendars for `day`.
    fn units(&self, cx: &ServiceCtx, day: NaiveDate) -> Units {
        let closed = eff_closed(&resolve(
            &cx.site,
            &cx.service.switches,
            None,
            cx.service.duration_min,
        ));
        let pools = self
            .pools
            .iter()
            .map(|(qty, units)| {
                let cals = units.iter().map(|id| UnitCal {
                    id: id.clone(),
                    open: self.open(cx, Cal::Unit(id), &closed, day),
                    busy: self.busy(id, day),
                });
                (*qty, cals.collect())
            })
            .collect();
        Units { pools }
    }

    /// The free start times of one provider on one local day. With
    /// `ignore_busy`, what is already booked is left out: the starts the setup
    /// and switches allow at all.
    #[allow(clippy::too_many_arguments)]
    fn provider_starts(
        &self,
        cx: &ServiceCtx,
        provider_id: &str,
        provider: &Provider,
        duration: u32,
        now: DateTime<Utc>,
        day: NaiveDate,
        ignore_busy: bool,
    ) -> Vec<DateTime<Utc>> {
        let eff = cx.effective(provider, duration);
        let open = self.open(cx, Cal::Provider(provider_id), &eff_closed(&eff), day);
        if open.is_empty() {
            return Vec::new();
        }
        let busy = if ignore_busy {
            Vec::new()
        } else {
            self.busy(provider_id, day)
        };
        let want = Want {
            duration_min: duration,
            buffer_before_min: eff.buffer_before_min,
            buffer_after_min: eff.buffer_after_min,
            start_step_min: eff.start_step_min,
            min_notice_min: if cx.staff { 0 } else { eff.min_notice_min },
            horizon_days: if cx.staff {
                STAFF_HORIZON_DAYS
            } else {
                eff.horizon_days
            },
        };
        let starts = engine::free_starts(&open, &busy, &want, now, cx.tz, day);
        if cx.requirements.is_empty() || starts.is_empty() {
            return starts;
        }
        let reqs = self.units(cx, day);
        let (before, after) = (
            Duration::minutes(eff.buffer_before_min.into()),
            Duration::minutes(eff.buffer_after_min.into()),
        );
        let dur = Duration::minutes(duration.into());
        starts
            .into_iter()
            .filter(|t| {
                reqs.pick_with(
                    Span {
                        start: *t - before,
                        end: *t + dur + after,
                    },
                    ignore_busy,
                )
                .is_some()
            })
            .collect()
    }

    /// Open spans of one calendar on `day`: its own rules, its own overrides and
    /// the whole-location overrides.
    fn open(
        &self,
        cx: &ServiceCtx,
        cal: Cal<'_>,
        closed: &[chrono::Weekday],
        day: NaiveDate,
    ) -> Vec<Span> {
        let rules: Vec<RuleIn> = self
            .rules
            .iter()
            .filter(|r| match cal {
                Cal::Provider(i) => r.provider.as_deref() == Some(i),
                Cal::Unit(i) => r.unit.as_deref() == Some(i),
            })
            .filter_map(|r| {
                Some(RuleIn {
                    weekday: r.weekday.to_chrono(),
                    start: time(&r.start)?,
                    end: time(&r.end)?,
                    valid_from: r.valid_from.as_deref().and_then(date),
                    valid_until: r.valid_until.as_deref().and_then(date),
                })
            })
            .collect();
        let overrides: Vec<OverrideIn> = self
            .overrides
            .iter()
            .filter(|o| {
                let whole = o.provider.is_none() && o.unit.is_none();
                let mine = match cal {
                    Cal::Provider(i) => o.provider.as_deref() == Some(i),
                    Cal::Unit(i) => o.unit.as_deref() == Some(i),
                };
                whole || mine
            })
            .filter_map(|o| {
                let open = o.kind == OverrideKind::Open;
                let (start, end) = (
                    o.start.as_deref().and_then(time),
                    o.end.as_deref().and_then(time),
                );
                if open && (start.is_none() || end.is_none()) {
                    return None;
                }
                Some(OverrideIn {
                    from: date(&o.from)?,
                    until: date(&o.until)?,
                    open,
                    start,
                    end,
                })
            })
            .collect();
        engine::open_spans(&rules, &overrides, closed, cx.tz, day)
    }
}

enum Cal<'a> {
    Provider(&'a str),
    Unit(&'a str),
}

struct UnitCal {
    id: String,
    open: Vec<Span>,
    busy: Vec<Span>,
}

/// The units each requirement of a service needs, with their calendars for
/// one day.
pub(crate) struct Units {
    pools: Vec<(u32, Vec<UnitCal>)>,
}

impl Units {
    /// The concrete unit ids that serve `window` (first free ones, pool by
    /// pool), or `None` when some requirement cannot be met. Task 7's hold
    /// books these.
    pub(crate) fn pick(&self, window: Span) -> Option<Vec<String>> {
        self.pick_with(window, false)
    }

    /// [`Units::pick`]; with `ignore_busy`, only opening hours count.
    pub(crate) fn pick_with(&self, window: Span, ignore_busy: bool) -> Option<Vec<String>> {
        let mut out = Vec::new();
        for (qty, units) in &self.pools {
            let cands: Vec<(String, Vec<Span>)> = units
                .iter()
                .filter(|u| {
                    u.open
                        .iter()
                        .any(|o| o.start <= window.start && window.end <= o.end)
                })
                .map(|u| {
                    let busy = if ignore_busy { vec![] } else { u.busy.clone() };
                    (u.id.clone(), busy)
                })
                .collect();
            out.extend(engine::units_free(&cands, window, *qty)?);
        }
        Some(out)
    }
}

/// Loads the requirement units' calendars for `day`.
pub(crate) async fn load_units(
    conn: &mut SqliteConnection,
    cx: &ServiceCtx,
    now: DateTime<Utc>,
    day: NaiveDate,
) -> Result<Units, CommandError> {
    let mut read = Calendars::load(conn, cx, &[]).await?;
    read.read_taken(conn, now, day, day).await?;
    Ok(read.units(cx, day))
}

fn eff_closed(eff: &Effective) -> Vec<chrono::Weekday> {
    eff.closed_weekdays.iter().map(|w| w.to_chrono()).collect()
}

impl ServiceCtx {
    /// The ids of the providers a question about `provider` looks at.
    pub(crate) fn asked(&self, provider: Option<&str>) -> Vec<&str> {
        self.providers
            .iter()
            .map(|(id, _, _)| id.as_str())
            .filter(|id| provider.is_none_or(|p| p == *id))
            .collect()
    }
}

impl Calendars {
    /// The free starts on `day` for one provider (`Some(id)`) or for whoever
    /// is free (`None`, when the service allows it), each with the providers
    /// free then, in time order. What is taken must have been read for `day`,
    /// unless `ignore_busy` leaves it out.
    pub(crate) fn starts_on(
        &self,
        cx: &ServiceCtx,
        provider: Option<&str>,
        now: DateTime<Utc>,
        day: NaiveDate,
        ignore_busy: bool,
    ) -> Vec<(DateTime<Utc>, Vec<String>)> {
        let mut per = Vec::new();
        match provider {
            Some(id) => {
                if let Some((_, p, dur)) = cx.providers.iter().find(|(pid, _, _)| pid == id) {
                    per.push((
                        id.to_owned(),
                        self.provider_starts(cx, id, p, *dur, now, day, ignore_busy),
                    ));
                }
            }
            None if cx.any_allowed() => {
                for (id, p, dur) in &cx.providers {
                    per.push((
                        id.clone(),
                        self.provider_starts(cx, id, p, *dur, now, day, ignore_busy),
                    ));
                }
            }
            None => {}
        }
        engine::merge_any(per)
    }
}

/// One start re-checked against the setup and the switches (Task 7's hold,
/// Task 11's staff booking), leaving out what is already booked: whether it
/// is taken is the caller's question, asked in its write transaction.
pub(crate) struct SlotCheck {
    pub cx: ServiceCtx,
    /// The local day of the start.
    pub day: NaiveDate,
    /// The providers for whom the start is valid, in input order: one when
    /// a provider was named, the candidates for "any" otherwise.
    pub providers: Vec<String>,
}

/// `None` unless the service is active (and online, for visitors), the
/// provider offers it (and is online), and `start` is one of the starts the
/// engine allows that day: on the step grid, inside opening hours and, for
/// visitors (`staff` false), past the notice and within the horizon.
pub(crate) async fn check_slot(
    conn: &mut SqliteConnection,
    service_id: &str,
    provider: Option<&str>,
    start: DateTime<Utc>,
    now: DateTime<Utc>,
    staff: bool,
) -> Result<Option<SlotCheck>, CommandError> {
    let Some(cx) = service_ctx_as(conn, service_id, staff).await? else {
        return Ok(None);
    };
    let day = start.with_timezone(&cx.tz).date_naive();
    let read = Calendars::load(conn, &cx, &cx.asked(provider)).await?;
    let starts = read.starts_on(&cx, provider, now, day, true);
    let Some((_, ids)) = starts.into_iter().find(|(t, _)| *t == start) else {
        return Ok(None);
    };
    let providers: Vec<String> = cx
        .providers
        .iter()
        .map(|(id, _, _)| id.clone())
        .filter(|id| ids.contains(id))
        .collect();
    if providers.is_empty() {
        return Ok(None);
    }
    Ok(Some(SlotCheck { cx, day, providers }))
}

pub struct FindSlots {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for FindSlots {
    const NAME: &'static str = "appointment.find_slots";
    const DESCRIPTION: &'static str = "List the bookable services, then the providers of a service, then free days, then free start times (service, provider or \"any\", day). Returns no personal data.";
    const PERMISSION: &'static str = "appointment:visit";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    const VISITOR: bool = true;
    type Input = FindSlotsInput;
    type Output = FindSlotsOutput;

    async fn execute(
        &self,
        ctx: &Ctx,
        input: FindSlotsInput,
    ) -> Result<FindSlotsOutput, CommandError> {
        let now = ctx.clock.now();
        let staff = input.staff
            && matches!(ctx.actor.kind, ActorKind::Human | ActorKind::System)
            && ctx.actor.can("booking:write");
        let day = match input.day.as_deref() {
            Some(d) => Some(date(d).ok_or_else(|| invalid("day must be YYYY-MM-DD"))?),
            None => None,
        };
        let bound = |v: Option<&str>| match v {
            Some(d) => date(d)
                .map(Some)
                .ok_or_else(|| invalid("from and to must be YYYY-MM-DD")),
            None => Ok(None),
        };
        let (from, to) = (bound(input.from.as_deref())?, bound(input.to.as_deref())?);
        if let Some(to) = to {
            let from = from.unwrap_or_else(|| now.date_naive());
            if (to - from).num_days() >= MAX_RANGE_DAYS || (input.from.is_some() && to < from) {
                return Err(invalid("to must be on or after from, within 31 days"));
            }
        }
        let mut read = self.db.read().await?;
        let conn = read.conn();

        let all: Vec<(String, Service)> = load_all(conn, "appointments_service", "", None).await?;
        let site = settings(conn).await?;
        let services: Vec<ServiceCard> = all
            .into_iter()
            .filter_map(|(id, s)| {
                let eff = resolve(&site, &s.switches, None, s.duration_min);
                (s.active && (staff || eff.online)).then_some(ServiceCard {
                    id,
                    name: s.name,
                    duration_min: s.duration_min,
                    price_text: s.price_text,
                    questions: s.questions,
                    sms_code: eff.sms_code,
                })
            })
            .collect();
        let mut out = FindSlotsOutput {
            empty_note: services.is_empty(),
            services,
            providers: vec![],
            any_provider: false,
            provider_label: site.provider_label(),
            // Empty: the page asks in its own words.
            provider_question: match site.provider_question() {
                q if q == PROVIDER_QUESTION
                    && base_lang_in(conn).await.is_ok_and(|l| l == Lang::Pt) =>
                {
                    String::new()
                }
                q => q,
            },
            days: vec![],
            slots: vec![],
            page: 0,
            more_before: false,
            more_after: false,
        };
        let Some(service_id) = input.service.as_deref() else {
            return Ok(out);
        };
        let Some(cx) = service_ctx_as(conn, service_id, staff).await? else {
            out.empty_note = true;
            return Ok(out);
        };
        out.providers = cx
            .providers
            .iter()
            .map(|(id, p, _)| ProviderCard {
                id: id.clone(),
                name: p.name.clone(),
                title: p.title.clone(),
                photo: p.photo.clone(),
            })
            .collect();
        out.any_provider = cx.any_allowed();
        out.empty_note = out.providers.is_empty();
        let which = match input.provider.as_deref() {
            None => return Ok(out),
            Some("any") => None,
            Some(id) => Some(id),
        };

        let today = engine::today_local(now, cx.tz);
        let horizon = if staff {
            STAFF_HORIZON_DAYS
        } else {
            cx.horizon_days(which)
        };
        let page_len = DAYS_SHOWN as u32;
        let last_page = horizon / page_len;
        let from_day = day
            .filter(|d| *d >= today)
            .map(|d| ((d - today).num_days() / i64::from(page_len)) as u32);
        let page = input.page.or(from_day).unwrap_or(0).min(last_page);
        // The offsets from today of the days listed; none when `first > last`.
        let offset = |d: NaiveDate| (d - today).num_days().max(0) as u32;
        let (page, first, last) = if from.is_none() && to.is_none() {
            (
                page,
                page * page_len,
                (page * page_len + page_len - 1).min(horizon),
            )
        } else {
            let first = from.map_or(0, offset);
            let last = match to {
                Some(to) if to < today => None,
                Some(to) => Some(offset(to)),
                None => Some(first + page_len - 1),
            };
            match last.map(|l| l.min(horizon)).filter(|l| first <= *l) {
                Some(last) => (first / page_len, first, last),
                None => (0, 1, 0),
            }
        };
        let after = |i: u32| today.checked_add_days(Days::new(i.into()));
        // The days shown, and the chosen one: what is taken is read for both
        // at once. A day outside the horizon has no start whatever is taken.
        let end = after(horizon).unwrap_or(today);
        let chosen = day.map(|d| d.clamp(today, end));
        let shown_from = after(first).unwrap_or(end);
        let shown_to = after(last).unwrap_or(end);
        let mut read = Calendars::load(conn, &cx, &cx.asked(which)).await?;
        read.read_taken(
            conn,
            now,
            chosen.map_or(shown_from, |d| d.min(shown_from)),
            chosen.map_or(shown_to, |d| d.max(shown_to)),
        )
        .await?;
        let mut any_free = false;
        for i in first..=last {
            let Some(d) = today.checked_add_days(Days::new(i.into())) else {
                break;
            };
            let starts = read.starts_on(&cx, which, now, d, false);
            let free = !starts.is_empty();
            any_free |= free;
            out.days.push(DayCard {
                date: d.format("%Y-%m-%d").to_string(),
                label: day_label(d),
                free,
            });
        }
        // Nothing free on this page: look through the rest of the horizon
        // before saying nothing can be booked.
        let shown = first..=last;
        let mut rest = (0..=horizon.min(MAX_SCAN_DAYS)).filter(|i| !shown.contains(i));
        // The rest of the horizon is read once, and only when it is needed.
        if !any_free {
            let last = after(horizon.min(MAX_SCAN_DAYS)).unwrap_or(end);
            read.read_taken(conn, now, today, chosen.map_or(last, |d| d.max(last)))
                .await?;
        }
        while !any_free {
            let Some(i) = rest.next() else { break };
            let Some(d) = today.checked_add_days(Days::new(i.into())) else {
                break;
            };
            any_free = !read.starts_on(&cx, which, now, d, false).is_empty();
        }
        out.empty_note = !any_free;
        out.page = page;
        out.more_before = first > 0 && first <= last;
        out.more_after = last < horizon && first <= last;
        if let Some(d) = day {
            out.slots = read
                .starts_on(&cx, which, now, d, false)
                .into_iter()
                .map(|(t, _)| SlotCard {
                    start: t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
                    label: persian_digits(&t.with_timezone(&cx.tz).format("%H:%M").to_string()),
                    token: slot_token(service_id, which, t),
                })
                .collect();
        }
        Ok(out)
    }
}
