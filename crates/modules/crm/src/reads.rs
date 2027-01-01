//! What another module may read of the contacts, by name.

use crate::nudge::seen_table;
use crate::outreach::other;
use crate::{NUDGE_TEXT, nudge_target};
use chrono::{DateTime, Duration, NaiveDate, NaiveTime, Utc};
use karb_core::sdk::jalali::persian_digits;
use karb_core::sdk::{
    CommandError, Find, ModuleBuilder, NamedRead, Read, Value, anyhow, json, to_db,
};

pub(crate) fn register(m: &mut ModuleBuilder) {
    // Whom a reminder card would message: its owner is about to approve the
    // send, and is shown the number there today. `null` where it may not be
    // sent ([`nudge_target`]).
    m.named_read(
        NamedRead::new("crm.addressee")
            .value("to")
            .gives(&["mobile", "at"])
            .narrow_by(&["id", "now"])
            .for_the_program()
            .load(|read, asked| Box::pin(addressee(read, asked))),
    );
    // For the program that files the follow-up cards; no module asks it.
    m.named_read(
        NamedRead::new("crm.offers_unanswered")
            .rows("waiting")
            .gives(&["subject", "person", "input", "summary", "until"])
            .narrow_by(&["now", "after"])
            .load(|read, asked| Box::pin(offers_unanswered(read, asked))),
    );
    m.named_read(
        NamedRead::new("crm.contact")
            .value("contact")
            .gives(&["contact_name"])
            .narrow_by(&["id"])
            .load(|read, asked| Box::pin(contact(read, asked))),
    );
}

/// The contact's name for another module's list: `null` for the contact when
/// it is gone, for the name when it has none.
async fn contact(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let id = asked["id"].as_str().unwrap_or_default();
    let row = read.records().get("crm_contact", id).await?;
    let data = row.map_or(Value::Null, |mut r| r["data"].take());
    if data.is_null() {
        return Ok(json!({ "contact": null }));
    }
    // A name stored as a number is read as text.
    let name = match &data["name"] {
        Value::Null => Value::Null,
        Value::String(s) => json!(s),
        other => json!(other.to_string()),
    };
    Ok(json!({"contact": {"contact_name": name}}))
}

/// The mobile a reminder of offer `id` would go to at `now`.
async fn addressee(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let now = asked["now"].as_str().unwrap_or_default();
    let now = DateTime::parse_from_rfc3339(now).map_err(|e| CommandError::Other(e.into()))?;
    let target = match asked["id"].as_i64() {
        Some(id) => nudge_target(read, id, now.with_timezone(&Utc)).await?.ok(),
        None => None,
    };
    let to = target.map(|t| json!({"mobile": t.phone, "at": null}));
    Ok(json!({ "to": to }))
}

/// The offers opened `after` days or more before `now` that may still be
/// reminded: whom to (`person`, a mobile), the input of `crm.offer.nudge` as
/// JSON text, the card's words, and the end of the offer's last day.
async fn offers_unanswered(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let now = asked["now"].as_str().unwrap_or_default();
    let now = DateTime::parse_from_rfc3339(now)
        .map_err(|_| other(anyhow::anyhow!("crm.offers_unanswered: `now` is a moment")))?
        .with_timezone(&Utc);
    let after = asked["after"].as_i64().ok_or_else(|| {
        other(anyhow::anyhow!(
            "crm.offers_unanswered: `after` is a number of days"
        ))
    })?;
    let after = Duration::days(after);
    let unreminded = Find::all().empty("nudged_at");
    let mut opened: Vec<(String, i64)> = read
        .rows(&seen_table(), &unreminded)
        .await?
        .iter()
        .filter_map(|row| {
            Some((
                row["opened_at"].as_str()?.to_owned(),
                row["offer"].as_i64()?,
            ))
        })
        .collect();
    opened.sort_unstable();
    let zone = read.site().await?.zone()?;
    let mut waiting = Vec::new();
    for (opened, id) in opened {
        let Ok(opened) = DateTime::parse_from_rfc3339(&opened) else {
            continue;
        };
        let waited = now - opened.with_timezone(&Utc);
        if waited < after {
            continue;
        }
        let target = match nudge_target(read, id, now).await {
            Ok(Ok(target)) => target,
            Ok(Err(_)) => continue,
            // One that can't be read is said so, with no input; the asker
            // leaves it out and counts it, and has the others.
            Err(e) if e.row_fault().is_some() => {
                waiting.push(json!({
                    "subject": id.to_string(), "person": "", "input": "",
                    "summary": "", "until": "",
                }));
                continue;
            }
            Err(e) => return Err(e),
        };
        let Some(until) = NaiveDate::parse_from_str(&target.valid_until, "%Y-%m-%d")
            .ok()
            .and_then(|d| d.succ_opt())
            .and_then(|d| {
                d.and_time(NaiveTime::MIN)
                    .and_local_timezone(zone)
                    .earliest()
            })
        else {
            continue;
        };
        let summary = format!(
            "صفحهٔ پیشنهاد «{}» باز شده و {} روز است پاسخی نیامده. متن آماده:\n{NUDGE_TEXT}",
            target.business,
            persian_digits(&waited.num_days().to_string()),
        );
        waiting.push(json!({
            "subject": id.to_string(),
            "person": target.phone,
            "input": json!({"id": id, "body": NUDGE_TEXT}).to_string(),
            "summary": summary,
            "until": to_db(until.with_timezone(&Utc)),
        }));
    }
    Ok(json!({ "waiting": waiting }))
}
