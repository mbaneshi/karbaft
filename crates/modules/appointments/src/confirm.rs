//! Turning a hold into a booking. [`finalize`] is shared by the SMS-off path
//! of `appointment.hold` and (Task 8) `appointment.confirm`.

use crate::messages;
use crate::switches::{Confirmation, Effective, Payment};
use crate::tracking::unused_tracking_code;
use chrono::{Datelike, NaiveDate};
use karb_core::sdk::jalali::to_jalali;
use karb_core::sdk::{CommandError, Ctx, FieldErrors, Tx, Value, anyhow, sqlx};
use rand::Rng;
use sha2::{Digest, Sha256};

/// What [`finalize`] made of a booking.
#[derive(Debug)]
pub(crate) struct Finalized {
    /// `booked` or `pending_approval`.
    pub status: String,
    pub tracking_code: String,
    /// `{cancel_base}/b/cancel/{token}` when self-cancel is on: for the SMS
    /// only, never stored (the row keeps the token's hash). Read by the
    /// callers that report it (Task 8 onwards).
    #[allow(dead_code)]
    pub cancel_url: Option<String>,
}

/// Lowercase hex of `bytes`.
pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Lowercase hex sha256 of `s`.
pub(crate) fn sha256_hex(s: &str) -> String {
    hex(&Sha256::digest(s.as_bytes()))
}

fn other(e: impl Into<anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

/// Books the (held) booking `booking_id` in `tx`: the status its switch
/// snapshot gives, a fresh tracking code, the cancel-token hash when
/// self-cancel is on, no hold expiry and no hold code; then queues the
/// confirmation messages.
pub(crate) async fn finalize(
    tx: &mut Tx,
    ctx: &Ctx,
    booking_id: &str,
    cancel_base: &str,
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
    let (year, _, _) = to_jalali(day.year(), day.month(), day.day());
    let tracking_code = unused_tracking_code(tx.conn(), year).await?;

    let cancel_url = if eff.self_cancel {
        let mut token = [0u8; 32];
        rand::rng().fill_bytes(&mut token);
        let token = hex(&token);
        data["cancel_token_hash"] = Value::from(sha256_hex(&token));
        Some(format!(
            "{}/b/cancel/{token}",
            cancel_base.trim_end_matches('/')
        ))
    } else {
        data["cancel_token_hash"] = Value::Null;
        None
    };
    data["status"] = Value::from(status);
    data["tracking_code"] = Value::from(tracking_code.clone());
    data["hold_expires_at"] = Value::Null;
    tx.update(ctx, "booking", booking_id, data.clone(), version)
        .await?;
    sqlx::query("DELETE FROM appointments_hold_code WHERE booking_id = ?")
        .bind(booking_id)
        .execute(tx.conn())
        .await
        .map_err(other)?;
    messages::queue_booked(tx, ctx, &data, cancel_url.as_deref()).await?;
    Ok(Finalized {
        status: status.to_owned(),
        tracking_code,
        cancel_url,
    })
}
