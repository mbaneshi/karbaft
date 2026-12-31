//! Patient and owner messages: fixed Persian templates, queued through the
//! outbox in the caller's own transaction (a message exists only if the
//! change it announces committed). Commands never call a provider (K5).
//! Bodies live only in the outbox, never in events, tracing or errors (K6).

use crate::own::{data_of, place_zone, text};
use crate::switches::{Effective, OwnerAlert};
use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Tz;
use karb_core::sdk::jalali::{day_label, persian_digits};
use karb_core::sdk::{
    CommandError, Ctx, Lang, Records, SqliteConnection, Tx, Value, anyhow, base_lang_in, json,
    messages_go_out, notify, outbox, portuguese, sqlx, zone_in,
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

/// The same messages on a Portuguese site.
mod pt {
    use super::Facts;

    pub fn booked(f: &Facts, url: Option<&str>) -> String {
        let mut s = format!(
            "A sua marcação está feita: {}, {} às {}. Código: {}",
            f.service, f.day, f.time, f.code
        );
        if let Some(url) = url {
            s.push_str(&format!("\nCancelar: {url}"));
        }
        s
    }

    pub fn pending(f: &Facts) -> String {
        format!(
            "O seu pedido de marcação ficou registado; avisamos quando for confirmado. Código: {}",
            f.code
        )
    }

    pub fn reminder(f: &Facts) -> String {
        format!(
            "Lembrete: amanhã, {} às {}, tem marcação: {}. Código: {}",
            f.day, f.time, f.service, f.code
        )
    }

    pub fn rescheduled(f: &Facts) -> String {
        format!(
            "A sua marcação passou para {} às {}. Código: {}",
            f.day, f.time, f.code
        )
    }

    pub fn cancelled(f: &Facts) -> String {
        format!("A marcação {} foi cancelada.", f.code)
    }

    pub fn owner(what: &str, f: &Facts) -> String {
        format!(
            "{what}: {}, {} às {}, {}",
            f.service, f.day, f.time, f.provider
        )
    }

    pub fn low_slots(free: u32, days: u32) -> String {
        format!("Aviso de marcações: nos próximos {days} dias restam {free} horas livres.")
    }
}

pub(crate) fn low_slots_pt(free: u32, days: u32) -> String {
    pt::low_slots(free, days)
}

/// "Your appointment is made", in the site's language.
pub(crate) fn booked_body(f: &Facts, url: Option<&str>) -> String {
    if f.pt {
        pt::booked(f, url)
    } else {
        booked_sms(&f.service, &f.day, &f.time, &f.code, url)
    }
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
    /// The site is Portuguese: the day, time and words are.
    pub pt: bool,
    pub eff: Option<Effective>,
}

/// What the words need of the site: its own zone, and whether it is Portuguese.
pub(crate) struct Here {
    zone: Tz,
    pt: bool,
}

/// Asked on the connection, before the records are.
pub(crate) async fn here(conn: &mut SqliteConnection) -> Here {
    Here {
        zone: zone_in(conn).await.unwrap_or(chrono_tz::Asia::Tehran),
        pt: base_lang_in(conn).await.is_ok_and(|l| l == Lang::Pt),
    }
}

/// The name of a service or a provider; empty when it is gone or has none.
async fn name_of(records: &mut Records<'_>, type_: &str, id: &str) -> Result<String, CommandError> {
    let data = data_of(records, type_, id).await?.unwrap_or_default();
    Ok(text(&data, "name")?.unwrap_or_default())
}

/// The booking's location timezone, else the site's.
pub(crate) async fn location_tz(conn: &mut SqliteConnection, location: &str) -> Tz {
    let data: Option<String> =
        sqlx::query_scalar("SELECT data FROM appointments_location WHERE id = ?")
            .bind(location)
            .fetch_optional(&mut *conn)
            .await
            .ok()
            .flatten();
    let own = data
        .and_then(|d| serde_json::from_str::<Value>(&d).ok())
        .and_then(|v| v["timezone"].as_str().and_then(|t| t.parse::<Tz>().ok()));
    match own {
        Some(tz) => tz,
        None => zone_in(conn).await.unwrap_or(chrono_tz::Asia::Tehran),
    }
}

pub(crate) async fn facts(
    records: &mut Records<'_>,
    here: &Here,
    b: &Value,
) -> Result<Facts, CommandError> {
    let s = |k: &str| b[k].as_str().unwrap_or_default().to_owned();
    let service = name_of(records, "service", &s("service")).await?;
    let provider = match b["provider"].as_str() {
        Some(p) => name_of(records, "provider", p).await?,
        None => String::new(),
    };
    let tz = place_zone(records, &s("location"))
        .await
        .unwrap_or(here.zone);
    let pt = here.pt;
    let day = NaiveDate::parse_from_str(&s("local_date"), "%Y-%m-%d")
        .map(|d| {
            if pt {
                portuguese::weekday_day(d)
            } else {
                day_label(d)
            }
        })
        .unwrap_or_default();
    let time = s("start_at")
        .parse::<DateTime<Utc>>()
        .map(|t| {
            let hm = t.with_timezone(&tz).format("%H:%M").to_string();
            if pt {
                portuguese::time(&hm)
            } else {
                persian_digits(&hm)
            }
        })
        .unwrap_or_default();
    Ok(Facts {
        service,
        provider,
        day,
        time,
        code: s("tracking_code"),
        mobile: s("mobile"),
        pt,
        eff: serde_json::from_value(b["switches"].clone()).ok(),
    })
}

/// [`facts`] in the write that then queues the message.
pub(crate) async fn facts_in_write(tx: &mut Tx, b: &Value) -> Result<Facts, CommandError> {
    let here = here(tx.conn()).await;
    facts(&mut tx.records(), &here, b).await
}

/// Queues `body` for the patient and returns its outbox id; none when the
/// site has no way to send a text (or an old booking holds no number).
async fn to_patient(
    tx: &mut Tx,
    ctx: &Ctx,
    f: &Facts,
    body: &str,
) -> Result<Option<String>, CommandError> {
    if f.mobile.is_empty() || !messages_go_out(tx.conn()).await? {
        return Ok(None);
    }
    outbox::enqueue(tx.conn(), ctx, "sms", &f.mobile, body)
        .await
        .map(Some)
        .map_err(other)
}

/// A booking's `reminder`: the message that is its reminder (with `reason`
/// `approval` when the approval message stood for it), or why there is none.
pub(crate) fn reminder_note(queued: Option<String>, approval: bool) -> Value {
    match queued {
        Some(id) if approval => json!({ "outbox_id": id, "reason": "approval" }),
        Some(id) => json!({ "outbox_id": id }),
        None => json!({ "reason": "no_texts" }),
    }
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
    let f = facts_in_write(tx, booking).await?;
    if notify_patient {
        let body = if booking["status"] == "pending_approval" {
            if f.pt {
                pt::pending(&f)
            } else {
                pending_sms(&f.code)
            }
        } else if booking["rescheduled_from"].is_string() {
            if f.pt {
                pt::rescheduled(&f)
            } else {
                rescheduled_sms(&f.day, &f.time, &f.code)
            }
        } else {
            booked_body(&f, cancel_url)
        };
        to_patient(tx, ctx, &f, &body).await?;
    }
    if booking["source"] == "web" {
        let text = if f.pt {
            pt::owner("Nova marcação", &f)
        } else {
            owner_text(&f.service, &f.day, &f.time, &f.provider)
        };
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
    let f = facts_in_write(tx, booking).await?;
    let body = if f.pt {
        pt::cancelled(&f)
    } else {
        cancelled_sms(&f.code)
    };
    to_patient(tx, ctx, &f, &body).await?;
    if alert_owner {
        let text = if f.pt {
            pt::owner("Marcação cancelada", &f)
        } else {
            owner_cancelled_text(&f.service, &f.day, &f.time, &f.provider)
        };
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
) -> Result<Option<String>, CommandError> {
    let f = facts_in_write(tx, booking).await?;
    let body = booked_body(&f, None);
    to_patient(tx, ctx, &f, &body).await
}

/// Queues the day-before reminder.
pub(crate) async fn queue_reminder(
    tx: &mut Tx,
    ctx: &Ctx,
    booking: &Value,
) -> Result<Option<String>, CommandError> {
    let f = facts_in_write(tx, booking).await?;
    let body = if f.pt {
        pt::reminder(&f)
    } else {
        reminder_sms(&f.service, &f.day, &f.time, &f.code)
    };
    to_patient(tx, ctx, &f, &body).await
}

#[cfg(test)]
mod portuguese_tests {
    #[test]
    fn the_owners_alerts_are_portuguese() {
        let text = super::low_slots_pt(2, 7);
        assert_eq!(
            text,
            "Aviso de marcações: nos próximos 7 dias restam 2 horas livres."
        );
    }
}
