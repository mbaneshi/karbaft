//! `channels.reply`: a message on an existing conversation, to the thread's
//! own address (nothing in the input can change it).
//!
//! D6: a person answering within 24 hours of the customer's last message
//! is answering, not reaching out. That reply goes through the CRM's
//! [`direct::send_answer`]: no opt-out line and no quiet hours, but still
//! refused `do_not_contact` and counted. Every other reply (no message in,
//! 24 hours or more since, an agent, code, or a person approving an agent's
//! proposal) keeps every rule through `send_sms`/`send_bale`.
//! D7: a contact who said stop gets nothing, whatever the window; lifting
//! it is the CRM contact form's business.

use crate::guard;
use crate::records::Thread;
use crate::send::{
    SendOutput, author, chat_started, crm_on, no_contact, too_long, update, write_out,
};
use chrono::{DateTime, TimeDelta, Utc};
use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Ctx, Db, Entity, FieldErrors, Tx, anyhow,
    async_trait, sqlx,
};
use karb_module_crm::direct;
use serde::Deserialize;

/// The count source the CRM records for every reply.
const SOURCE: &str = "channels.reply";

/// How long after the customer's last message a person's reply is an answer.
const ANSWER_WINDOW_HOURS: i64 = 24;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReplyInput {
    pub thread_id: String,
    pub body: String,
}

pub(crate) struct Reply {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Reply {
    const NAME: &'static str = "channels.reply";
    const DESCRIPTION: &'static str = "Replies on a conversation, to its own address; within 24 hours of the customer's message a person's reply is an answer.";
    const PERMISSION: &'static str = "channels:send";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = ReplyInput;
    type Output = SendOutput;

    async fn execute(&self, ctx: &Ctx, i: ReplyInput) -> Result<SendOutput, CommandError> {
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
        let (thread, _) = load(&mut tx, &i.thread_id).await?;
        let answer = answer_window(
            ctx.actor.kind,
            ctx.cause.as_deref(),
            thread.last_in_at.as_deref(),
            ctx.clock.now(),
        );
        let sent: Result<String, &'static str> = match thread.contact_id.as_deref() {
            None => Err("no_contact"),
            Some(contact) if direct::contact_flags(tx.conn(), contact).await?.is_none() => {
                Err("no_contact")
            }
            // D7 before the Bale rule: a stopped contact hears that first.
            Some(contact) if direct::contact_stopped(tx.conn(), contact).await? => {
                Err("do_not_contact")
            }
            Some(_)
                if thread.channel == "bale" && !chat_started(tx.conn(), &i.thread_id).await? =>
            {
                Err("needs_started_chat")
            }
            Some(contact) if answer => direct::send_answer(
                tx.conn(),
                ctx,
                SOURCE,
                &thread.channel,
                contact,
                &thread.address,
                &i.body,
            )
            .await?
            .map_err(no_contact),
            Some(_) if thread.channel == "sms" => {
                direct::send_sms(tx.conn(), ctx, SOURCE, &thread.address, &i.body).await?
            }
            Some(contact) => {
                direct::send_bale(tx.conn(), ctx, SOURCE, contact, &thread.address, &i.body)
                    .await?
                    .map_err(no_contact)
            }
        };
        let outbox_id = sent.as_ref().ok().cloned();
        let refused = sent.as_ref().err().map(|c| (*c).to_owned());
        let by = author(tx.conn(), ctx).await?;
        let message_id = write_out(&mut tx, ctx, &i.thread_id, &i.body, &by, None, sent).await?;
        if outbox_id.is_some() {
            reopen(&mut tx, ctx, &i.thread_id).await?;
        }
        guard::check_consumed(tx.conn()).await?;
        tx.commit().await?;
        Ok(SendOutput {
            thread_id: Some(i.thread_id),
            message_id: Some(message_id),
            outbox_id,
            refused,
        })
    }
}

/// Whether a reply is an answer (D6): run by a person on their own
/// initiative (a human actor with no cause: an approved agent proposal runs
/// as the approver with the proposal as its cause), less than 24 hours after
/// the customer's last message. Exactly 24 hours is outside; a `last_in_at`
/// that does not read as a time is outside.
pub fn answer_window(
    kind: ActorKind,
    cause: Option<&str>,
    last_in_at: Option<&str>,
    now: DateTime<Utc>,
) -> bool {
    if kind != ActorKind::Human || cause.is_some() {
        return false;
    }
    let Some(last_in) = last_in_at.and_then(|t| DateTime::parse_from_rfc3339(t).ok()) else {
        return false;
    };
    now.signed_duration_since(last_in) < TimeDelta::hours(ANSWER_WINDOW_HOURS)
}

fn check_input(i: &ReplyInput) -> Result<(), CommandError> {
    let mut e = FieldErrors::default();
    if i.body.trim().is_empty() {
        e.insert("/body".into(), "minLength".into(), "empty".into());
    }
    if e.messages.is_empty() {
        Ok(())
    } else {
        Err(CommandError::Invalid(e))
    }
}

/// The thread and its row version, inside the write transaction.
pub(crate) async fn load(tx: &mut Tx, id: &str) -> Result<(Thread, i64), CommandError> {
    let row: Option<(String, i64)> =
        sqlx::query_as("SELECT data, version FROM channels_channels_thread WHERE id = ?")
            .bind(id)
            .fetch_optional(tx.conn())
            .await
            .map_err(anyhow::Error::from)?;
    let Some((data, version)) = row else {
        return Err(CommandError::EntityNotFound);
    };
    let thread = serde_json::from_str(&data).map_err(anyhow::Error::from)?;
    Ok((thread, version))
}

/// A sent reply puts a closed thread back to `open`; any other state stays.
async fn reopen(tx: &mut Tx, ctx: &Ctx, id: &str) -> Result<(), CommandError> {
    let (mut thread, version) = load(tx, id).await?;
    if thread.state != "closed" {
        return Ok(());
    }
    thread.state = "open".to_owned();
    update(tx, ctx, Thread::TYPE, id, &thread, version).await
}
