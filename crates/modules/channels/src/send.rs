//! `channels.send`: a person starts a conversation with a CRM contact by SMS
//! or Bale. The send goes through the CRM's own door
//! (`karb_module_crm::direct`), so every rule that stops an outreach message
//! stops this one too. A refusal is a code on the stored message, never a
//! silent drop; only when there is no address to hang a thread on (no
//! contact, no number, no Bale id, the CRM off) is the code returned without
//! a row.

use crate::guard;
use crate::records::{Message, Thread};
use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Country, Ctx, Db, Entity, FieldErrors,
    SqliteConnection, Tx, anyhow, async_trait, country_in, json, local_mobile, sqlx,
};
use karb_module_crm::direct;
use serde::{Deserialize, Serialize};

/// The count source the CRM records for every send made here.
const SOURCE: &str = "channels.send";

/// The business's own account on the channel: empty until a message
/// arrives (S3 receives nothing yet).
const NO_ACCOUNT: &str = "";

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SendInput {
    /// The CRM contact to write to.
    pub contact_id: String,
    /// `sms` or `bale`.
    pub channel: String,
    pub body: String,
    /// `service` or `marketing`.
    pub purpose: String,
}

#[derive(Debug, Serialize)]
pub struct SendOutput {
    /// `None` when nothing was written (no thread to attach the refusal to).
    pub thread_id: Option<String>,
    /// `None` when nothing was written.
    pub message_id: Option<String>,
    pub outbox_id: Option<String>,
    pub refused: Option<String>,
}

pub(crate) struct Send {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Send {
    const NAME: &'static str = "channels.send";
    const DESCRIPTION: &'static str = "Starts a conversation with a CRM contact by SMS or Bale; refusals are codes on the message.";
    const PERMISSION: &'static str = "channels:send";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = SendInput;
    type Output = SendOutput;

    async fn execute(&self, ctx: &Ctx, i: SendInput) -> Result<SendOutput, CommandError> {
        check_input(&i)?;
        let refused_bare = |code: &str| SendOutput {
            thread_id: None,
            message_id: None,
            outbox_id: None,
            refused: Some(code.to_owned()),
        };
        if too_long(&i.body) {
            return Ok(refused_bare("body_too_long"));
        }
        let mut tx = self.db.write(Self::NAME).await?;
        if !crm_on(tx.conn()).await? {
            return Ok(refused_bare("crm_unavailable"));
        }
        let Some(flags) = direct::contact_flags(tx.conn(), &i.contact_id).await? else {
            return Ok(refused_bare("no_contact"));
        };
        let marketing_refused = i.purpose == "marketing" && !flags.offers_ok;
        let address = match i.channel.as_str() {
            "sms" => {
                let country = country_in(tx.conn()).await?;
                flags.phone.as_deref().and_then(|p| e164(p, country))
            }
            _ => flags.bale_id.clone(),
        };
        let Some(address) = address else {
            // Consent is checked first; either way there is no address.
            let code = match (marketing_refused, i.channel.as_str()) {
                (true, _) => "no_offers_consent",
                (false, "sms") => "needs_mobile",
                (false, _) => "needs_bale_id",
            };
            return Ok(refused_bare(code));
        };
        let thread_id =
            open_thread(&mut tx, ctx, &i.channel, &address, Some(&i.contact_id)).await?;
        let sent: Result<String, &'static str> = if marketing_refused {
            Err("no_offers_consent")
        } else if i.channel == "sms" {
            let phone = flags.phone.as_deref().unwrap_or_default();
            direct::send_sms(tx.conn(), ctx, SOURCE, phone, &i.body).await?
        } else if !chat_started(tx.conn(), &thread_id).await? {
            Err("needs_started_chat")
        } else {
            direct::send_bale(tx.conn(), ctx, SOURCE, &i.contact_id, &address, &i.body)
                .await?
                .map_err(no_contact)
        };
        let outbox_id = sent.as_ref().ok().cloned();
        let refused = sent.as_ref().err().map(|c| (*c).to_owned());
        let by = author(tx.conn(), ctx).await?;
        let message_id = write_out(
            &mut tx,
            ctx,
            &thread_id,
            &i.body,
            &by,
            Some(&i.purpose),
            sent,
        )
        .await?;
        guard::check_consumed(tx.conn()).await?;
        tx.commit().await?;
        Ok(SendOutput {
            thread_id: Some(thread_id),
            message_id: Some(message_id),
            outbox_id,
            refused,
        })
    }
}

