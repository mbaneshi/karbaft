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
use crate::said_no::{closed, number_keys};
use crate::{Channel, OutreachSettings, load_settings};
use chrono::{DateTime, Utc};
use karb_core::sdk::{
    CommandError, Ctx, MessageRules, SqliteConnection, anyhow, async_trait, mobile_in, outbox, sqlx,
};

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
    let Some(mobile) = mobile_in(conn, phone).await? else {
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
    let Some(mobile) = mobile_in(conn, phone).await? else {
        return Ok(Err("needs_mobile"));
    };
    Ok(Ok(queue(conn, ctx, source, "sms", &mobile, &text).await?))
}

/// The CRM's rules as the kernel hands them to a module that names a record
/// instead of a number: the two functions above, unchanged.
pub(crate) struct Rules;

#[async_trait]
impl MessageRules for Rules {
    async fn check(
        &self,
        conn: &mut SqliteConnection,
        now: DateTime<Utc>,
        phone: &str,
        body: &str,
    ) -> Result<Result<String, &'static str>, CommandError> {
        check_sms(conn, now, phone, body).await
    }

    async fn send(
        &self,
        conn: &mut SqliteConnection,
        ctx: &Ctx,
        source: &str,
        phone: &str,
        body: &str,
    ) -> Result<Result<String, &'static str>, CommandError> {
        send_sms(conn, ctx, source, phone, body).await
    }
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

/// What the channels module needs to know about one contact before it writes
/// to them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactFlags {
    pub phone: Option<String>,
    pub bale_id: Option<String>,
    pub do_not_contact: bool,
    pub offers_ok: bool,
}

/// The id of the one contact whose phone field holds `phone`, whatever the
/// spelling of either (the number keys of the do-not-contact rule). `None`
/// for no match or for several: a number two records share names nobody.
pub async fn contact_by_phone(
    conn: &mut SqliteConnection,
    phone: &str,
) -> Result<Option<String>, CommandError> {
    let asked = number_keys(phone);
    if asked.is_empty() {
        return Ok(None);
    }
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT id, CAST(json_extract(data, '$.phone') AS TEXT)
         FROM crm_crm_contact
         WHERE json_extract(data, '$.phone') IS NOT NULL",
    )
    .fetch_all(conn)
    .await
    .map_err(other)?;
    Ok(only(
        rows.into_iter()
            .filter(|(_, p)| number_keys(p).iter().any(|k| asked.contains(k)))
            .map(|(id, _)| id),
    ))
}

/// The id of the one contact with this Bale chat id; `None` for none or
/// several.
pub async fn contact_by_bale_id(
    conn: &mut SqliteConnection,
    chat_id: &str,
) -> Result<Option<String>, CommandError> {
    let chat_id = chat_id.trim();
    if chat_id.is_empty() {
        return Ok(None);
    }
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT id FROM crm_crm_contact
         WHERE CAST(json_extract(data, '$.bale_id') AS TEXT) = ? LIMIT 2",
    )
    .bind(chat_id)
    .fetch_all(conn)
    .await
    .map_err(other)?;
    Ok(only(rows.into_iter().map(|(id,)| id)))
}

fn only(mut ids: impl Iterator<Item = String>) -> Option<String> {
    let first = ids.next()?;
    ids.next().is_none().then_some(first)
}

/// The contact's name, or `None` when the contact is gone (`Some(None)`: it
/// is there without a name). For another module's lists and views, so none
/// names this module's tables.
pub async fn contact_name(
    conn: &mut SqliteConnection,
    contact_id: &str,
) -> Result<Option<Option<String>>, CommandError> {
    Ok(contact_row(conn, contact_id).await?.map(|r| r.0))
}

/// A contact's name, phone, Bale chat id and two flags, as stored.
type ContactRow = (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<i64>,
);

async fn contact_row(
    conn: &mut SqliteConnection,
    contact_id: &str,
) -> Result<Option<ContactRow>, CommandError> {
    sqlx::query_as(
        "SELECT CAST(json_extract(data, '$.name') AS TEXT),
                CAST(json_extract(data, '$.phone') AS TEXT),
                CAST(json_extract(data, '$.bale_id') AS TEXT),
                json_extract(data, '$.do_not_contact') = 1,
                json_extract(data, '$.offers_ok') = 1
         FROM crm_crm_contact WHERE id = ?",
    )
    .bind(contact_id)
    .fetch_optional(conn)
    .await
    .map_err(other)
}

