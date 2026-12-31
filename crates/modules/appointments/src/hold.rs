//! `appointment.hold`: the first public write. A visitor reserves a free
//! slot for `hold_min` minutes while an SMS code goes out (the route sends
//! it), or, with the code switched off, books it outright. Everything the
//! token claims is re-checked in the write transaction; the occupancy grid
//! is the last line against a double booking. Name, mobile, answers and
//! code never reach the event log (K6).

use crate::browse::{SlotCheck, check_slot, load_units, parse_token};
use crate::confirm::{CancelLink, finalize, hook_error, sha256_hex};
use crate::engine::Span;
use crate::model::{Booking, Question};
use crate::occupancy::{OCCUPYING, cells, db_time, is_free};
use crate::switches::{Assignment, Effective, Payment, resolve};
use chrono::{DateTime, Duration, Utc};
use karb_core::sdk::jalali::latin_digits;
use karb_core::sdk::{
    ActorKind, Autonomy, Column, Command, CommandError, Ctx, Db, Entity, FieldErrors, Find, PHONE,
    SideTable, SqliteConnection, Tx, Value, anyhow, async_trait, json, sqlx,
};
use rand::RngExt;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The code a held booking waits for, as a hash, and the wrong ones typed.
pub(crate) fn codes() -> SideTable {
    SideTable::new("appointments_hold_code")
        .key("booking_id", Column::Id)
        .required("code_hash", Column::Hash)
        .required("attempts", Column::Number)
        .goes_with(Booking::TYPE)
}

/// The booking waits for no code any more.
pub(crate) async fn drop_code(tx: &mut Tx, booking: &str) -> Result<(), CommandError> {
    let its = Find::all().eq("booking_id", booking);
    tx.drop_rows(&codes(), &its).await?;
    Ok(())
}

