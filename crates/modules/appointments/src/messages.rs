//! Patient and owner messages: fixed Persian templates, queued through the
//! outbox in the caller's own transaction (a message exists only if the
//! change it announces committed). Commands never call a provider (K5).
//! Bodies live only in the outbox, never in events, tracing or errors (K6).

use crate::switches::{Effective, OwnerAlert};
use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Tz;
use karb_core::sdk::jalali::{day_label, persian_digits};
use karb_core::sdk::{
    CommandError, Ctx, SqliteConnection, Tx, Value, anyhow, notify, outbox, sqlx,
};

/// «نوبت شما ثبت شد: …» and, with a cancel URL, the link on its own line.
pub fn booked_sms(service: &str, day: &str, time: &str, code: &str, url: Option<&str>) -> String {
    let mut s = format!("نوبت شما ثبت شد: {service}، {day} ساعت {time}. کد پیگیری: {code}");
    if let Some(url) = url {
        s.push_str(&format!("\nلغو: {url}"));
    }
    s
}

pub fn pending_sms(code: &str) -> String {
    format!("درخواست نوبت شما ثبت شد و پس از تأیید مطب خبر می‌دهیم. کد پیگیری: {code}")
}

pub fn reminder_sms(service: &str, day: &str, time: &str, code: &str) -> String {
    format!("یادآوری: فردا {day} ساعت {time} نوبت {service} دارید. کد پیگیری: {code}")
}

pub fn rescheduled_sms(day: &str, time: &str, code: &str) -> String {
    format!("نوبت شما به {day} ساعت {time} منتقل شد. کد پیگیری: {code}")
}

pub fn cancelled_sms(code: &str) -> String {
    format!("نوبت {code} لغو شد.")
}

/// The owner's alert for a new booking: no patient name or mobile.
/// The owner's alert when few free times are left for the next `days` days.
pub fn low_slots_text(free: u32, days: u32) -> String {
    let (f, d) = (
        persian_digits(&free.to_string()),
        persian_digits(&days.to_string()),
    );
    format!("هشدار نوبت‌دهی: برای {d} روز آینده فقط {f} وقت خالی مانده است.")
}

pub fn owner_text(service: &str, day: &str, time: &str, provider: &str) -> String {
    format!("نوبت تازه: {service}، {day} ساعت {time}، {provider}")
}

/// The owner's alert when a patient cancels from the link.
pub fn owner_cancelled_text(service: &str, day: &str, time: &str, provider: &str) -> String {
    format!("نوبت لغو شد: {service}، {day} ساعت {time}، {provider}")
}

