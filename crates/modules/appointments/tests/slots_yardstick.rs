//! The free starts read once per kind answer exactly as the reading did that
//! asked again for every doctor and day. That older way is kept below, word for
//! word, as the yardstick; it is not in the program. Made-up clinics, a fixed
//! seed.
#![allow(dead_code, clippy::too_many_arguments)]

use chrono::{DateTime, Days, Duration, NaiveDate, NaiveTime, Utc};
use chrono_tz::Tz;
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, CommandError, Value, json, sqlx};
use karb_module_appointments::Appointments;
use karb_module_appointments::browse::slot_token;
use karb_module_appointments::engine::{self, OverrideIn, RuleIn, Span, Want};
use karb_module_appointments::model::{
    AvailabilityOverride, AvailabilityRule, OverrideKind, Provider, ProviderService, ResourceUnit,
    Service, ServiceRequirement,
};
use karb_module_appointments::occupancy::db_time;
use karb_module_appointments::switches::{BookingSettings, Effective, resolve};
use serde::de::DeserializeOwned;
use sqlx::SqliteConnection;

const STAFF_HORIZON_DAYS: u32 = 3650;
const MAX_SCAN_DAYS: u32 = 366;
const DAYS_SHOWN: u64 = 14;

fn other(e: sqlx::Error) -> CommandError {
    panic!("{e}")
}

async fn location_tz(conn: &mut SqliteConnection, location: &str) -> Tz {
    let data: String = sqlx::query_scalar("SELECT data FROM appointments_location WHERE id = ?")
        .bind(location)
        .fetch_one(&mut *conn)
        .await
        .unwrap();
    let data: Value = serde_json::from_str(&data).unwrap();
    data["timezone"].as_str().unwrap().parse().unwrap()
}

// --------------------------------------------------------- the older way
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
    row.map(|(d,)| serde_json::from_str(&d).map_err(|e| -> CommandError { panic!("{e}") }))
        .transpose()
}

/// Every row of a table (oldest first), typed, with ids.
async fn load_all<T: DeserializeOwned>(
    conn: &mut SqliteConnection,
    table: &str,
    filter: &str,
    bind: Option<&str>,
) -> Result<Vec<(String, T)>, CommandError> {
    let sql = format!("SELECT id, data FROM {table} {filter} ORDER BY created_at, id");
    let mut q = sqlx::query_as::<_, (String, String)>(sqlx::AssertSqlSafe(sql));
    if let Some(b) = bind {
        q = q.bind(b.to_owned());
    }
    let rows = q.fetch_all(&mut *conn).await.map_err(other)?;
    rows.into_iter()
        .map(|(id, d)| {
            serde_json::from_str(&d)
                .map(|v| (id, v))
                .map_err(|e| -> CommandError { panic!("{e}") })
        })
        .collect()
}

async fn settings(conn: &mut SqliteConnection) -> Result<BookingSettings, CommandError> {
    let row: Option<(String,)> =
        sqlx::query_as("SELECT data FROM appointments_booking_settings LIMIT 1")
            .fetch_optional(&mut *conn)
            .await
            .map_err(other)?;
    match row {
        Some((d,)) => serde_json::from_str(&d).map_err(|e| -> CommandError { panic!("{e}") }),
        None => Ok(BookingSettings::default()),
    }
}

fn time(s: &str) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(s, "%H:%M").ok()
}

fn date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
}

/// The non-expired occupied cells of one calendar around `day`, merged into
/// spans. They already include other bookings' buffer cells.
async fn busy(
    conn: &mut SqliteConnection,
    calendar: &str,
    now: DateTime<Utc>,
    day: NaiveDate,
) -> Result<Vec<Span>, CommandError> {
    let mid = day.and_time(NaiveTime::MIN).and_utc();
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT cell_start FROM appointments_occupancy
         WHERE calendar_id = ? AND cell_start >= ? AND cell_start < ?
           AND (expires_at IS NULL OR expires_at > ?)
         ORDER BY cell_start",
    )
    .bind(calendar)
    .bind(db_time(mid - Duration::days(1)))
    .bind(db_time(mid + Duration::days(2)))
    .bind(db_time(now))
    .fetch_all(&mut *conn)
    .await
    .map_err(other)?;
    let mut out: Vec<Span> = Vec::new();
    for (c,) in rows {
        let Ok(t) = DateTime::parse_from_rfc3339(&c) else {
            continue;
        };
        let start = t.with_timezone(&Utc);
        let end = start + Duration::minutes(5);
        match out.last_mut() {
            Some(l) if start <= l.end => l.end = l.end.max(end),
            _ => out.push(Span { start, end }),
        }
    }
    Ok(out)
}