/// The longest idempotency key accepted.
pub(crate) const MAX_KEY_LEN: usize = 100;
/// The longest answer to one question.
const MAX_ANSWER_LEN: usize = 500;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct HoldInput {
    /// A `token` from `appointment.find_slots`.
    pub token: String,
    pub name: String,
    pub mobile: String,
    /// `{question key: answer}` for the service's questions.
    #[serde(default)]
    pub answers: Value,
    /// A client-made key; a retry with the same key returns the same booking.
    #[serde(default)]
    pub idempotency_key: Option<String>,
    /// The site origin for the cancel link. Set by the server route from its
    /// config, never taken from the form; ignored unless the caller is a
    /// visitor (the booking routes), so a `/v1` caller cannot set it.
    #[serde(default)]
    #[schemars(skip)]
    pub cancel_base: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Held {
    pub booking: String,
    /// `held`, or `booked` / `pending_approval` when the SMS code is off.
    pub status: String,
    /// The 6-digit code for the route to send by SMS; `held` only.
    pub code: Option<String>,
    pub expires_at: Option<String>,
    pub tracking_code: Option<String>,
}

pub struct Hold {
    pub(crate) db: Db,
}

pub(crate) fn root(code: &str, msg: &str) -> CommandError {
    CommandError::Invalid(FieldErrors::root(code, msg.to_owned()))
}

pub(crate) fn slot_invalid() -> CommandError {
    root("slot.invalid", "this time cannot be booked")
}

pub(crate) fn slot_taken() -> CommandError {
    root("slot.taken", "this time was just taken")
}

pub(crate) fn field(pointer: &str, code: &str, msg: &str) -> CommandError {
    let mut e = FieldErrors::default();
    e.insert(pointer.to_owned(), code.to_owned(), msg.to_owned());
    CommandError::Invalid(e)
}

pub(crate) fn other(e: impl Into<anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

/// The answers kept: string answers to the service's own questions,
/// trimmed; a required question left blank is a field error.
pub(crate) fn clean_answers(
    questions: &[Question],
    answers: &Value,
) -> Result<Value, CommandError> {
    let given = match answers {
        Value::Null => None,
        Value::Object(m) => Some(m),
        _ => return Err(field("/data/answers", "type", "answers must be an object")),
    };
    let mut out = serde_json::Map::new();
    for q in questions {
        let a = given
            .and_then(|m| m.get(&q.key))
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("");
        if a.is_empty() {
            if q.required {
                return Err(field(
                    &format!("/data/answers/{}", q.key),
                    "required",
                    "this question needs an answer",
                ));
            }
            continue;
        }
        if a.chars().count() > MAX_ANSWER_LEN {
            return Err(field(
                &format!("/data/answers/{}", q.key),
                "maxLength",
                "answer too long",
            ));
        }
        out.insert(q.key.clone(), Value::from(a));
    }
    Ok(Value::Object(out))
}

/// One provider who can take the slot now, with what the booking needs.
pub(crate) struct Choice {
    pub provider: String,
    pub eff: Effective,
    pub end: DateTime<Utc>,
    pub units: Vec<String>,
}

/// The providers among `check.providers` whose calendars (and the units
/// the service needs) are free for `start`, in input order.
pub(crate) async fn free_choices(
    conn: &mut SqliteConnection,
    check: &SlotCheck,
    start: DateTime<Utc>,
    now: DateTime<Utc>,
) -> Result<Vec<Choice>, CommandError> {
    let cx = &check.cx;
    let units = if cx.requirements.is_empty() {
        None
    } else {
        Some(load_units(conn, cx, now, check.day).await?)
    };
    let mut out = Vec::new();
    for pid in &check.providers {
        let Some((_, p, dur)) = cx.providers.iter().find(|(id, _, _)| id == pid) else {
            continue;
        };
        let eff = cx.effective(p, *dur);
        let end = start + Duration::minutes((*dur).into());
        let (before, after) = (eff.buffer_before_min, eff.buffer_after_min);
        let picked = match &units {
            None => Vec::new(),
            Some(u) => {
                let window = Span {
                    start: start - Duration::minutes(before.into()),
                    end: end + Duration::minutes(after.into()),
                };
                match u.pick(window) {
                    Some(v) => v,
                    None => continue,
                }
            }
        };
        let grid = cells(start, end, before, after);
        if grid.is_empty() {
            return Err(slot_invalid());
        }
        let mut cals = vec![pid.clone()];
        cals.extend(picked.iter().cloned());
        if !is_free(conn, &cals, &grid, now).await.map_err(other)? {
            continue;
        }
        out.push(Choice {
            provider: pid.clone(),
            eff,
            end,
            units: picked,
        });
    }
    Ok(out)
}

/// Occupying bookings of `provider` on `local_date` (lapsed holds aside).
pub(crate) async fn booked_that_day(
    conn: &mut SqliteConnection,
    provider: &str,
    local_date: &str,
    now: &str,
) -> Result<i64, CommandError> {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM appointments_booking
         WHERE json_extract(data, '$.provider') = ?1
           AND json_extract(data, '$.local_date') = ?2
           AND json_extract(data, '$.status') IN (SELECT value FROM json_each(?3))
           AND NOT (json_extract(data, '$.status') = 'held'
                    AND json_extract(data, '$.hold_expires_at') <= ?4)",
    )
    .bind(provider)
    .bind(local_date)
    .bind(Value::from(OCCUPYING.to_vec()).to_string())
    .bind(now)
    .fetch_one(&mut *conn)
    .await
    .map_err(other)
}

/// Future occupying bookings of `mobile` (lapsed holds aside).
async fn future_of_mobile(
    conn: &mut SqliteConnection,
    mobile: &str,
    now: &str,
) -> Result<i64, CommandError> {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM appointments_booking
         WHERE json_extract(data, '$.mobile') = ?1
           AND json_extract(data, '$.start_at') > ?2
           AND json_extract(data, '$.status') IN (SELECT value FROM json_each(?3))
           AND NOT (json_extract(data, '$.status') = 'held'
                    AND json_extract(data, '$.hold_expires_at') <= ?2)",
    )
    .bind(mobile)
    .bind(now)
    .bind(Value::from(OCCUPYING.to_vec()).to_string())
    .fetch_one(&mut *conn)
    .await
    .map_err(other)
}

