//! What another module may read of the requests, by name (the task rules make
//! a task for a new one, and it says when a drafted follow-up waits). Those
//! get ids and yes/no only: nothing of the person. The program that files the
//! follow-up cards also gets the mobile and the message, and no module asks it.

use crate::follow_up::sendable;
use chrono::{DateTime, Duration, Utc};
use karb_core::sdk::jalali::persian_digits;
use karb_core::sdk::{
    CommandError, Find, ModuleBuilder, NamedRead, Read, Value, anyhow, json, to_db,
};

/// A request older than this is history, not something to chase.
const MAX_AGE_DAYS: i64 = 14;
/// A card waits this long past the limit, so the day-later follow-up of this
/// module has run first.
const MARGIN: Duration = Duration::minutes(15);
/// What a site is called while its owner has written no name.
const UNNAMED: &str = "سایت من";

pub(crate) fn register(m: &mut ModuleBuilder) {
    // Whom a follow-up card would message: the card's owner is about to
    // approve the send, and is shown the number there today.
    m.named_read(
        NamedRead::new("leads.addressee")
            .value("to")
            .gives(&["mobile", "at"])
            .narrow_by(&["id"])
            .for_the_program()
            .load(|read, asked| Box::pin(addressee(read, asked))),
    );
    m.named_read(
        NamedRead::new("leads.new_since")
            .rows("requests")
            .gives(&["id", "drafted", "unreadable"])
            .narrow_by(&["since"])
            .load(|read, asked| Box::pin(new_since(read, asked))),
    );
    m.named_read(
        NamedRead::new("leads.one")
            .value("request")
            .gives(&["is_new"])
            .narrow_by(&["id"])
            .load(|read, asked| Box::pin(one(read, asked))),
    );
    m.named_read(
        NamedRead::new("leads.unanswered")
            .rows("waiting")
            .gives(&["subject", "person", "input", "summary", "until"])
            .narrow_by(&["now", "after"])
            .load(|read, asked| Box::pin(unanswered(read, asked))),
    );
}

/// Whether nobody has answered yet; a row without a status is new.
fn is_new(row: &Value) -> Result<bool, CommandError> {
    let data = &row["data"];
    if data.is_null() {
        return Err(anyhow::anyhow!("lead {}: its data is not JSON", row["id"]).into());
    }
    Ok(data["status"].is_null() || data["status"] == "new")
}

/// The new requests that came at `since` (as `to_db` writes it) or later, the
/// oldest first. `drafted`: a follow-up to it waits for a person's decision.
/// `unreadable`: nobody can say whether it is new; whoever asks leaves it out
/// and counts it, and has the others.
async fn new_since(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let since = asked["since"].as_str().unwrap_or_default();
    let found = Find::all().ge("created_at", since);
    let drafted = read.proposed("lead.followup.send").await?;
    let mut requests = Vec::new();
    for row in read.records().find("lead", &found).await? {
        let new = is_new(&row);
        if !matches!(new, Ok(false)) {
            let waits = drafted.iter().any(|id| row["id"] == id.as_str());
            let id = &row["id"];
            requests.push(json!({"id": id, "drafted": waits, "unreadable": new.is_err()}));
        }
    }
    Ok(json!({ "requests": requests }))
}

/// The number of one request and when it came; `null` when it is gone.
async fn addressee(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let id = asked["id"].as_str().unwrap_or_default();
    let row = read.records().get("lead", id).await?;
    let to = row.map(|r| json!({"mobile": r["data"]["phone"], "at": r["created_at"]}));
    Ok(json!({ "to": to }))
}

/// One request; `null` when it is gone.
async fn one(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let id = asked["id"].as_str().unwrap_or_default();
    let Some(row) = read.records().get("lead", id).await? else {
        return Ok(json!({ "request": null }));
    };
    Ok(json!({"request": {"is_new": is_new(&row)?}}))
}

/// The requests still new that have waited `after` hours at `now`, the oldest
/// first: whom to (`person`, a mobile), the input of `lead.followup.send` as
/// JSON text, the card's words, and until when a request is worth chasing.
/// The message names the site, unless the send's own rules refuse the name.
async fn unanswered(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let now = asked["now"].as_str().unwrap_or_default();
    let now = DateTime::parse_from_rfc3339(now)
        .map_err(|_| anyhow::anyhow!("leads.unanswered: `now` is a moment"))?
        .with_timezone(&Utc);
    let after = asked["after"]
        .as_i64()
        .ok_or_else(|| anyhow::anyhow!("leads.unanswered: `after` is a number of hours"))?;
    let oldest = now - Duration::days(MAX_AGE_DAYS);
    let youngest = now - Duration::hours(after) - MARGIN;
    let site = read.site().await?.name;
    let site = site.as_deref().unwrap_or(UNNAMED);
    let named = format!("سلام. درخواست شما به {site} رسیده است. چه زمانی با شما تماس بگیریم؟");
    let body = match sendable(&named) {
        Ok(_) if !site.trim().is_empty() => named.as_str(),
        _ => "سلام. درخواست شما رسیده است. چه زمانی با شما تماس بگیریم؟",
    };
    let summary = format!(
        "یک درخواست بیش از {} ساعت بی‌پاسخ مانده است. متن آماده:\n{body}",
        persian_digits(&after.to_string()),
    );
    let until = to_db(now + Duration::days(MAX_AGE_DAYS));
    let found = Find::all()
        .ge("created_at", to_db(oldest))
        .le("created_at", to_db(youngest))
        .order_by("created_at");
    let mut waiting = Vec::new();
    for row in read.records().find("lead", &found).await? {
        // One that cannot be read is left out alone, not with all the others.
        // It goes with no input; the asker leaves it out and counts it.
        let id = row["id"].as_str().unwrap_or_default();
        match is_new(&row) {
            Ok(true) => {}
            Ok(false) => continue,
            Err(_) => {
                waiting.push(json!({
                    "subject": id, "person": "", "input": "", "summary": "", "until": "",
                }));
                continue;
            }
        }
        waiting.push(json!({
            "subject": id,
            "person": row["data"]["phone"].as_str().unwrap_or_default(),
            "input": json!({"id": id, "body": body}).to_string(),
            "summary": summary,
            "until": until,
        }));
    }
    Ok(json!({ "waiting": waiting }))
}
