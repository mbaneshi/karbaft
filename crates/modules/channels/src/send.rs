//! `channels.send`: a person starts a conversation with a CRM contact by SMS
//! or Bale. The send goes through the CRM's own door
//! (the step `crm.message.send`), so every rule that stops an outreach message
//! stops this one too. A refusal is a code on the stored message, never a
//! silent drop; only when there is no address to hang a thread on (no
//! contact, no number, no Bale id, the CRM off) is the code returned without
//! a row.

use crate::guard;
use crate::records::{Message, Thread};
use karb_core::sdk::to_db;
use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Ctx, Db, Entity, FieldErrors, Find,
    SqliteConnection, Tx, Value, anyhow, async_trait, json, normalize_ir_mobile, sqlx,
};
use karb_module_crm::direct::MAX_SMS_CHARS;
use serde::de::DeserializeOwned;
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
        if !crm_on(&self.db).await? {
            return Ok(refused_bare("crm_unavailable"));
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let Some(flags) = reach(&mut tx, ctx, &i.contact_id).await? else {
            return Ok(refused_bare("no_contact"));
        };
        let marketing_refused = i.purpose == "marketing" && !flags.offers_ok;
        let address = match i.channel.as_str() {
            "sms" => flags.phone.as_deref().and_then(e164),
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
        let sent: Result<String, String> = if marketing_refused {
            Err("no_offers_consent".into())
        } else if i.channel == "sms" {
            let phone = flags.phone.as_deref().unwrap_or_default();
            let message = json!({"source": SOURCE, "channel": "sms", "to": phone,
                "body": &i.body});
            send(&mut tx, ctx, message).await?
        } else if !chat_started(&mut tx, &thread_id).await? {
            Err("needs_started_chat".into())
        } else {
            let message = json!({"source": SOURCE, "channel": "bale", "to": &address,
                "body": &i.body, "contact": &i.contact_id});
            send(&mut tx, ctx, message).await?.map_err(no_contact)
        };
        let outbox_id = sent.as_ref().ok().cloned();
        let refused = sent.as_ref().err().cloned();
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
pub(crate) const MAX_BODY_CHARS: usize = MAX_SMS_CHARS;

/// A body past [`MAX_BODY_CHARS`] is refused `body_too_long` before
/// anything is stored. A body under it can still be refused by the CRM once
/// the opt-out line is added; that refusal is stored on the message.
pub(crate) fn too_long(body: &str) -> bool {
    body.chars().count() > MAX_BODY_CHARS
}

/// The CRM's `contact_gone` is this module's `no_contact`; every other code
/// passes as it is.
pub(crate) fn no_contact(code: String) -> String {
    if code == "contact_gone" {
        "no_contact".into()
    } else {
        code
    }
}

/// What `crm.contact.reach` answers.
#[derive(Deserialize)]
pub(crate) struct Reach {
    pub(crate) phone: Option<String>,
    pub(crate) bale_id: Option<String>,
    pub(crate) offers_ok: bool,
    /// The person, or their business, said no.
    pub(crate) stopped: bool,
}

/// `None` for a contact that is gone.
pub(crate) async fn reach(
    tx: &mut Tx,
    ctx: &Ctx,
    contact: &str,
) -> Result<Option<Reach>, CommandError> {
    let ran = tx
        .run(ctx, "crm.contact.reach", json!({"contact": contact}))
        .await?;
    answered(ran)
}

/// The CRM's one outreach path, in this write: the outbox id or its code.
pub(crate) async fn send(
    tx: &mut Tx,
    ctx: &Ctx,
    message: Value,
) -> Result<Result<String, String>, CommandError> {
    let ran = tx.run(ctx, "crm.message.send", message).await?;
    answered(ran)
}

/// What a CRM step answered; a build without the CRM answers nothing.
fn answered<T: DeserializeOwned>(ran: Option<Value>) -> Result<T, CommandError> {
    let ran = ran.ok_or_else(|| CommandError::Other(anyhow::anyhow!("no crm in this build")))?;
    serde_json::from_value(ran).map_err(|e| CommandError::Other(e.into()))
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

/// An Iranian mobile as E.164 (`09121234567` → `+989121234567`), from any
/// spelling the site accepts; `None` for anything else.
pub(crate) fn e164(phone: &str) -> Option<String> {
    normalize_ir_mobile(phone).map(|n| format!("+98{}", &n[1..]))
}

/// The thread's address as stored: an SMS number in E.164 when it is one.
pub(crate) fn address_key(channel: &str, address: &str) -> String {
    let address = address.trim();
    match channel {
        "sms" => e164(address).unwrap_or_else(|| address.to_owned()),
        _ => address.to_owned(),
    }
}

/// Whether the CRM is there and switched on (not off by the owner, not locked
/// by an entitlement): somebody answers for a contact, known or not.
pub(crate) async fn crm_on(db: &Db) -> Result<bool, CommandError> {
    let mut read = db.read().await?;
    let answer = read.ask("crm.contact", json!({"id": ""})).await?;
    Ok(answer.is_some())
}

/// Whether the person has written into this thread: the Bale rule (spec
/// §6.5), a bot may only answer a chat that started with it.
pub(crate) async fn chat_started(tx: &mut Tx, thread_id: &str) -> Result<bool, CommandError> {
    let inbound = Find::all().eq("thread_id", thread_id).eq("direction", "in");
    Ok(tx.records().count(Message::TYPE, &inbound).await? > 0)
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
    let address = address_key(channel, address);
    // The oldest; of one moment, the lower id (the one made first).
    let first = Find::all()
        .eq("channel", channel)
        .eq("account", NO_ACCOUNT)
        .eq("address", address.as_str())
        .limit(1);
    let found = tx.records().find(Thread::TYPE, &first).await?;
    if let Some(mut row) = found.into_iter().next() {
        let id = row["id"].as_str().unwrap_or_default().to_owned();
        let version = row["version"].as_i64().unwrap_or_default();
        let mut thread: Thread =
            serde_json::from_value(row["data"].take()).map_err(anyhow::Error::from)?;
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
    sent: Result<String, String>,
) -> Result<String, CommandError> {
    let (outbox_id, refused) = match sent {
        Ok(id) => (Some(id), None),
        Err(code) => (None, Some(code)),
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
        let (mut thread, version) = crate::reply::load(tx, thread_id).await?;
        thread.last_out_at = Some(to_db(ctx.clock.now()));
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
