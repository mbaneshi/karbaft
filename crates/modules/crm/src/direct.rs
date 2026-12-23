//! A message to a person outside the business that is not a CRM draft (the
//! leads module's follow-up). It goes through the same door as an approved
//! draft: there is one outreach path, and every rule that can stop a send
//! applies here too, on the same settings and the same counts.
//!
//! The rules, in the order of [`crate::outreach`]: do-not-contact, the
//! opt-out line, the body's length, quiet hours, the daily cap. A refusal is
//! a code, never a number or a text. The re-contact rule is the caller's:
//! what it sends is once per person by its own key.
//!
//! A sent message is one row in `crm_outreach_direct` (when, and which
//! module asked): no recipient and no body. The daily cap counts these rows
//! together with the drafts, so both ways of sending share one cap.

use crate::outreach::{check_day, other, queued_body, quiet};
use crate::said_no::closed;
use crate::{Channel, OutreachSettings, load_settings};
use chrono::{DateTime, Utc};
use karb_core::sdk::{CommandError, Ctx, SqliteConnection, normalize_ir_mobile, outbox, sqlx};

pub const SETUP: &str = "
    CREATE TABLE IF NOT EXISTS crm_outreach_direct (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        decided_at TEXT NOT NULL,
        source TEXT NOT NULL
    );
    CREATE INDEX IF NOT EXISTS crm_outreach_direct_decided
        ON crm_outreach_direct (decided_at);";

/// The longest SMS this path queues, opt-out line included.
pub const MAX_SMS_CHARS: usize = 400;

/// Whether `body` may go to `phone` by SMS now: the text as it would be
/// queued (the opt-out line added), or the refusal code. Reads only, on the
/// caller's snapshot or write transaction.
pub async fn check_sms(
    conn: &mut SqliteConnection,
    now: DateTime<Utc>,
    phone: &str,
    body: &str,
) -> Result<Result<String, &'static str>, CommandError> {
    let settings = load_settings(conn).await?;
    let Some(mobile) = normalize_ir_mobile(phone) else {
        return Ok(Err("needs_mobile"));
    };
    if closed(conn).await?.number(&mobile) {
        return Ok(Err("do_not_contact"));
    }
    // Every SMS to a person outside carries the way to say no.
    if settings.optout_line.trim().is_empty() {
        return Ok(Err("optout_missing"));
    }
    let text = queued_body(Channel::Sms, body, &settings);
    if text.chars().count() > MAX_SMS_CHARS {
        return Ok(Err("body_too_long"));
    }
    Ok(limits(conn, &settings, now).await.map(|()| text))
}

/// [`check_sms`], then the message is queued and counted, all on the
/// caller's write transaction: two sends cannot both pass at cap minus one.
/// `source` names the asking module in the count row.
pub async fn send_sms(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    source: &str,
    phone: &str,
    body: &str,
) -> Result<Result<String, &'static str>, CommandError> {
    let now = ctx.clock.now();
    let text = match check_sms(conn, now, phone, body).await? {
        Ok(text) => text,
        Err(code) => return Ok(Err(code)),
    };
    let Some(mobile) = normalize_ir_mobile(phone) else {
        return Ok(Err("needs_mobile"));
    };
    Ok(Ok(queue(conn, ctx, source, "sms", &mobile, &text).await?))
}

/// Queues `text` on `channel` ("sms" or "bale") and counts it against the
/// day's cap. The caller has decided that this person may be written to and
/// has checked the limits ([`limits`]) on the same write transaction.
pub(crate) async fn queue(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    source: &str,
    channel: &str,
    recipient: &str,
    text: &str,
) -> Result<String, CommandError> {
    let outbox_id = outbox::enqueue(conn, ctx, channel, recipient, text)
        .await
        .map_err(CommandError::Other)?;
    sqlx::query("INSERT INTO crm_outreach_direct (decided_at, source) VALUES (?, ?)")
        .bind(ctx.clock.now().format(crate::outreach::TS).to_string())
        .bind(source)
        .execute(conn)
        .await
        .map_err(other)?;
    Ok(outbox_id)
}

pub(crate) async fn limits(
    conn: &mut SqliteConnection,
    settings: &OutreachSettings,
    now: DateTime<Utc>,
) -> Result<(), &'static str> {
    if quiet(settings, now) {
        return Err("quiet_hours");
    }
    check_day(settings, conn, now).await
}
