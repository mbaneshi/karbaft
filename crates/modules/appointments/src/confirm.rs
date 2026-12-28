//! Turning a hold into a booking. [`finalize`] is shared by the SMS-off path
//! of `appointment.hold` and `appointment.confirm`, where the visitor types
//! the 6-digit code from the SMS. No code, name or mobile reaches events,
//! tracing or error text (K6).

use crate::messages;
use crate::occupancy::db_time;
use crate::switches::{Confirmation, Effective, Payment};
use crate::tracking::unused_tracking_code;
use chrono::{Datelike, NaiveDate};
use karb_core::sdk::FieldErrors;
use karb_core::sdk::jalali::{latin_digits, to_jalali};
use karb_core::sdk::{
    ActorKind, Audit, Autonomy, Command, CommandError, Ctx, Db, Lang, Tx, Value, anyhow,
    async_trait, base_lang_in, sqlx,
};
use rand::Rng;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Wrong codes allowed before the hold is burnt.
const MAX_ATTEMPTS: i64 = 5;

/// What [`finalize`] made of a booking.
#[derive(Debug)]
pub(crate) struct Finalized {
    /// `booked` or `pending_approval`.
    pub status: String,
    pub tracking_code: String,
    /// `{cancel_base}/b/cancel/{token}` when self-cancel is on: for the SMS
    /// only, never stored (the row keeps the token's hash).
    #[allow(dead_code)]
    pub cancel_url: Option<String>,
}

/// Where a booking's cancel link comes from.
pub(crate) enum CancelLink<'a> {
    /// No link.
    None,
    /// A fresh token under this site origin.
    New(&'a str),
    /// A moved booking keeps the patient's existing link (its token hash).
    Keep(String),
}