/// Everything about one service that the engine needs, loaded once.
struct ServiceCtx {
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
async fn service_ctx_as(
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
    let mut providers = Vec::new();
    for (_, link) in links {
        let Some(p) = load::<Provider>(conn, "appointments_provider", &link.provider).await? else {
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
    fn effective(&self, p: &Provider, duration: u32) -> Effective {
        resolve(
            &self.site,
            &self.service.switches,
            Some(&p.switches),
            duration,
        )
    }

    /// The furthest bookable day offset for one provider or, for `None`,
    /// for any of them.
    fn horizon_days(&self, provider: Option<&str>) -> u32 {
        self.providers
            .iter()
            .filter(|(id, _, _)| provider.is_none_or(|p| p == id))
            .map(|(_, p, d)| self.effective(p, *d).horizon_days)
            .max()
            .unwrap_or(0)
    }

    /// Whether "any provider" is offered for this service.
    fn any_allowed(&self) -> bool {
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

/// The free start times of one provider on one local day. With
/// `ignore_busy`, what is already booked is left out: the starts the setup
/// and switches allow at all.
#[allow(clippy::too_many_arguments)]
async fn provider_starts(
    conn: &mut SqliteConnection,
    cx: &ServiceCtx,
    provider_id: &str,
    provider: &Provider,
    duration: u32,
    now: DateTime<Utc>,
    day: NaiveDate,
    ignore_busy: bool,
) -> Result<Vec<DateTime<Utc>>, CommandError> {
    let eff = cx.effective(provider, duration);
    let open = calendar_open(conn, cx, Cal::Provider(provider_id), &eff_closed(&eff), day).await?;
    if open.is_empty() {
        return Ok(Vec::new());
    }
    let busy = if ignore_busy {
        Vec::new()
    } else {
        busy(conn, provider_id, now, day).await?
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
        return Ok(starts);
    }
    let reqs = load_units(conn, cx, now, day).await?;
    let (before, after) = (
        Duration::minutes(eff.buffer_before_min.into()),
        Duration::minutes(eff.buffer_after_min.into()),
    );
    let dur = Duration::minutes(duration.into());
    Ok(starts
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
        .collect())
}

enum Cal<'a> {
    Provider(&'a str),
    Unit(&'a str),
}

/// Open spans of one calendar on `day`: its own rules, its own overrides and
/// the whole-location overrides.
async fn calendar_open(
    conn: &mut SqliteConnection,
    cx: &ServiceCtx,
    cal: Cal<'_>,
    closed: &[chrono::Weekday],
    day: NaiveDate,
) -> Result<Vec<Span>, CommandError> {
    let (field, id) = match cal {
        Cal::Provider(i) => ("provider", i),
        Cal::Unit(i) => ("unit", i),
    };
    let filter = format!("WHERE json_extract(data, '$.{field}') = ?");
    let rules: Vec<RuleIn> =
        load_all::<AvailabilityRule>(conn, "appointments_availability_rule", &filter, Some(id))
            .await?
            .into_iter()
            .filter_map(|(_, r)| {
                Some(RuleIn {
                    weekday: r.weekday.to_chrono(),
                    start: time(&r.start)?,
                    end: time(&r.end)?,
                    valid_from: r.valid_from.as_deref().and_then(date),
                    valid_until: r.valid_until.as_deref().and_then(date),
                })
            })
            .collect();
    let overrides: Vec<OverrideIn> = load_all::<AvailabilityOverride>(
        conn,
        "appointments_availability_override",
        "WHERE json_extract(data, '$.location') = ?",
        Some(&cx.service.location),
    )
    .await?
    .into_iter()
    .filter(|(_, o)| {
        let whole = o.provider.is_none() && o.unit.is_none();
        let mine = match cal {
            Cal::Provider(i) => o.provider.as_deref() == Some(i),
            Cal::Unit(i) => o.unit.as_deref() == Some(i),
        };
        whole || mine
    })
    .filter_map(|(_, o)| {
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
    Ok(engine::open_spans(&rules, &overrides, closed, cx.tz, day))
}

struct UnitCal {
    id: String,
    open: Vec<Span>,
    busy: Vec<Span>,
}

/// The units each requirement of a service needs, with their calendars for
/// one day.
struct Units {
    pools: Vec<(u32, Vec<UnitCal>)>,
}

impl Units {
    /// The concrete unit ids that serve `window` (first free ones, pool by
    /// pool), or `None` when some requirement cannot be met. Task 7's hold
    /// books these.
    fn pick(&self, window: Span) -> Option<Vec<String>> {
        self.pick_with(window, false)
    }

    /// [`Units::pick`]; with `ignore_busy`, only opening hours count.
    fn pick_with(&self, window: Span, ignore_busy: bool) -> Option<Vec<String>> {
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
async fn load_units(
    conn: &mut SqliteConnection,
    cx: &ServiceCtx,
    now: DateTime<Utc>,
    day: NaiveDate,
) -> Result<Units, CommandError> {
    let closed = eff_closed(&resolve(
        &cx.site,
        &cx.service.switches,
        None,
        cx.service.duration_min,
    ));
    let mut pools = Vec::new();
    for (pool, qty) in &cx.requirements {
        let units: Vec<(String, ResourceUnit)> = load_all(
            conn,
            "appointments_resource_unit",
            "WHERE json_extract(data, '$.pool') = ?",
            Some(pool),
        )
        .await?;
        let mut cals = Vec::new();
        for (id, _) in units.into_iter().filter(|(_, u)| u.active) {
            let open = calendar_open(conn, cx, Cal::Unit(&id), &closed, day).await?;
            let busy = busy(conn, &id, now, day).await?;
            cals.push(UnitCal { id, open, busy });
        }
        pools.push((*qty, cals));
    }
    Ok(Units { pools })
}

fn eff_closed(eff: &Effective) -> Vec<chrono::Weekday> {
    eff.closed_weekdays.iter().map(|w| w.to_chrono()).collect()
}

/// The free starts on `day` for one provider (`Some(id)`) or for whoever is
/// free (`None`, when the service allows it), each with the providers free
/// then, in time order. Task 7's hold re-check calls this for one start.
async fn starts_on(
    conn: &mut SqliteConnection,
    cx: &ServiceCtx,
    provider: Option<&str>,
    now: DateTime<Utc>,
    day: NaiveDate,
) -> Result<Vec<(DateTime<Utc>, Vec<String>)>, CommandError> {
    starts_on_with(conn, cx, provider, now, day, false).await
}

async fn starts_on_with(
    conn: &mut SqliteConnection,
    cx: &ServiceCtx,
    provider: Option<&str>,
    now: DateTime<Utc>,
    day: NaiveDate,
    ignore_busy: bool,
) -> Result<Vec<(DateTime<Utc>, Vec<String>)>, CommandError> {
    let mut per = Vec::new();
    match provider {
        Some(id) => {
            if let Some((_, p, dur)) = cx.providers.iter().find(|(pid, _, _)| pid == id) {
                per.push((
                    id.to_owned(),
                    provider_starts(conn, cx, id, p, *dur, now, day, ignore_busy).await?,
                ));
            }
        }
        None if cx.any_allowed() => {
            for (id, p, dur) in &cx.providers {
                per.push((
                    id.clone(),
                    provider_starts(conn, cx, id, p, *dur, now, day, ignore_busy).await?,
                ));
            }
        }
        None => {}
    }
    Ok(engine::merge_any(per))
}

/// What `appointment.find_slots` answered, the older way.
async fn older(
    conn: &mut SqliteConnection,
    service_id: &str,
    which: Option<&str>,
    day: Option<NaiveDate>,
    page: Option<u32>,
    staff: bool,
    now: DateTime<Utc>,
) -> Value {
    let Some(cx) = service_ctx_as(conn, service_id, staff).await.unwrap() else {
        return json!({"empty": true, "providers": [], "any": false, "page": 0,
                      "before": false, "after": false, "days": [], "slots": []});
    };
    let providers: Vec<String> = cx.providers.iter().map(|(id, _, _)| id.clone()).collect();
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
    let page = page.or(from_day).unwrap_or(0).min(last_page);
    let first = page * page_len;
    let mut any_free = false;
    let mut days = Vec::new();
    for i in first..(first + page_len).min(horizon + 1) {
        let Some(d) = today.checked_add_days(Days::new(i.into())) else {
            break;
        };
        let free = !starts_on(conn, &cx, which, now, d)
            .await
            .unwrap()
            .is_empty();
        any_free |= free;
        days.push(json!([d.format("%Y-%m-%d").to_string(), free]));
    }
    let shown = first..first + page_len;
    let mut rest = (0..=horizon.min(MAX_SCAN_DAYS)).filter(|i| !shown.contains(i));
    while !any_free {
        let Some(i) = rest.next() else { break };
        let Some(d) = today.checked_add_days(Days::new(i.into())) else {
            break;
        };
        any_free = !starts_on(conn, &cx, which, now, d)
            .await
            .unwrap()
            .is_empty();
    }
    let mut slots = Vec::new();
    if let Some(d) = day {
        for (t, _) in starts_on(conn, &cx, which, now, d).await.unwrap() {
            slots.push(json!([
                t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
                slot_token(service_id, which, t),
            ]));
        }
    }
    json!({"empty": !any_free, "providers": providers, "any": cx.any_allowed(), "page": page,
           "before": page > 0, "after": page < last_page && first + page_len <= horizon,
           "days": days, "slots": slots})
}

/// The same parts of what the command answers now.
fn newer(out: &Value) -> Value {
    let list = |k: &str, f: &dyn Fn(&Value) -> Value| -> Vec<Value> {
        out[k].as_array().unwrap().iter().map(f).collect()
    };
    json!({"empty": out["empty_note"], "providers": list("providers", &|p| p["id"].clone()),
           "any": out["any_provider"], "page": out["page"], "before": out["more_before"],
           "after": out["more_after"],
           "days": list("days", &|d| json!([d["date"], d["free"]])),
           "slots": list("slots", &|s| json!([s["start"], s["token"]]))})
}

/// A small fixed-seed generator: the same clinics on every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
    fn one_in(&mut self, n: u64) -> bool {
        self.next(n) == 0
    }
    fn of<T: Copy>(&mut self, list: &[T]) -> T {
        list[self.next(list.len() as u64) as usize]
    }
}

fn hhmm(minutes: u64) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

const WEEK: [&str; 7] = ["sat", "sun", "mon", "tue", "wed", "thu", "fri"];

struct Made {
    svc: String,
    providers: Vec<String>,
    calendars: Vec<String>,
    /// The clock the clinic is asked at is near this instant.
    base: DateTime<Utc>,
}

fn maybe(d: &mut Value, rng: &mut Rng, key: &str, values: &[u64]) {
    if rng.one_in(3) {
        d[key] = json!(rng.of(values));
    }
}

async fn hours(s: &Site, rng: &mut Rng, field: &str, id: &str, base: NaiveDate) {
    for wd in WEEK {
        for range in 0..rng.of(&[0, 1, 1, 1, 2]) {
            // Some start just after midnight, where clocks change.
            let from = if rng.one_in(12) {
                rng.of(&[0, 60, 90])
            } else {
                [480, 900][range] + rng.next(24) * 5
            };
            let to = (from + 60 + rng.next(48) * 5).min(1435);
            let mut rule = json!({"weekday": wd, "start": hhmm(from), "end": hhmm(to)});
            rule[field] = json!(id);
            if rng.one_in(8) {
                let day = base + Duration::days(rng.next(20) as i64 - 5);
                let key = rng.of(&["valid_from", "valid_until"]);
                rule[key] = json!(day.to_string());
            }
            s.create("availability_rule", rule).await.unwrap();
        }
    }
}

async fn make(s: &Site, rng: &mut Rng, n: u32) -> Made {
    // Zones without and with summer time, at and away from the change.
    let (zone, base) = rng.of(&[
        ("Asia/Tehran", "2026-12-12T08:00:00Z"),
        ("Europe/Lisbon", "2027-03-24T09:00:00Z"),
        ("Europe/Lisbon", "2026-10-21T23:30:00Z"),
        ("America/Santiago", "2027-04-01T02:00:00Z"),
        ("America/Santiago", "2026-09-02T12:00:00Z"),
    ]);
    let base: DateTime<Utc> = base.parse().unwrap();
    let today = base.date_naive();
    let loc = s
        .create(
            "location",
            json!({"name": format!("L{n}"), "timezone": zone}),
        )
        .await
        .unwrap();
    let dur = rng.of(&[15u64, 30, 45, 60]);
    let mut svc = json!({"name": format!("S{n}"), "duration_min": dur, "location": loc,
                         "sms_code": false});
    maybe(&mut svc, rng, "buffer_before_min", &[5, 10]);
    maybe(&mut svc, rng, "buffer_after_min", &[5, 15]);
    maybe(&mut svc, rng, "start_step_min", &[10, 20, 30]);
    maybe(&mut svc, rng, "min_notice_min", &[0, 60, 1440, 4320]);
    // The end of the horizon falls inside the pages asked for.
    svc["horizon_days"] = json!(rng.of(&[1u64, 3, 9, 13, 14, 15, 20, 30, 45]));
    if rng.one_in(5) {
        svc["any_provider"] = json!(false);
    }
    let svc = s.create("service", svc).await.unwrap();

    let mut providers = Vec::new();
    for i in 0..rng.of(&[1, 2, 2, 2, 3]) {
        let mut p = json!({"name": format!("P{n}-{i}"), "location": loc});
        maybe(&mut p, rng, "buffer_before_min", &[0, 5]);
        maybe(&mut p, rng, "buffer_after_min", &[0, 10]);
        if rng.one_in(6) {
            p["closed_weekdays"] = json!([rng.of(&WEEK)]);
        }
        if rng.one_in(10) {
            p["online"] = json!(false);
        }
        if rng.one_in(12) {
            p["active"] = json!(false);
        }
        let p = s.create("provider", p).await.unwrap();
        let mut link = json!({"provider": p, "service": svc});
        maybe(&mut link, rng, "duration_override_min", &[20, 40]);
        s.create("provider_service", link).await.unwrap();
        hours(s, rng, "provider", &p, today).await;
        providers.push(p);
    }

    // Rooms and chairs, some shared by every doctor.
    let mut units = Vec::new();
    for q in 0..rng.of(&[0, 0, 1, 1, 2]) {
        let pool = s
            .create(
                "resource_pool",
                json!({"name": format!("R{n}-{q}"), "location": loc}),
            )
            .await
            .unwrap();
        let count = rng.of(&[1, 2, 3]);
        for u in 0..count {
            let mut unit = json!({"pool": pool, "label": format!("U{n}-{q}-{u}")});
            if rng.one_in(10) {
                unit["active"] = json!(false);
            }
            let unit = s.create("resource_unit", unit).await.unwrap();
            hours(s, rng, "unit", &unit, today).await;
            units.push(unit);
        }
        let quantity = if count > 1 && rng.one_in(4) { 2 } else { 1 };
        s.create(
            "service_requirement",
            json!({"service": svc, "pool": pool, "quantity": quantity}),
        )
        .await
        .unwrap();
    }

    // Absences and extra openings.
    for _ in 0..rng.next(7) {
        let from = today + Duration::days(rng.next(25) as i64 - 2);
        let until = from + Duration::days(rng.of(&[0, 0, 0, 1, 6]));
        let open = rng.one_in(4);
        let mut o = json!({"location": loc, "from": from.to_string(), "until": until.to_string(),
                           "kind": if open { "open" } else { "closed" }});
        if open || rng.one_in(2) {
            let start = if rng.one_in(8) {
                0
            } else {
                480 + rng.next(120) * 5
            };
            o["start"] = json!(hhmm(start));
            o["end"] = json!(hhmm((start + 30 + rng.next(60) * 5).min(1435)));
        }
        match rng.next(3) {
            0 => o["provider"] = json!(providers[rng.next(providers.len() as u64) as usize]),
            1 if !units.is_empty() => {
                o["unit"] = json!(units[rng.next(units.len() as u64) as usize])
            }
            _ => {}
        }
        s.create("availability_override", o).await.unwrap();
    }

    let mut calendars = providers.clone();
    calendars.extend(units);
    // Taken cells: kept, held until later, and holds that lapsed.
    let mut tx = s.pool().begin().await.unwrap();
    for calendar in &calendars {
        let crowd = rng.of(&[0, 10, 30, 200]);
        for _ in 0..crowd {
            let start =
                base - Duration::hours(30) + Duration::minutes(5 * rng.next(12 * 24 * 20) as i64);
            let expires = match rng.next(4) {
                0 => Some(db_time(base - Duration::minutes(rng.next(3000) as i64))),
                1 => Some(db_time(base + Duration::minutes(rng.next(3000) as i64))),
                _ => None,
            };
            for cell in 0..rng.of(&[1, 6, 12, 60]) {
                sqlx::query(
                    "INSERT OR IGNORE INTO appointments_occupancy
                     (calendar_id, cell_start, booking_id, kind, expires_at)
                     VALUES (?, ?, 'made-up', 'work', ?)",
                )
                .bind(calendar)
                .bind(db_time(start + Duration::minutes(5 * cell)))
                .bind(&expires)
                .execute(&mut *tx)
                .await
                .unwrap();
            }
        }
    }
    tx.commit().await.unwrap();
    Made {
        svc,
        providers,
        calendars,
        base,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_same_answers_as_reading_day_by_day() {
    let s = Site::new(vec![Box::new(Appointments)]).await;
    let visitor = Actor::visitor(vec!["appointment:visit".to_owned()]);
    let mut rng = Rng(0x6b61_7262_2026_1228);
    let (mut cases, mut with_slots, mut free_days, mut none_at_all) = (0, 0, 0, 0);
    let mut held = 0;
    for n in 0..60 {
        let made = make(&s, &mut rng, n).await;
        for _ in 0..40 {
            let now = made.base + Duration::minutes(rng.next(4 * 24 * 12) as i64 * 5);
            let today = now.date_naive();
            let day = (!rng.one_in(4)).then(|| {
                today + Duration::days(rng.of(&[-2, 0, 1, 1, 2, 3, 4, 5, 6, 8, 13, 14, 20, 400]))
            });
            let page = rng.one_in(5).then(|| rng.next(4) as u32);
            let staff = rng.one_in(12) && day.is_some();
            let which = match rng.next(3) {
                0 => None,
                _ => Some(made.providers[rng.next(made.providers.len() as u64) as usize].as_str()),
            };
            let mut input = json!({"service": made.svc, "provider": which.unwrap_or("any")});
            if let Some(d) = day {
                input["day"] = json!(d.to_string());
            }
            if let Some(p) = page {
                input["page"] = json!(p);
            }
            if staff {
                input["staff"] = json!(true);
            }
            let actor = if staff { s.owner() } else { &visitor };
            let out = s
                .run_at(actor, "appointment.find_slots", input.clone(), now)
                .await
                .unwrap();
            let mut conn = s.pool().acquire().await.unwrap();
            let want = older(&mut conn, &made.svc, which, day, page, staff, now).await;
            let got = newer(&out);
            assert_eq!(
                got, want,
                "clinic {n}, {input}, now {now}, {:?}",
                made.calendars
            );
            cases += 1;
            with_slots += usize::from(!got["slots"].as_array().unwrap().is_empty());
            free_days += got["days"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|d| d[1] == true)
                .count();
            none_at_all += usize::from(got["empty"] == true);
        }
        held += take(&s, &visitor, &mut rng, &made, n).await;
    }
    println!(
        "holds {held}, cases {cases}, with hours {with_slots}, free days {free_days}, nothing at all {none_at_all}"
    );
    // The clinics made reach every kind of answer.
    assert!(cases >= 2000 && with_slots > 250 && free_days > 3000 && none_at_all > 100);
    assert!(held > 60, "{held}");
}

/// Booking re-checks the start before it writes: it takes exactly the hours the
/// older way offers, until the last doctor or room of an hour is gone.
async fn take(s: &Site, visitor: &Actor, rng: &mut Rng, made: &Made, n: u32) -> u32 {
    let mut held = 0;
    let now = made.base;
    for k in 0..12 {
        let day = now.date_naive() + Duration::days(rng.next(8) as i64 + 1);
        let mut conn = s.pool().acquire().await.unwrap();
        let offered = older(&mut conn, &made.svc, None, Some(day), None, false, now).await;
        drop(conn);
        let slots = offered["slots"].as_array().unwrap();
        if slots.is_empty() {
            continue;
        }
        let slot = &slots[rng.next(slots.len() as u64) as usize];
        let (start, token) = (slot[0].clone(), slot[1].as_str().unwrap().to_owned());
        let hold = |token: String, who: u32| {
            let input = json!({"token": token, "name": "نمونه", "answers": {},
                               "mobile": format!("0912{:07}", n * 100 + who)});
            s.run_at(visitor, "appointment.hold", input, now)
        };
        // Off the grid: never taken.
        let off: DateTime<Utc> = start.as_str().unwrap().parse().unwrap();
        let off = slot_token(&made.svc, None, off + Duration::minutes(1));
        assert!(hold(off, k * 4).await.is_err(), "clinic {n}, {start}");
        for again in 1..4 {
            let mut conn = s.pool().acquire().await.unwrap();
            let offered = older(&mut conn, &made.svc, None, Some(day), None, false, now).await;
            drop(conn);
            let listed = offered["slots"]
                .as_array()
                .unwrap()
                .iter()
                .any(|x| x[0] == start);
            let out = hold(token.clone(), k * 4 + again).await;
            assert_eq!(out.is_ok(), listed, "clinic {n}, {start}: {out:?}");
            held += u32::from(listed);
            if !listed {
                break;
            }
        }
    }
    held
}