fn check_input(i: &SendInput) -> Result<(), CommandError> {
    let mut e = FieldErrors::default();
    if !matches!(i.channel.as_str(), "sms" | "bale") {
        e.insert("/channel".into(), "enum".into(), "sms or bale".into());
    }
    if !matches!(i.purpose.as_str(), "service" | "marketing") {
        e.insert(
            "/purpose".into(),
            "enum".into(),
            "service or marketing".into(),
        );
    }
    if i.body.trim().is_empty() {
        e.insert("/body".into(), "minLength".into(), "empty".into());
    }
    if e.messages.is_empty() {
        Ok(())
    } else {
        Err(CommandError::Invalid(e))
    }
}

/// The longest body a person may write, in characters: the CRM's own SMS
/// limit, the same on Bale.
pub(crate) const MAX_BODY_CHARS: usize = direct::MAX_SMS_CHARS;

/// A body past [`MAX_BODY_CHARS`] is refused `body_too_long` before
/// anything is stored. A body under it can still be refused by the CRM once
/// the opt-out line is added; that refusal is stored on the message.
pub(crate) fn too_long(body: &str) -> bool {
    body.chars().count() > MAX_BODY_CHARS
}

/// The CRM's `contact_gone` is this module's `no_contact`; every other code
/// passes as it is.
pub(crate) fn no_contact(code: &'static str) -> &'static str {
    if code == "contact_gone" {
        "no_contact"
    } else {
        code
    }
}

/// Who wrote an outbound message.
pub(crate) struct Author {
    /// `human`, `agent` or `code`.
    pub(crate) origin: &'static str,
    /// The approved proposal this message came from.
    pub(crate) proposal_id: Option<String>,
}

/// Who wrote an outbound message, from the actor that ran the command. An
/// approved proposal runs as the approving person with the proposal's
/// effect key as its cause (`proposal:<id>` by default, an engine step's
/// own key for engine approvals): that message is the agent's, and carries
/// the proposal's id.
pub(crate) async fn author(conn: &mut SqliteConnection, ctx: &Ctx) -> Result<Author, CommandError> {
    let plain = |origin| Author {
        origin,
        proposal_id: None,
    };
    match ctx.actor.kind {
        ActorKind::Agent => return Ok(plain("agent")),
        ActorKind::System => return Ok(plain("code")),
        _ => {}
    }
    let Some(cause) = ctx.cause.as_deref() else {
        return Ok(plain("human"));
    };
    let found: Option<(String,)> =
        sqlx::query_as("SELECT id FROM proposal WHERE effect_key = ? LIMIT 1")
            .bind(cause)
            .fetch_optional(conn)
            .await
            .map_err(anyhow::Error::from)?;
    let proposal_id = found
        .map(|(id,)| id)
        .or_else(|| cause.strip_prefix("proposal:").map(str::to_owned));
    Ok(match proposal_id {
        Some(id) => Author {
            origin: "agent",
            proposal_id: Some(id),
        },
        None => plain("human"),
    })
}

/// A mobile of the site's country as E.164 (`09121234567` →
/// `+989121234567` in Iran), from any spelling the site accepts; `None` for
/// anything else.
pub(crate) fn e164(phone: &str, country: Country) -> Option<String> {
    // Iran's numbers are kept in their national form; the others already
    // carry their country code.
    local_mobile(phone, country).map(|n| match n.strip_prefix('0') {
        Some(rest) => format!("+98{rest}"),
        None => n,
    })
}

/// The thread's address as stored: an SMS number in E.164 when it is one.
pub(crate) fn address_key(channel: &str, address: &str, country: Country) -> String {
    let address = address.trim();
    match channel {
        "sms" => e164(address, country).unwrap_or_else(|| address.to_owned()),
        _ => address.to_owned(),
    }
}

/// Whether the CRM is switched on for this site (not off by the owner, not
/// locked by an entitlement). The SDK gives a module no view of another
/// module's switch, so this reads the kernel's own `site_modules` row.
pub(crate) async fn crm_on(conn: &mut SqliteConnection) -> Result<bool, CommandError> {
    let row: Option<(i64,)> =
        sqlx::query_as("SELECT enabled FROM site_modules WHERE module = 'crm'")
            .fetch_optional(conn)
            .await
            .map_err(anyhow::Error::from)?;
    Ok(row.is_some_and(|(e,)| e != 0))
}

/// Whether the person has written into this thread: the Bale rule (spec
/// §6.5), a bot may only answer a chat that started with it.
pub(crate) async fn chat_started(
    conn: &mut SqliteConnection,
    thread_id: &str,
) -> Result<bool, CommandError> {
    let row: Option<(i64,)> = sqlx::query_as(
        "SELECT 1 FROM channels_channels_message
         WHERE json_extract(data, '$.thread_id') = ?
           AND json_extract(data, '$.direction') = 'in' LIMIT 1",
    )
    .bind(thread_id)
    .fetch_optional(conn)
    .await
    .map_err(anyhow::Error::from)?;
    Ok(row.is_some())
}

/// The thread of `(channel, account, normalized address)`, created (sealed)
/// when there is none. A found thread without a contact takes `contact_id`.
pub(crate) async fn open_thread(
    tx: &mut Tx,
    ctx: &Ctx,
    channel: &str,
    address: &str,
    contact_id: Option<&str>,
) -> Result<String, CommandError> {
    let address = address_key(channel, address, country_in(tx.conn()).await?);
    let found: Option<(String, String, i64)> = sqlx::query_as(
        "SELECT id, data, version FROM channels_channels_thread
         WHERE json_extract(data, '$.channel') = ?
           AND json_extract(data, '$.account') = ?
           AND json_extract(data, '$.address') = ?
         ORDER BY created_at LIMIT 1",
    )
    .bind(channel)
    .bind(NO_ACCOUNT)
    .bind(&address)
    .fetch_optional(tx.conn())
    .await
    .map_err(anyhow::Error::from)?;
    if let Some((id, data, version)) = found {
        let mut thread: Thread = serde_json::from_str(&data).map_err(anyhow::Error::from)?;
        if thread.contact_id.is_none()
            && let Some(c) = contact_id
        {
            thread.contact_id = Some(c.to_owned());
            update(tx, ctx, Thread::TYPE, &id, &thread, version).await?;
        }
        return Ok(id);
    }
    let thread = Thread {
        channel: channel.to_owned(),
        account: NO_ACCOUNT.to_owned(),
        address,
        contact_id: contact_id.map(str::to_owned),
        state: "open".to_owned(),
        last_in_at: None,
        last_out_at: None,
        unread: 0,
        assignee: None,
    };
    guard::sealed(tx.conn(), Thread::TYPE).await?;
    let data = serde_json::to_value(&thread).map_err(anyhow::Error::from)?;
    let (id, _) = tx.create(ctx, Thread::TYPE, data).await?;
    Ok(id)
}

/// Writes one outbound message (sealed): queued with its `outbox_id`, or
/// refused with the code. A queued message sets the thread's `last_out_at`.
pub(crate) async fn write_out(
    tx: &mut Tx,
    ctx: &Ctx,
    thread_id: &str,
    body: &str,
    by: &Author,
    purpose: Option<&str>,
    sent: Result<String, &'static str>,
) -> Result<String, CommandError> {
    let (outbox_id, refused) = match sent {
        Ok(id) => (Some(id), None),
        Err(code) => (None, Some(code.to_owned())),
    };
    let queued = outbox_id.is_some();
    let message = Message {
        thread_id: thread_id.to_owned(),
        direction: "out".to_owned(),
        body: body.to_owned(),
        kind: "text".to_owned(),
        origin: by.origin.to_owned(),
        proposal_id: by.proposal_id.clone(),
        purpose: purpose.map(str::to_owned),
        provider_ref: None,
        outbox_id,
        refused,
    };
    guard::sealed(tx.conn(), Message::TYPE).await?;
    let data = serde_json::to_value(&message).map_err(anyhow::Error::from)?;
    let (id, _) = tx.create(ctx, Message::TYPE, data).await?;
    if queued {
        let (data, version): (String, i64) =
            sqlx::query_as("SELECT data, version FROM channels_channels_thread WHERE id = ?")
                .bind(thread_id)
                .fetch_one(tx.conn())
                .await
                .map_err(anyhow::Error::from)?;
        let mut thread: Thread = serde_json::from_str(&data).map_err(anyhow::Error::from)?;
        thread.last_out_at = Some(ctx.clock.now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string());
        update(tx, ctx, Thread::TYPE, thread_id, &thread, version).await?;
    }
    Ok(id)
}

pub(crate) async fn update<T: Serialize>(
    tx: &mut Tx,
    ctx: &Ctx,
    type_: &str,
    id: &str,
    data: &T,
    version: i64,
) -> Result<(), CommandError> {
    guard::sealed(tx.conn(), type_).await?;
    let data = json!(data);
    tx.update(ctx, type_, id, data, version).await?;
    Ok(())
}