impl<'a> CancelLink<'a> {
    /// The hard gate (#211): the origin is trusted only from the server's
    /// own booking routes, which run as a visitor. A `/v1` caller is a
    /// signed-in human or agent and can never be a visitor, so whatever
    /// `cancel_base` it sends is ignored and no link is made.
    pub(crate) fn from_route(ctx: &Ctx, cancel_base: &'a str) -> CancelLink<'a> {
        let base = cancel_base.trim();
        let web = base.starts_with("https://") || base.starts_with("http://");
        if ctx.actor.kind == ActorKind::Visitor && web {
            CancelLink::New(base)
        } else {
            CancelLink::None
        }
    }
}

/// Lowercase hex of `bytes`.
pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Lowercase hex sha256 of `s`.
pub(crate) fn sha256_hex(s: &str) -> String {
    hex(&Sha256::digest(s.as_bytes()))
}

/// The occupancy hook's `slot.taken` backstop, as the visitor's answer.
pub(crate) fn hook_error(e: CommandError) -> CommandError {
    match e {
        CommandError::Other(ref err) if format!("{err:#}").contains("slot.taken") => {
            CommandError::Invalid(FieldErrors::root(
                "slot.taken",
                "this time was just taken".to_owned(),
            ))
        }
        e => e,
    }
}

fn other(e: impl Into<anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

/// Books the (held) booking `booking_id` in `tx`: the status its switch
/// snapshot gives, a fresh tracking code, the cancel-token hash when
/// self-cancel is on, no hold expiry and no hold code; then queues the
/// confirmation messages (the patient's only when `notify_patient`).
pub(crate) async fn finalize(
    tx: &mut Tx,
    ctx: &Ctx,
    booking_id: &str,
    cancel: CancelLink<'_>,
    notify_patient: bool,
) -> Result<Finalized, CommandError> {
    let row: Option<(String, i64)> =
        sqlx::query_as("SELECT data, version FROM appointments_booking WHERE id = ?")
            .bind(booking_id)
            .fetch_optional(tx.conn())
            .await
            .map_err(other)?;
    let (text, version) = row.ok_or(CommandError::EntityNotFound)?;
    let mut data: Value = serde_json::from_str(&text).map_err(other)?;
    let eff: Effective = serde_json::from_value(data["switches"].clone()).map_err(other)?;
    if eff.payment == Payment::BeforeConfirmation {
        return Err(CommandError::Invalid(FieldErrors::root(
            "payment.unsupported",
            "payment before confirmation is not supported yet".to_owned(),
        )));
    }
    let status = match eff.confirmation {
        Confirmation::StaffApproval => "pending_approval",
        Confirmation::Auto => "booked",
    };
    let day = data["local_date"]
        .as_str()
        .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
        .ok_or_else(|| other(anyhow::anyhow!("booking without local_date")))?;
    let portuguese = base_lang_in(tx.conn()).await.is_ok_and(|l| l == Lang::Pt);
    let year = if portuguese {
        day.year()
    } else {
        to_jalali(day.year(), day.month(), day.day()).0
    };
    let tracking_code = unused_tracking_code(tx.conn(), year).await?;

    let cancel_url = match cancel {
        CancelLink::New(base) if eff.self_cancel => {
            let mut token = [0u8; 32];
            rand::rng().fill_bytes(&mut token);
            let token = hex(&token);
            data["cancel_token_hash"] = Value::from(sha256_hex(&token));
            Some(format!("{}/b/cancel/{token}", base.trim_end_matches('/')))
        }
        CancelLink::Keep(hash) if eff.self_cancel => {
            data["cancel_token_hash"] = Value::from(hash);
            None
        }
        _ => {
            data["cancel_token_hash"] = Value::Null;
            None
        }
    };
    data["status"] = Value::from(status);
    data["tracking_code"] = Value::from(tracking_code.clone());
    data["hold_expires_at"] = Value::Null;
    tx.update(ctx, "booking", booking_id, data.clone(), version)
        .await
        .map_err(hook_error)?;
    sqlx::query("DELETE FROM appointments_hold_code WHERE booking_id = ?")
        .bind(booking_id)
        .execute(tx.conn())
        .await
        .map_err(other)?;
    messages::queue_booked(tx, ctx, &data, cancel_url.as_deref(), notify_patient).await?;
    Ok(Finalized {
        status: status.to_owned(),
        tracking_code,
        cancel_url,
    })
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ConfirmInput {
    /// The `booking` id `appointment.hold` returned.
    pub booking: String,
    /// The 6-digit code from the SMS (Persian or Latin digits).
    pub code: String,
    /// The site origin for the cancel link. Set by the server route from its
    /// config, never taken from the form.
    #[serde(default)]
    #[schemars(skip)]
    pub cancel_base: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Confirmed {
    /// `booked` or `pending_approval`.
    pub status: String,
    pub tracking_code: String,
}

pub struct Confirm {
    pub(crate) db: Db,
}

fn root(code: &str, msg: String) -> CommandError {
    CommandError::Invalid(FieldErrors::root(code, msg))
}

/// Equality that does not stop at the first differing byte.
fn ct_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut diff = a.len() ^ b.len();
    for i in 0..a.len().max(b.len()) {
        diff |= usize::from(a.get(i).copied().unwrap_or(0) ^ b.get(i).copied().unwrap_or(0));
    }
    diff == 0
}

/// Sets the held booking to `expired` and drops its code; the update hook
/// frees its cells.
async fn expire(
    tx: &mut Tx,
    ctx: &Ctx,
    id: &str,
    mut data: Value,
    version: i64,
) -> Result<(), CommandError> {
    data["status"] = Value::from("expired");
    tx.update(ctx, "booking", id, data, version).await?;
    sqlx::query("DELETE FROM appointments_hold_code WHERE booking_id = ?")
        .bind(id)
        .execute(tx.conn())
        .await
        .map_err(other)?;
    Ok(())
}

#[async_trait]
impl Command for Confirm {
    const NAME: &'static str = "appointment.confirm";
    const DESCRIPTION: &'static str = "Confirm a held booking with the 6-digit code sent by SMS: a right code books it, wrong codes count down, an expired hold releases the slot. Visitors only.";
    const PERMISSION: &'static str = "appointment:visit";
    const AUTONOMY: Autonomy = Autonomy::Never;
    const CALLERS: &'static [karb_core::sdk::Caller] = karb_core::sdk::Caller::WITH_VISITORS;
    type Input = ConfirmInput;
    type Output = Confirmed;

    async fn execute(&self, ctx: &Ctx, input: ConfirmInput) -> Result<Confirmed, CommandError> {
        let now = db_time(ctx.clock.now());
        let unknown = || root("hold.unknown", "no such hold".to_owned());
        let mut tx = self.db.write(Self::NAME).await?;
        let row: Option<(String, i64)> =
            sqlx::query_as("SELECT data, version FROM appointments_booking WHERE id = ?")
                .bind(input.booking.trim())
                .fetch_optional(tx.conn())
                .await
                .map_err(other)?;
        let (text, version) = row.ok_or_else(unknown)?;
        let data: Value = serde_json::from_str(&text).map_err(other)?;
        if data["status"].as_str() != Some("held") {
            return Err(unknown());
        }
        let id = input.booking.trim().to_owned();
        let code_row: Option<(String, i64)> = sqlx::query_as(
            "SELECT code_hash, attempts FROM appointments_hold_code WHERE booking_id = ?",
        )
        .bind(&id)
        .fetch_optional(tx.conn())
        .await
        .map_err(other)?;
        let (hash, attempts) = code_row.ok_or_else(unknown)?;

        let lapsed = data["hold_expires_at"]
            .as_str()
            .is_none_or(|t| t <= now.as_str());
        if lapsed {
            expire(&mut tx, ctx, &id, data, version).await?;
            tx.commit().await?;
            return Err(root("hold.expired", "this hold has expired".to_owned()));
        }

        let typed = latin_digits(&input.code);
        let typed = typed.trim();
        let wanted = sha256_hex(&format!("appointment-code\n{id}\n{typed}"));
        if !ct_eq(&wanted, &hash) {
            let attempts = attempts + 1;
            if attempts >= MAX_ATTEMPTS {
                expire(&mut tx, ctx, &id, data, version).await?;
                tx.commit().await?;
                return Err(root("code.burnt", "too many wrong codes".to_owned()));
            }
            sqlx::query("UPDATE appointments_hold_code SET attempts = ? WHERE booking_id = ?")
                .bind(attempts)
                .bind(&id)
                .execute(tx.conn())
                .await
                .map_err(other)?;
            tx.audit(
                ctx,
                Audit {
                    entity_type: "booking",
                    entity_id: &id,
                    event: "booking.code_missed",
                    changed: &["attempts"],
                },
            )
            .await?;
            tx.commit().await?;
            return Err(root(
                "code.wrong",
                format!("left={}", MAX_ATTEMPTS - attempts),
            ));
        }

        let f = finalize(
            &mut tx,
            ctx,
            &id,
            CancelLink::from_route(ctx, &input.cancel_base),
            true,
        )
        .await?;
        tx.commit().await?;
        Ok(Confirmed {
            status: f.status,
            tracking_code: f.tracking_code,
        })
    }
}