/// Sets every `held` booking of `mobile` to `expired` (one live hold per
/// mobile) and drops its code; the update hook frees its cells.
async fn expire_holds_of(tx: &mut Tx, ctx: &Ctx, mobile: &str) -> Result<(), CommandError> {
    let rows: Vec<(String, String, i64)> = sqlx::query_as(
        "SELECT id, data, version FROM appointments_booking
         WHERE json_extract(data, '$.mobile') = ?
           AND json_extract(data, '$.status') = 'held'",
    )
    .bind(mobile)
    .fetch_all(tx.conn())
    .await
    .map_err(other)?;
    for (id, text, version) in rows {
        let mut data: Value = serde_json::from_str(&text).map_err(other)?;
        data["status"] = Value::from("expired");
        tx.update(ctx, "booking", &id, data, version).await?;
        drop_code(tx, &id).await?;
    }
    Ok(())
}

/// The answer for a retry: the booking an earlier call made with `key`, if
/// any. Another mobile's key is refused rather than revealed.
async fn replay(
    conn: &mut SqliteConnection,
    key: &str,
    mobile: &str,
    now: &str,
) -> Result<Option<Held>, CommandError> {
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
    if data["mobile"].as_str() != Some(mobile) {
        return Err(root(
            "idempotency.conflict",
            "this key belongs to another booking",
        ));
    }
    let s = |k: &str| {
        data[k]
            .as_str()
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
    };
    let mut status = s("status").unwrap_or_default();
    // A hold past its expiry is as good as expired, swept or not.
    if status == "held" && s("hold_expires_at").is_none_or(|t| t.as_str() <= now) {
        status = "expired".to_owned();
    }
    Ok(Some(Held {
        booking: id,
        expires_at: if status == "held" {
            s("hold_expires_at")
        } else {
            None
        },
        status,
        code: None,
        tracking_code: s("tracking_code"),
    }))
}

#[async_trait]
impl Command for Hold {
    const NAME: &'static str = "appointment.hold";
    const DESCRIPTION: &'static str = "Reserve a free slot (a find_slots token) for a patient's name and mobile: held for minutes pending an SMS code, or booked outright when the code is switched off. Visitors only.";
    const PERMISSION: &'static str = "appointment:visit";
    const AUTONOMY: Autonomy = Autonomy::Never;
    const CALLERS: &'static [karb_core::sdk::Caller] = karb_core::sdk::Caller::WITH_VISITORS;
    type Input = HoldInput;
    type Output = Held;