fn other(e: impl Into<anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

/// What the templates need of one booking, looked up in its transaction.
pub(crate) struct Facts {
    pub service: String,
    pub provider: String,
    pub day: String,
    pub time: String,
    pub code: String,
    pub mobile: String,
    pub eff: Option<Effective>,
}

/// The `name` of a service (`provider` false) or a provider.
async fn name_of(
    conn: &mut SqliteConnection,
    provider: bool,
    id: &str,
) -> Result<String, CommandError> {
    let sql = if provider {
        "SELECT json_extract(data, '$.name') FROM appointments_provider WHERE id = ?"
    } else {
        "SELECT json_extract(data, '$.name') FROM appointments_service WHERE id = ?"
    };
    let name: Option<Option<String>> = sqlx::query_scalar(sql)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(other)?;
    Ok(name.flatten().unwrap_or_default())
}

/// The booking's location timezone (Asia/Tehran when unknown).
pub(crate) async fn location_tz(conn: &mut SqliteConnection, location: &str) -> Tz {
    let data: Option<String> =
        sqlx::query_scalar("SELECT data FROM appointments_location WHERE id = ?")
            .bind(location)
            .fetch_optional(&mut *conn)
            .await
            .ok()
            .flatten();
    data.and_then(|d| serde_json::from_str::<Value>(&d).ok())
        .and_then(|v| v["timezone"].as_str().and_then(|t| t.parse::<Tz>().ok()))
        .unwrap_or(chrono_tz::Asia::Tehran)
}

pub(crate) async fn facts(conn: &mut SqliteConnection, b: &Value) -> Result<Facts, CommandError> {
    let s = |k: &str| b[k].as_str().unwrap_or_default().to_owned();
    let service = name_of(conn, false, &s("service")).await?;
    let provider = match b["provider"].as_str() {
        Some(p) => name_of(conn, true, p).await?,
        None => String::new(),
    };
    let tz = location_tz(conn, &s("location")).await;
    let day = NaiveDate::parse_from_str(&s("local_date"), "%Y-%m-%d")
        .map(day_label)
        .unwrap_or_default();
    let time = s("start_at")
        .parse::<DateTime<Utc>>()
        .map(|t| persian_digits(&t.with_timezone(&tz).format("%H:%M").to_string()))
        .unwrap_or_default();
    Ok(Facts {
        service,
        provider,
        day,
        time,
        code: s("tracking_code"),
        mobile: s("mobile"),
        eff: serde_json::from_value(b["switches"].clone()).ok(),
    })
}

async fn to_patient(tx: &mut Tx, ctx: &Ctx, f: &Facts, body: &str) -> Result<(), CommandError> {
    if f.mobile.is_empty() {
        return Ok(());
    }
    outbox::enqueue(tx.conn(), ctx, "sms", &f.mobile, body)
        .await
        .map_err(other)?;
    Ok(())
}

async fn to_owner(tx: &mut Tx, ctx: &Ctx, f: &Facts, text: &str) -> Result<(), CommandError> {
    let alert = f.eff.as_ref().map(|e| e.owner_alert).unwrap_or_default();
    let (bale, sms) = match alert {
        OwnerAlert::Bale => (true, false),
        OwnerAlert::Sms => (false, true),
        OwnerAlert::Both => (true, true),
        OwnerAlert::None => return Ok(()),
    };
    notify::owner_via(tx.conn(), ctx, text, bale, sms)
        .await
        .map_err(other)?;
    Ok(())
}

/// Queues the patient's SMS for a booking just made (booked, pending
/// approval, or moved here by a reschedule) when `notify_patient`, and the
/// owner alert (per the `owner_alert` snapshot) for a booking made online.
/// A booking the clinic itself made or moved alerts no one at the clinic.
pub(crate) async fn queue_booked(
    tx: &mut Tx,
    ctx: &Ctx,
    booking: &Value,
    cancel_url: Option<&str>,
    notify_patient: bool,
) -> Result<(), CommandError> {
    let f = facts(tx.conn(), booking).await?;
    if notify_patient {
        let body = if booking["status"] == "pending_approval" {
            pending_sms(&f.code)
        } else if booking["rescheduled_from"].is_string() {
            rescheduled_sms(&f.day, &f.time, &f.code)
        } else {
            booked_sms(&f.service, &f.day, &f.time, &f.code, cancel_url)
        };
        to_patient(tx, ctx, &f, &body).await?;
    }
    if booking["source"] == "web" {
        let text = owner_text(&f.service, &f.day, &f.time, &f.provider);
        to_owner(tx, ctx, &f, &text).await?;
    }
    Ok(())
}

/// Queues the cancellation notice to the patient and, when the patient
/// cancelled it themselves, the owner alert.
pub(crate) async fn queue_cancelled(
    tx: &mut Tx,
    ctx: &Ctx,
    booking: &Value,
    alert_owner: bool,
) -> Result<(), CommandError> {
    let f = facts(tx.conn(), booking).await?;
    to_patient(tx, ctx, &f, &cancelled_sms(&f.code)).await?;
    if alert_owner {
        let text = owner_cancelled_text(&f.service, &f.day, &f.time, &f.provider);
        to_owner(tx, ctx, &f, &text).await?;
    }
    Ok(())
}

/// Whether the patient was told "you hear from us once it is approved" and
/// the visit is still ahead: a booking made online, or one moved here. One the
/// clinic made itself speaks only through its own `notify`.
pub(crate) fn waits_for_word(booking: &Value, now: DateTime<Utc>) -> bool {
    (booking["source"] == "web" || booking["rescheduled_from"].is_string())
        && booking["start_at"]
            .as_str()
            .is_some_and(|t| t > crate::occupancy::db_time(now).as_str())
}

/// Queues the word an approved booking was waiting for.
pub(crate) async fn queue_approved(
    tx: &mut Tx,
    ctx: &Ctx,
    booking: &Value,
) -> Result<(), CommandError> {
    let f = facts(tx.conn(), booking).await?;
    let body = crate::approve::approval_text(tx.conn(), booking).await?;
    to_patient(tx, ctx, &f, &body).await
}

/// Queues the day-before reminder.
pub(crate) async fn queue_reminder(
    tx: &mut Tx,
    ctx: &Ctx,
    booking: &Value,
) -> Result<(), CommandError> {
    let f = facts(tx.conn(), booking).await?;
    let body = reminder_sms(&f.service, &f.day, &f.time, &f.code);
    to_patient(tx, ctx, &f, &body).await
}
