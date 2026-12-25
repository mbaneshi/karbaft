//! The receptionist's commands: book for a patient who phoned, move a
//! booking, change its status, and read one day's schedule. They share the
//! visitor flow's slot re-check ([`check_slot`] with `staff`: the online
//! switches, notice and horizon do not apply) and its occupancy grid, so a
//! staff booking can never double-book either. An agent may only read the
//! day, and sees no patient name or full mobile (K6). Nothing personal
//! reaches events, tracing or error text.

use crate::browse::check_slot;
use crate::confirm::{CancelLink, Finalized, finalize, hook_error};
use crate::hold::{
    MAX_KEY_LEN, booked_that_day, clean_answers, field, free_choices, other, root, slot_invalid,
    slot_taken,
};
use crate::messages;
use crate::occupancy::db_time;
use crate::switches::Assignment;
use chrono::{DateTime, Duration, NaiveDate, Utc};
use chrono_tz::Tz;
use karb_core::sdk::jalali::{day_label, latin_digits, persian_digits};
use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Ctx, Db, PHONE, SqliteConnection, Tx, Value,
    async_trait, json, mobile_in, outbox, sqlx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Where a status may go next: spec §5.6, exactly.
pub fn allowed_next(from: &str) -> &'static [&'static str] {
    match from {
        "booked" => &["confirmed", "attended", "no_show", "cancelled"],
        "confirmed" => &["attended", "no_show", "cancelled"],
        "attended" => &["no_show"],
        "no_show" => &["attended"],
        "pending_approval" => &["booked", "cancelled"],
        _ => &[],
    }
}

/// Statuses a booking can be moved from.
const MOVABLE: &[&str] = &["booked", "confirmed", "pending_approval"];

fn source(ctx: &Ctx) -> &'static str {
    match ctx.actor.kind {
        ActorKind::Agent => "agent",
        _ => "staff",
    }
}

fn clean_key(key: &str) -> Result<String, CommandError> {
    let key = key.trim();
    if key.is_empty() {
        return Err(field(
            "/idempotency_key",
            "required",
            "an idempotency key is required",
        ));
    }
    if key.len() > MAX_KEY_LEN {
        return Err(root("invalid", "idempotency_key too long"));
    }
    Ok(key.to_owned())
}

fn parse_start(s: &str) -> Result<DateTime<Utc>, CommandError> {
    DateTime::parse_from_rfc3339(s.trim())
        .map(|t| t.with_timezone(&Utc))
        .map_err(|_| slot_invalid())
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Booked {
    pub booking: String,
    /// `booked` or `pending_approval`.
    pub status: String,
    pub tracking_code: String,
}

/// The booking an earlier call made with `key`, if any. A key that belongs
/// to another booking, or to a visitor's unconfirmed hold, is refused
/// rather than revealed: staff replays only return finished bookings.
async fn replay(
    conn: &mut SqliteConnection,
    key: &str,
    same: impl Fn(&Value) -> bool,
) -> Result<Option<Booked>, CommandError> {
    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT id, data FROM appointments_booking
         WHERE json_extract(data, '$.idempotency_key') = ?",
    )
    .bind(key)
    .fetch_optional(&mut *conn)
    .await
    .map_err(other)?;
    let Some((id, text)) = row else {
        return Ok(None);
    };
    let data: Value = serde_json::from_str(&text).map_err(other)?;
    if !same(&data) || data["status"].as_str() == Some("held") {
        return Err(root(
            "idempotency.conflict",
            "this key belongs to another booking",
        ));
    }
    let s = |k: &str| data[k].as_str().unwrap_or_default().to_owned();
    Ok(Some(Booked {
        booking: id,
        status: s("status"),
        tracking_code: s("tracking_code"),
    }))
}

struct Place<'a> {
    service: &'a str,
    provider: Option<&'a str>,
    start: DateTime<Utc>,
    name: &'a str,
    mobile: &'a str,
    /// Already cleaned.
    answers: Value,
    key: &'a str,
    rescheduled_from: Option<&'a str>,
    cancel: CancelLink<'a>,
    notify: bool,
}