/// The contact's addresses and flags, or `None` when it is gone.
pub async fn contact_flags(
    conn: &mut SqliteConnection,
    contact_id: &str,
) -> Result<Option<ContactFlags>, CommandError> {
    let row = contact_row(conn, contact_id).await?;
    Ok(row.map(|(_, phone, bale_id, no, offers)| ContactFlags {
        phone: phone.filter(|p| !p.trim().is_empty()),
        bale_id: bale_id.filter(|b| !b.trim().is_empty()),
        do_not_contact: no == Some(1),
        offers_ok: offers == Some(1),
    }))
}

/// A Bale message to a contact's chat, under the same rules as an SMS: the
/// contact or its business closed (`do_not_contact`), the body's length,
/// quiet hours, the daily cap. No opt-out line: the person can block the
/// bot. Queued and counted on the caller's write transaction; returns the
/// outbox id or the refusal code. Whether the chat has started with this
/// site's bot is the caller's rule.
pub async fn send_bale(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    source: &str,
    contact_id: &str,
    chat_id: &str,
    body: &str,
) -> Result<Result<String, &'static str>, CommandError> {
    let settings = load_settings(conn).await?;
    if contact_flags(conn, contact_id).await?.is_none() {
        return Ok(Err("contact_gone"));
    }
    if contact_stopped(conn, contact_id).await? {
        return Ok(Err("do_not_contact"));
    }
    if body.chars().count() > MAX_SMS_CHARS {
        return Ok(Err("body_too_long"));
    }
    if let Err(code) = limits(conn, &settings, ctx.clock.now()).await {
        return Ok(Err(code));
    }
    Ok(Ok(queue(conn, ctx, source, "bale", chat_id, body).await?))
}

/// An answer to a person who wrote in, sent by a person (the channels
/// module decides that, from its own thread): only the stop rule and the
/// body's length apply. Still refused `do_not_contact` when the contact, its
/// business or (for SMS) the number is closed; no opt-out line, no quiet
/// hours, no daily cap, and still counted under `source`. `channel` is "sms"
/// (`recipient` a mobile in any spelling) or "bale" (a chat id). Queued on
/// the caller's write transaction; returns the outbox id or the refusal code.
pub async fn send_answer(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    source: &str,
    channel: &str,
    contact_id: &str,
    recipient: &str,
    body: &str,
) -> Result<Result<String, &'static str>, CommandError> {
    if contact_flags(conn, contact_id).await?.is_none() {
        return Ok(Err("contact_gone"));
    }
    if contact_stopped(conn, contact_id).await? {
        return Ok(Err("do_not_contact"));
    }
    let recipient = match channel {
        "sms" => {
            let Some(mobile) = mobile_in(conn, recipient).await? else {
                return Ok(Err("needs_mobile"));
            };
            if closed(conn).await?.number(&mobile) {
                return Ok(Err("do_not_contact"));
            }
            mobile
        }
        "bale" => recipient.to_owned(),
        other_channel => {
            return Err(CommandError::Other(anyhow::anyhow!(
                "send_answer: unknown channel {other_channel}"
            )));
        }
    };
    if body.chars().count() > MAX_SMS_CHARS {
        return Ok(Err("body_too_long"));
    }
    Ok(Ok(
        queue(conn, ctx, source, channel, &recipient, body).await?
    ))
}

/// Whether the contact said stop, or its business is closed to contact
/// (the stop rule of [`send_bale`] and [`send_answer`]). A gone contact is
/// not stopped: the caller reports it as gone.
pub async fn contact_stopped(
    conn: &mut SqliteConnection,
    contact_id: &str,
) -> Result<bool, CommandError> {
    let own_no = contact_flags(conn, contact_id)
        .await?
        .is_some_and(|f| f.do_not_contact);
    Ok(own_no || contact_closed(conn, contact_id).await?)
}

/// Whether the contact's business is closed to contact.
async fn contact_closed(
    conn: &mut SqliteConnection,
    contact_id: &str,
) -> Result<bool, CommandError> {
    let business: Option<(Option<String>,)> = sqlx::query_as(
        "SELECT CAST(json_extract(data, '$.business') AS TEXT)
         FROM crm_crm_contact WHERE id = ?",
    )
    .bind(contact_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(other)?;
    let Some((Some(business),)) = business else {
        return Ok(false);
    };
    Ok(closed(conn).await?.businesses.contains(&business))
}
