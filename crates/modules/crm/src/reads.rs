//! What another module may read of the contacts, by name.

use crate::outreach::other;
use crate::{NUDGE_TEXT, nudge_target, unreminded_offers};
use chrono::{DateTime, Duration, NaiveDate, NaiveTime, TimeZone, Utc};
use karb_core::sdk::jalali::persian_digits;
use karb_core::sdk::{CommandError, ModuleBuilder, NamedRead, Read, Value, anyhow, json, zone_in};

pub(crate) fn register(m: &mut ModuleBuilder) {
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

/// The offers opened `after` days or more before `now` that may still be
/// reminded: whom to (`person`, a mobile), the input of `crm.offer.nudge` as
/// JSON text, the card's words, and the end of the offer's last day.
async fn offers_unanswered(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let now = asked["now"].as_str().unwrap_or_default();
    let now = DateTime::parse_from_rfc3339(now)
        .map_err(|_| other(anyhow::anyhow!("crm.offers_unanswered: `now` is a moment")))?
        .with_timezone(&Utc);
    let after = Duration::days(asked["after"].as_i64().unwrap_or_default());
    let opened = unreminded_offers(read.conn()).await.map_err(other)?;
    let zone = zone_in(read.conn()).await?;
    let mut waiting = Vec::new();
    for (id, opened) in opened {
        let Ok(opened) = DateTime::parse_from_rfc3339(&opened) else {
            continue;
        };
        let waited = now - opened.with_timezone(&Utc);
        if waited < after {
            continue;
        }
        let Ok(target) = nudge_target(read, id, now).await? else {
            continue;
        };
        let Some(until) = NaiveDate::parse_from_str(&target.valid_until, "%Y-%m-%d")
            .ok()
            .and_then(|d| d.succ_opt())
            .and_then(|d| {
                zone.from_local_datetime(&d.and_time(NaiveTime::MIN))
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
            "until": until.with_timezone(&Utc).to_rfc3339(),
        }));
    }
    Ok(json!({ "waiting": waiting }))
}