    async fn execute(&self, ctx: &Ctx, input: HoldInput) -> Result<Held, CommandError> {
        let now = ctx.clock.now();
        let now_db = db_time(now);
        let mobile = self
            .db
            .read()
            .await?
            .site()
            .await?
            .mobile(&latin_digits(&input.mobile))?
            .ok_or_else(|| {
                field(
                    "/data/mobile",
                    PHONE,
                    "not a mobile number this site accepts",
                )
            })?;
        let key = input
            .idempotency_key
            .as_deref()
            .map(str::trim)
            .filter(|k| !k.is_empty())
            .map(str::to_owned);
        if key.as_ref().is_some_and(|k| k.len() > MAX_KEY_LEN) {
            return Err(root("invalid", "idempotency_key too long"));
        }
        let (service_id, provider, start) =
            parse_token(input.token.trim()).ok_or_else(slot_invalid)?;

        let mut tx = self.db.write(Self::NAME).await?;
        if let Some(k) = &key
            && let Some(held) = replay(tx.conn(), k, &mobile, &now_db).await?
        {
            return Ok(held);
        }

        // 1. The token against the current setup and switches.
        let check = check_slot(
            tx.conn(),
            &service_id,
            provider.as_deref(),
            start,
            now,
            false,
        )
        .await?
        .ok_or_else(slot_invalid)?;
        let answers = clean_answers(&check.cx.service.questions, &input.answers)?;
        let service_eff = resolve(
            &check.cx.site,
            &check.cx.service.switches,
            None,
            check.cx.service.duration_min,
        );

        // A code that could never be confirmed is never sent.
        if service_eff.payment == Payment::BeforeConfirmation {
            return Err(root(
                "payment.unsupported",
                "payment before confirmation is not supported yet",
            ));
        }

        // 3. One live hold per mobile: this one replaces any other.
        expire_holds_of(&mut tx, ctx, &mobile).await?;

        // 4. The per-mobile cap on future bookings.
        let cap = if service_eff.sms_code {
            service_eff.max_future_with_code
        } else {
            service_eff.max_future_without_code
        };
        if future_of_mobile(tx.conn(), &mobile, &now_db).await? >= i64::from(cap) {
            return Err(root(
                "limit.mobile",
                "this mobile has too many upcoming bookings",
            ));
        }

        // 5–6. Who is free now; "any" picks by the assignment switch.
        let local_date = check.day.format("%Y-%m-%d").to_string();
        let mut free = free_choices(tx.conn(), &check, start, now).await?;
        if free.is_empty() {
            return Err(slot_taken());
        }
        let pick = if provider.is_none() && service_eff.assignment == Assignment::LeastBookedToday {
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

        // 7. The booking; its hook claims the cells.
        let source = match ctx.actor.kind {
            ActorKind::Visitor => "web",
            ActorKind::Agent => "agent",
            ActorKind::Human | ActorKind::System => "staff",
        };
        let expires_at = db_time(now + Duration::minutes(choice.eff.hold_min.into()));
        let location_mode = choice
            .eff
            .location_modes
            .first()
            .map(|m| serde_json::to_value(m).map_err(other))
            .transpose()?
            .unwrap_or_else(|| Value::from("in_person"));
        let data = json!({
            "service": service_id,
            "provider": choice.provider,
            "location": check.cx.service.location,
            "location_mode": location_mode,
            "start_at": db_time(start),
            "end_at": db_time(choice.end),
            "local_date": local_date,
            "status": "held",
            "name": input.name.trim(),
            "mobile": mobile,
            "answers": answers,
            "source": source,
            "idempotency_key": key,
            "hold_expires_at": expires_at,
            "unit_ids": choice.units,
            "switches": serde_json::to_value(&choice.eff).map_err(other)?,
        });
        let (booking, _) = tx.create(ctx, "booking", data).await.map_err(hook_error)?;

        let held = if service_eff.sms_code {
            // 8. Held, pending the code.
            let code = format!("{:06}", rand::rng().random_range(0..1_000_000u32));
            let hash = sha256_hex(&format!("appointment-code\n{booking}\n{code}"));
            let first = [("code_hash", hash.into()), ("attempts", 0.into())];
            if !tx.add_row(&codes(), &booking, &first).await? {
                return Err(other(anyhow::anyhow!("a new hold has a code already")));
            }
            Held {
                booking,
                status: "held".to_owned(),
                code: Some(code),
                expires_at: Some(expires_at),
                tracking_code: None,
            }
        } else {
            // 9. No code: booked in the same transaction.
            let f = finalize(
                &mut tx,
                ctx,
                &booking,
                CancelLink::from_route(ctx, &input.cancel_base),
                true,
            )
            .await?;
            Held {
                booking,
                status: f.status,
                code: None,
                expires_at: None,
                tracking_code: Some(f.tracking_code),
            }
        };
        tx.commit().await?;
        Ok(held)
    }
}