/// Re-checks the slot as staff, picks who takes it, writes the booking and
/// finalizes it (no code). The occupancy hook is the last line against an
/// overlap.
async fn place(
    tx: &mut Tx,
    ctx: &Ctx,
    p: Place<'_>,
    questions_of: impl FnOnce(&crate::model::Service) -> Result<Option<Value>, CommandError>,
) -> Result<(String, Finalized), CommandError> {
    let now = ctx.clock.now();
    let now_db = db_time(now);
    let check = check_slot(tx.conn(), p.service, p.provider, p.start, now, true)
        .await?
        .ok_or_else(slot_invalid)?;
    let answers = questions_of(&check.cx.service)?.unwrap_or(p.answers);
    let eff = crate::switches::resolve(
        &check.cx.site,
        &check.cx.service.switches,
        None,
        check.cx.service.duration_min,
    );
    let local_date = check.day.format("%Y-%m-%d").to_string();
    let mut free = free_choices(tx.conn(), &check, p.start, now).await?;
    if free.is_empty() {
        return Err(slot_taken());
    }
    let pick = if p.provider.is_none() && eff.assignment == Assignment::LeastBookedToday {
        let mut best = (i64::MAX, 0);
        for (i, c) in free.iter().enumerate() {
            let n = booked_that_day(tx.conn(), &c.provider, &local_date, &now_db).await?;
            if n < best.0 {
                best = (n, i);
            }
        }
        best.1
    } else {
        0
    };
    let choice = free.swap_remove(pick);
    let location_mode = choice
        .eff
        .location_modes
        .first()
        .map(|m| serde_json::to_value(m).map_err(other))
        .transpose()?
        .unwrap_or_else(|| Value::from("in_person"));
    let data = json!({
        "service": p.service,
        "provider": choice.provider,
        "location": check.cx.service.location,
        "location_mode": location_mode,
        "start_at": db_time(p.start),
        "end_at": db_time(choice.end),
        "local_date": local_date,
        "status": "held",
        "name": p.name,
        "mobile": p.mobile,
        "answers": answers,
        "source": source(ctx),
        "idempotency_key": p.key,
        "hold_expires_at": db_time(now + Duration::minutes(choice.eff.hold_min.into())),
        "rescheduled_from": p.rescheduled_from,
        "unit_ids": choice.units,
        "switches": serde_json::to_value(&choice.eff).map_err(other)?,
    });
    let (id, _) = tx.create(ctx, "booking", data).await.map_err(hook_error)?;
    let f = finalize(tx, ctx, &id, p.cancel, p.notify).await?;
    Ok((id, f))
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct BookInput {
    pub service: String,
    /// Omit for "any provider".
    #[serde(default)]
    pub provider: Option<String>,
    /// The start, RFC 3339.
    pub start: String,
    pub name: String,
    pub mobile: String,
    /// `{question key: answer}` for the service's questions.
    #[serde(default)]
    pub answers: Value,
    /// A key made by the caller; a retry with it returns the same booking.
    pub idempotency_key: String,
    /// Whether the patient is told by SMS. A staff booking carries no
    /// cancel link: the site origin is trusted only from the booking routes,
    /// never from a `/v1` caller (hard gate, #211).
    #[serde(default)]
    pub notify: bool,
}

pub struct Book {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Book {
    const NAME: &'static str = "appointment.book";
    const DESCRIPTION: &'static str = "Book a patient into a free slot, as the receptionist: ignores the online switches, notice and horizon, never double-books, and books outright without an SMS code.";
    const PERMISSION: &'static str = "booking:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = BookInput;
    type Output = Booked;

    async fn execute(&self, ctx: &Ctx, input: BookInput) -> Result<Booked, CommandError> {
        let mobile = mobile_in(self.db.read().await?.conn(), &latin_digits(&input.mobile))
            .await?
            .ok_or_else(|| field("/mobile", PHONE, "not a mobile number this site accepts"))?;
        let name = input.name.trim();
        if name.is_empty() || name.chars().count() > 80 {
            return Err(field("/name", "length", "name must be 1 to 80 characters"));
        }
        let key = clean_key(&input.idempotency_key)?;
        let start = parse_start(&input.start)?;
        let mut tx = self.db.write(Self::NAME).await?;
        if let Some(b) = replay(tx.conn(), &key, |d| {
            d["mobile"].as_str() == Some(mobile.as_str())
        })
        .await?
        {
            return Ok(b);
        }
        let given = input.answers;
        let (id, f) = place(
            &mut tx,
            ctx,
            Place {
                service: input.service.trim(),
                provider: input.provider.as_deref().map(str::trim),
                start,
                name,
                mobile: &mobile,
                answers: Value::Null,
                key: &key,
                rescheduled_from: None,
                cancel: CancelLink::None,
                notify: input.notify,
            },
            |svc| {
                // The phone call may not cover every question: none is required.
                let qs: Vec<_> = svc
                    .questions
                    .iter()
                    .cloned()
                    .map(|mut q| {
                        q.required = false;
                        q
                    })
                    .collect();
                clean_answers(&qs, &given).map(Some)
            },
        )
        .await?;
        tx.commit().await?;
        Ok(Booked {
            booking: id,
            status: f.status,
            tracking_code: f.tracking_code,
        })
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RescheduleInput {
    pub booking: String,
    /// The new start, RFC 3339.
    pub start: String,
    /// Omit to stay with the same provider.
    #[serde(default)]
    pub provider: Option<String>,
    pub idempotency_key: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Rescheduled {
    /// The new booking.
    pub booking: String,
    pub status: String,
    pub tracking_code: String,
    /// The cancelled one.
    pub from: String,
}

pub struct Reschedule {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Reschedule {
    const NAME: &'static str = "appointment.reschedule";
    const DESCRIPTION: &'static str = "Move a booking to a new free slot: the old booking is cancelled and a new one made in the same step, so no time is ever double-booked or lost.";
    const PERMISSION: &'static str = "booking:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = RescheduleInput;
    type Output = Rescheduled;

    async fn execute(
        &self,
        ctx: &Ctx,
        input: RescheduleInput,
    ) -> Result<Rescheduled, CommandError> {
        let key = clean_key(&input.idempotency_key)?;
        let start = parse_start(&input.start)?;
        let old_id = input.booking.trim().to_owned();
        let mut tx = self.db.write(Self::NAME).await?;
        if let Some(b) = replay(tx.conn(), &key, |d| {
            d["rescheduled_from"].as_str() == Some(old_id.as_str())
        })
        .await?
        {
            return Ok(Rescheduled {
                booking: b.booking,
                status: b.status,
                tracking_code: b.tracking_code,
                from: old_id,
            });
        }
        let row: Option<(String, i64)> =
            sqlx::query_as("SELECT data, version FROM appointments_booking WHERE id = ?")
                .bind(&old_id)
                .fetch_optional(tx.conn())
                .await
                .map_err(other)?;
        let (text, version) = row.ok_or(CommandError::EntityNotFound)?;
        let mut old: Value = serde_json::from_str(&text).map_err(other)?;
        if !old["status"].as_str().is_some_and(|s| MOVABLE.contains(&s)) {
            return Err(root("status.transition", "this booking cannot be moved"));
        }
        let service = old["service"].as_str().unwrap_or_default().to_owned();
        let provider = input
            .provider
            .as_deref()
            .map(str::trim)
            .map(str::to_owned)
            .or_else(|| old["provider"].as_str().map(str::to_owned));
        let name = old["name"].as_str().unwrap_or_default().to_owned();
        let mobile = old["mobile"].as_str().unwrap_or_default().to_owned();
        let answers = old["answers"].clone();

        // The patient's cancel link moves with the booking.
        let link = old["cancel_token_hash"].as_str().map(str::to_owned);
        // The old cells free first, so a move into an overlapping time works.
        old["status"] = Value::from("cancelled");
        old["cancel_token_hash"] = Value::Null;
        tx.update(ctx, "booking", &old_id, old, version).await?;
        let (id, f) = place(
            &mut tx,
            ctx,
            Place {
                service: &service,
                provider: provider.as_deref(),
                start,
                name: &name,
                mobile: &mobile,
                answers,
                key: &key,
                rescheduled_from: Some(&old_id),
                cancel: link.map_or(CancelLink::None, CancelLink::Keep),
                notify: true,
            },
            |_| Ok(None),
        )
        .await?;
        tx.commit().await?;
        Ok(Rescheduled {
            booking: id,
            status: f.status,
            tracking_code: f.tracking_code,
            from: old_id,
        })
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetStatusInput {
    pub booking: String,
    /// `confirmed`, `attended`, `no_show`, `cancelled` or `booked`.
    pub status: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct StatusSet {
    pub booking: String,
    pub status: String,
}

pub struct SetStatus {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for SetStatus {
    const NAME: &'static str = "appointment.set_status";
    const DESCRIPTION: &'static str = "Change a booking's status along the allowed paths: booked to confirmed, attended, no_show or cancelled; attended and no_show swap; pending_approval to booked or cancelled. The patient is told by SMS of a cancellation, and of the approval of a booking made online.";
    const PERMISSION: &'static str = "booking:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = SetStatusInput;
    type Output = StatusSet;

    async fn execute(&self, ctx: &Ctx, input: SetStatusInput) -> Result<StatusSet, CommandError> {
        let id = input.booking.trim().to_owned();
        let to = input.status.trim().to_owned();
        let mut tx = self.db.write(Self::NAME).await?;
        let row: Option<(String, i64)> =
            sqlx::query_as("SELECT data, version FROM appointments_booking WHERE id = ?")
                .bind(&id)
                .fetch_optional(tx.conn())
                .await
                .map_err(other)?;
        let (text, version) = row.ok_or(CommandError::EntityNotFound)?;
        let mut data: Value = serde_json::from_str(&text).map_err(other)?;
        let from = data["status"].as_str().unwrap_or_default().to_owned();
        if !allowed_next(&from).contains(&to.as_str()) {
            return Err(root(
                "status.transition",
                "this status change is not allowed",
            ));
        }
        data["status"] = Value::from(to.as_str());
        let tell = from == "pending_approval"
            && to == "booked"
            && messages::waits_for_word(&data, ctx.clock.now());
        if tell {
            let queued = messages::queue_approved(&mut tx, ctx, &data).await?;
            if crate::due::is_eve(tx.conn(), &data, ctx.clock.now()).await {
                // This message stands for the evening's reminder.
                data["reminded_at"] = Value::from(db_time(ctx.clock.now()));
                data["reminder"] = messages::reminder_note(queued, true);
            }
        }
        tx.update(ctx, "booking", &id, data.clone(), version)
            .await
            .map_err(hook_error)?;
        if to == "cancelled" {
            messages::queue_cancelled(&mut tx, ctx, &data, false).await?;
        }
        tx.commit().await?;
        Ok(StatusSet {
            booking: id,
            status: to,
        })
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DayInput {
    /// `YYYY-MM-DD`, the local date. (Defaulted so that a visitor's empty
    /// input reaches the visitor check before the format check.)
    #[serde(default)]
    pub date: String,
    /// Only this location's providers.
    #[serde(default)]
    pub location: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct DayBooking {
    pub id: String,
    pub start_label: String,
    pub end_label: String,
    pub service: String,
    /// The service's id (the reschedule picker lists its times).
    pub service_id: String,
    pub status: String,
    /// «بیمار» for an agent.
    pub name: String,
    /// Last four digits only, for an agent.
    pub mobile: String,
    pub tracking_code: String,
    /// The statuses it may move to.
    pub allowed: Vec<String>,
    /// Whether `appointment.reschedule` can move it.
    pub movable: bool,
    /// What became of its reminder; absent before it was due, and on a
    /// booking reminded before this was kept.
    pub reminder: Option<ReminderLine>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ReminderLine {
    /// Where the message stands; absent when none was queued.
    pub message: Option<outbox::Progress>,
    /// `approval`: the approval message stood for it. `no_texts`: this site
    /// sends no text messages.
    pub reason: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct DayProvider {
    pub id: String,
    pub name: String,
    pub bookings: Vec<DayBooking>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct DayOut {
    pub date_label: String,
    pub providers: Vec<DayProvider>,
    /// The site's word for the one a booking is with (booking settings).
    pub provider_label: String,
}

pub struct Day {
    pub(crate) db: Db,
}

/// What an agent sees of a mobile: seven stars and the last four digits.
pub(crate) fn mask(mobile: &str) -> String {
    let tail: String = mobile
        .chars()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("*******{tail}")
}

fn local_hhmm(t: &str, tz: Tz) -> String {
    DateTime::parse_from_rfc3339(t)
        .map(|t| persian_digits(&t.with_timezone(&tz).format("%H:%M").to_string()))
        .unwrap_or_default()
}

#[async_trait]
impl Command for Day {
    const NAME: &'static str = "appointment.day";
    const DESCRIPTION: &'static str = "One day's schedule, grouped by provider, with each booking's status and the statuses it may move to. For an agent the patient's name and mobile are hidden.";
    const PERMISSION: &'static str = "booking:read";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    fn reads(&self) -> bool {
        true
    }
    type Input = DayInput;
    type Output = DayOut;

    async fn execute(&self, ctx: &Ctx, input: DayInput) -> Result<DayOut, CommandError> {
        // `Auto` lets a visitor through the autonomy gate; the schedule is
        // personal data, so it fails closed here whatever permissions it holds.
        if ctx.actor.kind == ActorKind::Visitor {
            return Err(CommandError::Forbidden {
                reason: "visitors may not read the schedule".to_owned(),
            });
        }
        let date = NaiveDate::parse_from_str(input.date.trim(), "%Y-%m-%d")
            .map_err(|_| field("/date", "format", "date must be YYYY-MM-DD"))?;
        let redact = ctx.actor.kind == ActorKind::Agent;
        let mut read = self.db.read().await?;
        let conn = read.conn();
        let provider_label = crate::browse::settings(conn).await?.provider_label();
        let location = input.location.as_deref().map(str::trim);
        let rows: Vec<(String, String)> = sqlx::query_as(
            "SELECT id, data FROM appointments_booking
             WHERE json_extract(data, '$.local_date') = ?1
               AND json_extract(data, '$.status') IN
                   ('booked','confirmed','attended','no_show','pending_approval','pending_payment')
               AND (?2 IS NULL OR json_extract(data, '$.location') = ?2)
             ORDER BY json_extract(data, '$.start_at'), id",
        )
        .bind(date.format("%Y-%m-%d").to_string())
        .bind(location)
        .fetch_all(&mut *conn)
        .await
        .map_err(other)?;
        let provs: Vec<(String, String)> =
            sqlx::query_as("SELECT id, data FROM appointments_provider ORDER BY id")
                .fetch_all(&mut *conn)
                .await
                .map_err(other)?;
        let svcs: HashMap<String, String> = sqlx::query_as::<_, (String, String)>(
            "SELECT id, json_extract(data, '$.name') FROM appointments_service",
        )
        .fetch_all(&mut *conn)
        .await
        .map_err(other)?
        .into_iter()
        .collect();
        let tzs: HashMap<String, Tz> = sqlx::query_as::<_, (String, String)>(
            "SELECT id, json_extract(data, '$.timezone') FROM appointments_location",
        )
        .fetch_all(&mut *conn)
        .await
        .map_err(other)?
        .into_iter()
        .filter_map(|(id, z)| z.parse::<Tz>().ok().map(|z| (id, z)))
        .collect();

        let rows: Vec<(String, Value)> = rows
            .into_iter()
            .map(|(id, text)| Ok((id, serde_json::from_str(&text).map_err(other)?)))
            .collect::<Result<_, CommandError>>()?;
        let sent: Vec<String> = rows
            .iter()
            .filter_map(|(_, d)| Some(d["reminder"]["outbox_id"].as_str()?.to_owned()))
            .collect();
        let mut stands = outbox::progress(conn, &sent).await.map_err(other)?;

        let mut by: HashMap<String, Vec<DayBooking>> = HashMap::new();
        for (id, d) in rows {
            let g = |k: &str| d[k].as_str().unwrap_or_default().to_owned();
            let tz = tzs
                .get(&g("location"))
                .copied()
                .unwrap_or(chrono_tz::Asia::Tehran);
            let status = g("status");
            let mobile = g("mobile");
            by.entry(g("provider")).or_default().push(DayBooking {
                id,
                start_label: local_hhmm(&g("start_at"), tz),
                end_label: local_hhmm(&g("end_at"), tz),
                service: svcs.get(&g("service")).cloned().unwrap_or_default(),
                service_id: g("service"),
                movable: MOVABLE.contains(&status.as_str()),
                reminder: d["reminder"].as_object().map(|r| ReminderLine {
                    message: r
                        .get("outbox_id")
                        .and_then(Value::as_str)
                        .and_then(|id| stands.remove(id)),
                    reason: r.get("reason").and_then(Value::as_str).map(str::to_owned),
                }),
                allowed: allowed_next(&status)
                    .iter()
                    .map(|s| (*s).to_owned())
                    .collect(),
                status,
                name: if redact {
                    "بیمار".to_owned()
                } else {
                    g("name")
                },
                mobile: if redact { mask(&mobile) } else { mobile },
                tracking_code: g("tracking_code"),
            });
        }
        let mut providers = Vec::new();
        for (id, text) in provs {
            let d: Value = serde_json::from_str(&text).map_err(other)?;
            let here = location.is_none_or(|l| d["location"].as_str() == Some(l));
            let active = d["active"].as_bool().unwrap_or(true);
            let bookings = by.remove(&id).unwrap_or_default();
            if bookings.is_empty() && !(active && here) {
                continue;
            }
            providers.push(DayProvider {
                name: d["name"].as_str().unwrap_or_default().to_owned(),
                id,
                bookings,
            });
        }
        providers.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
        Ok(DayOut {
            date_label: day_label(date),
            providers,
            provider_label,
        })
    }
}
