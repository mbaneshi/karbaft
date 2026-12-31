//! The lead follow-up (AI lane, package F): a lead that nobody answered gets
//! one drafted message, which the owner approves in the inbox before
//! anything is sent.
//!
//! The parts, in the order they run:
//! 1. [`SUBSCRIPTION`]: a day after `lead.created`, the kernel runs
//!    [`Due`] for that lead.
//! 2. [`Due`] looks at the lead. If it is still new and its form had the
//!    consent tick, it asks the engine for one run of the workflow
//!    [`WORKFLOW`] (`engine.run.start`, keyed by the lead, so a lead gets one
//!    run however often this is called). Otherwise nothing starts and no
//!    model is called.
//! 3. The run (the workflow file in `engine/`, on the role of the same name)
//!    calls [`Check`] again, reads the lead through `lead.read` (the page and
//!    the status, never the name or the number), and lets the model call
//!    [`Send`] with a text.
//! 4. [`Send`] is `Ask`: a model's call is parked as a proposal in the
//!    owner's inbox. Only on the owner's approval does it run, and it checks
//!    the lead once more before it queues the message.
//!
//! The workflow is off until a person switches it on (`engine.workflow.set`).

use crate::{Lead, LeadStatus};
use karb_core::sdk::{
    ActorKind, Audit, Autonomy, Column, Command, CommandError, Country, Ctx, Db, Entity,
    FieldErrors, Find, Lane, Once, Read, SideTable, SubscriptionDecl, Tx, Value, async_trait, at,
    country_in, json, local_mobile,
};
use karb_module_crm::direct;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::de::DeserializeOwned;

/// The workflow a follow-up runs, and the role it runs on.
pub const WORKFLOW: &str = "lead_follow_up";
/// The longest message, in characters (about four SMS parts in Persian).
pub const MAX_BODY: usize = 268;
/// How long a lead waits for a person before a follow-up is drafted.
const WAIT: std::time::Duration = std::time::Duration::from_secs(24 * 3600);
const MODULE: &str = "leads";

/// The leads a follow-up was asked for, one row each: when the module asked
/// the engine for the run, and when the message was queued. A message is
/// accepted only for a lead in this table, once. No personal data. A row goes
/// with its lead.
pub(crate) fn table() -> SideTable {
    SideTable::new("leads_follow_up")
        .shape(1)
        .key("lead", Column::Id)
        .required("asked_at", Column::Moment)
        .optional("sent_at", Column::Moment)
        .goes_with(Lead::TYPE)
}

pub(crate) const SUBSCRIPTION: SubscriptionDecl = SubscriptionDecl {
    name: "leads.follow_up",
    event: "lead.created",
    command: Due::NAME,
    delay: WAIT,
    perms: &["lead:system"],
};

fn other(e: impl Into<karb_core::sdk::anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

fn refuse(code: &str, message: &str) -> CommandError {
    CommandError::Invalid(FieldErrors::root(code, message.to_owned()))
}

fn no_visitors(ctx: &Ctx, name: &str) -> Result<(), CommandError> {
    if ctx.actor.kind == ActorKind::Visitor {
        return Err(CommandError::Forbidden {
            reason: format!("visitors may not run {name}"),
        });
    }
    Ok(())
}

/// The lead and its row version from a record's row, if it is readable.
fn lead_of(row: Option<Value>) -> Option<(Lead, i64)> {
    let row = row?;
    let version = row["version"].as_i64()?;
    Some((serde_json::from_value(row["data"].clone()).ok()?, version))
}

/// Why a lead gets no follow-up, or `None` when it still waits for one.
fn settled(lead: Option<&Lead>) -> Option<&'static str> {
    match lead {
        None => Some("gone"),
        Some(l) if l.status != LeadStatus::New => Some("answered"),
        Some(l) if !l.consent => Some("no_consent"),
        Some(_) => None,
    }
}

/// What a write and a read snapshot both give this file.
#[async_trait]
trait Store: std::marker::Send {
    /// The lead's row, as the kernel reads it.
    async fn lead_row(&mut self, id: &str) -> Result<Option<Value>, CommandError>;
    async fn leads(&mut self, find: &Find) -> Result<Vec<Value>, CommandError>;
    /// The lead's row in [`table`]: none when no follow-up was asked for it.
    async fn follow_up(&mut self, id: &str) -> Result<Option<Value>, CommandError>;
}

macro_rules! store {
    ($type:ty) => {
        #[async_trait]
        impl Store for $type {
            async fn lead_row(&mut self, id: &str) -> Result<Option<Value>, CommandError> {
                self.records().get(Lead::TYPE, id).await
            }
            async fn leads(&mut self, find: &Find) -> Result<Vec<Value>, CommandError> {
                self.records().find(Lead::TYPE, find).await
            }
            async fn follow_up(&mut self, id: &str) -> Result<Option<Value>, CommandError> {
                self.row(&table(), id).await
            }
        }
    };
}
store!(Tx);
store!(Read);

/// A follow-up is one per phone number, not one per request. Another request
/// from the same number that was answered, won or lost, or that already got
/// a follow-up, settles this one too.
async fn number_settled(
    db: &mut impl Store,
    id: &str,
    phone: &str,
    country: Country,
) -> Result<Option<&'static str>, CommandError> {
    let Some(mobile) = local_mobile(phone, country) else {
        return Ok(None);
    };
    // Stored forms differ (+98, spaces): narrow by the last ten digits, then
    // compare the normal form.
    let tail = &mobile[mobile.len().saturating_sub(10)..];
    for row in db.leads(&Find::all().phone_ends("phone", tail)).await? {
        let other_id = row["id"].as_str().unwrap_or_default();
        if other_id == id {
            continue;
        }
        let lead: Lead = serde_json::from_value(row["data"].clone()).map_err(other)?;
        if local_mobile(&lead.phone, country).as_deref() != Some(mobile.as_str()) {
            continue;
        }
        let sent = db.follow_up(other_id).await?;
        if lead.status != LeadStatus::New || sent.is_some_and(|r| !r["sent_at"].is_null()) {
            return Ok(Some("answered"));
        }
    }
    Ok(None)
}

/// A message is not queued this close to the quiet hours: it is delivered a
/// little after the approval, not at it.
const QUIET_MARGIN: std::time::Duration = std::time::Duration::from_secs(10 * 60);

/// What a subscription hands its command.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DueInput {
    pub entity_type: String,
    pub entity_id: String,
    pub event: String,
    pub at: String,
}

pub struct Due {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Due {
    const NAME: &'static str = "lead.followup.due";
    const DESCRIPTION: &'static str = "System only: a day after a lead arrived, asks the engine for one follow-up run for it if it is still new and its form had the consent tick. Sends nothing and calls no model itself.";
    const PERMISSION: &'static str = "lead:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = DueInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: DueInput) -> Result<Value, CommandError> {
        no_visitors(ctx, Self::NAME)?;
        let skipped = |why: &str| Ok(json!({ "asked": false, "skipped": why }));
        if input.entity_type != Lead::TYPE {
            return skipped("not_a_lead");
        }
        let id = input.entity_id.as_str();
        let mut tx = self.db.write(Self::NAME).await?;
        let lead = lead_of(tx.lead_row(id).await?);
        if let Some(why) = settled(lead.as_ref().map(|(l, _)| l)) {
            return skipped(why);
        }
        if let Some((l, _)) = &lead {
            let country = country_in(tx.conn()).await?;
            if let Some(why) = number_settled(&mut tx, id, &l.phone, country).await? {
                return skipped(why);
            }
        }
        // The engine keeps one run per (workflow, key): a second ask for the
        // same lead returns that run.
        // A site whose engine does not hold the workflow is skipped, not failed.
        let run = json!({ "workflow": WORKFLOW, "input": { "id": id },
                          "key": format!("lead:{id}"), "missing_ok": true });
        at(
            tx.conn(),
            ctx,
            MODULE,
            Once {
                key: &format!("followup:{id}"),
                command: "engine.run.start",
                input: &run,
                perms: &["engine:run"],
                at: ctx.clock.now(),
                lane: Lane::Default,
                // The run's key makes a second try safe: it returns the
                // run the first one started.
                attempts: 3,
            },
        )
        .await
        .map_err(other)?;
        let now = ctx.clock.now().to_rfc3339();
        tx.add_row(&table(), id, &[("asked_at", now.into())])
            .await?;
        tx.audit(
            ctx,
            Audit {
                entity_type: Lead::TYPE,
                entity_id: id,
                event: "lead.followup_due",
                changed: &[],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(json!({ "asked": true }))
    }
}

/// Takes a lead for a follow-up written without a model: the same rules as
/// [`Due`], without asking the engine for anything. The lead is then in the
/// follow-up table, so [`Send`] may write to it, once.
pub struct Claim {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Claim {
    const NAME: &'static str = "lead.followup.claim";
    const DESCRIPTION: &'static str = "System only: whether a lead may get a fixed follow-up (still new, consent ticked, number not answered, nothing sent) and, if so, notes that one was asked for. Sends nothing.";
    const PERMISSION: &'static str = "lead:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = CheckInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: CheckInput) -> Result<Value, CommandError> {
        no_visitors(ctx, Self::NAME)?;
        let no = json!({ "claimed": false });
        let id = input.id.as_str();
        let mut tx = self.db.write(Self::NAME).await?;
        let lead = lead_of(tx.lead_row(id).await?);
        let Some((lead, _)) = lead.filter(|(l, _)| settled(Some(l)).is_none()) else {
            return Ok(no);
        };
        let country = country_in(tx.conn()).await?;
        if number_settled(&mut tx, id, &lead.phone, country)
            .await?
            .is_some()
        {
            return Ok(no);
        }
        if let Some(row) = tx.row(&table(), id).await? {
            return Ok(json!({ "claimed": row["sent_at"].is_null() }));
        }
        let now = ctx.clock.now().to_rfc3339();
        tx.add_row(&table(), id, &[("asked_at", now.into())])
            .await?;
        tx.audit(
            ctx,
            Audit {
                entity_type: Lead::TYPE,
                entity_id: id,
                event: "lead.followup_due",
                changed: &[],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(json!({ "claimed": true }))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CheckInput {
    pub id: String,
}

pub struct Check {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Check {
    const NAME: &'static str = "lead.followup.check";
    const DESCRIPTION: &'static str = "Whether a lead still waits for a follow-up: it is new and its form had the consent tick. Returns {waiting} and nothing about the person. A lead that is gone does not wait.";
    const PERMISSION: &'static str = "lead:read";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    type Input = CheckInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: CheckInput) -> Result<Value, CommandError> {
        no_visitors(ctx, Self::NAME)?;
        let mut read = self.db.read().await?;
        let lead = lead_of(read.lead_row(&input.id).await?);
        let mut waiting = settled(lead.as_ref().map(|(l, _)| l)).is_none();
        if waiting && let Some((l, _)) = &lead {
            let country = country_in(read.conn()).await?;
            waiting = number_settled(&mut read, &input.id, &l.phone, country)
                .await?
                .is_none();
        }
        Ok(json!({ "waiting": waiting }))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SendInput {
    /// The lead to write to.
    pub id: String,
    /// The message, in the site's language, as plain text.
    pub body: String,
}

pub struct Send {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Send {
    const NAME: &'static str = "lead.followup.send";
    const DESCRIPTION: &'static str = "Send one short follow-up message by SMS to a lead that nobody has answered yet, and mark the lead as contacted. An assistant's call is not sent: it waits in the owner's inbox for approval. Refused for a lead that was answered, is gone, has no follow-up asked for it, or whose form had no consent tick; for a text with a link, a long number or no Persian; and whenever the outreach rules (quiet hours, daily cap, opt-out line, do-not-contact) hold it back.";
    const PERMISSION: &'static str = "lead:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = SendInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: SendInput) -> Result<Value, CommandError> {
        // A message goes out on a person's word only: the kernel parks an
        // assistant's call, and no job or other system actor sends one.
        if ctx.actor.kind != ActorKind::Human {
            return Err(CommandError::Forbidden {
                reason: format!("only a person may run {}", Self::NAME),
            });
        }
        let body = sendable(&input.body)?;
        let mut tx = self.db.write(Self::NAME).await?;
        let country = country_in(tx.conn()).await?;
        let (mut lead, version) = waiting(&mut tx, &input.id, country).await?;
        let later = json!({"to": &lead.phone, "body": body,
            "later_seconds": QUIET_MARGIN.as_secs()});
        let ran = tx.run(ctx, "crm.message.check", later).await?;
        if answered::<Result<String, String>>(ran)?.is_err_and(|code| code == "quiet_hours") {
            return Err(held("quiet_hours"));
        }
        // The one outreach path: quiet hours, the daily cap, the opt-out
        // line and do-not-contact are the CRM's, and this send counts there.
        let message = json!({"source": MODULE, "channel": "sms",
            "to": &lead.phone, "body": body});
        let ran = tx.run(ctx, "crm.message.send", message).await?;
        if let Err(code) = answered::<Result<String, String>>(ran)? {
            return Err(held(&code));
        }
        let now = ctx.clock.now().to_rfc3339();
        tx.set_row(&table(), &input.id, &[("sent_at", now.into())])
            .await?;
        lead.status = LeadStatus::Contacted;
        let data = serde_json::to_value(&lead).map_err(other)?;
        tx.update(ctx, Lead::TYPE, &input.id, data, version).await?;
        tx.audit(
            ctx,
            Audit {
                entity_type: Lead::TYPE,
                entity_id: &input.id,
                event: "lead.followup_sent",
                changed: &["status"],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(json!({ "queued": true }))
    }

    /// The same checks, and what approving would do. Only a person is shown
    /// whom the message goes to; an assistant learns the page alone.
    async fn dry_run(&self, ctx: &Ctx, input: SendInput) -> Result<Option<Value>, CommandError> {
        no_visitors(ctx, Self::NAME)?;
        let body = sendable(&input.body)?;
        let mut read = self.db.read().await?;
        let country = country_in(read.conn()).await?;
        let (lead, _) = waiting(&mut read, &input.id, country).await?;
        // What approving now would answer. A message the outreach rules
        // hold back is still shown, with the rule's code: the hour passes
        // and the owner can approve then.
        let mut checked =
            direct::check_sms(read.conn(), ctx.clock.now(), &lead.phone, body).await?;
        let soon = ctx.clock.now() + QUIET_MARGIN;
        if checked.is_ok()
            && direct::check_sms(read.conn(), soon, &lead.phone, body).await? == Err("quiet_hours")
        {
            checked = Err("quiet_hours");
        }
        let mut to = json!({ "page": lead.page });
        if ctx.actor.kind == ActorKind::Human {
            to["name"] = json!(lead.name);
        }
        let mut preview = json!({
            "before": { "status": "new" },
            "after": { "status": "contacted" },
            "sms": { "to": to, "characters": body.chars().count() },
        });
        match checked {
            Ok(text) => preview["sms"]["characters"] = json!(text.chars().count()),
            Err(code) => preview["held"] = json!(code),
        }
        Ok(Some(preview))
    }
}

/// A send the outreach rules hold back, by their own code (`quiet_hours`,
/// `cap_daily`, `do_not_contact`, `optout_missing`, ...). Nothing was
/// queued and the lead is unchanged: it can be approved again later.
/// What a CRM step answered.
fn answered<T: DeserializeOwned>(ran: Option<Value>) -> Result<T, CommandError> {
    let ran = ran.unwrap_or_default();
    serde_json::from_value(ran).map_err(other)
}

fn held(code: &str) -> CommandError {
    refuse(code, "the outreach rules do not allow this message now")
}

/// Endings that make a word an address even without a scheme.
const LINK_ENDINGS: [&str; 5] = [".ir", ".com", ".net", ".org", ".io"];

/// The message, trimmed, if it may be sent.
fn sendable(body: &str) -> Result<&str, CommandError> {
    let body = body.trim();
    if body.is_empty() || body.chars().count() > MAX_BODY {
        return Err(refuse(
            "body",
            &format!("the message is 1 to {MAX_BODY} characters"),
        ));
    }
    // Plain text only: a line break is the one control character an SMS takes.
    if body.chars().any(|c| c.is_control() && c != '\n') {
        return Err(refuse(
            "body_control",
            "the message holds a control character",
        ));
    }
    // No address to follow: the business did not write this text itself.
    let lower = body.to_lowercase();
    let has_address = ["://", "www.", "t.me/", "wa.me/", "@"]
        .iter()
        .any(|mark| lower.contains(mark))
        || lower.split(|c: char| c.is_whitespace()).any(|word| {
            LINK_ENDINGS.iter().any(|end| {
                word.trim_end_matches(|c: char| !c.is_ascii_alphanumeric())
                    .ends_with(end)
                    || word.contains(&format!("{end}/"))
            })
        });
    if has_address {
        return Err(refuse(
            "body_link",
            "the message holds a link or an address",
        ));
    }
    // Written for the site's visitors: a text with no Persian letter is not it.
    if !body.chars().any(|c| ('\u{0621}'..='\u{06CC}').contains(&c)) {
        return Err(refuse("body_language", "the message is not in Persian"));
    }
    // A long run of digits is a number to call or pay to that nobody checked.
    let mut run = 0;
    for c in body.chars() {
        run = if c.is_numeric() { run + 1 } else { 0 };
        if run >= 5 {
            return Err(refuse("body_number", "the message holds a long number"));
        }
    }
    Ok(body)
}

/// The lead and its row version, if it still waits for a follow-up.
async fn waiting(
    db: &mut impl Store,
    id: &str,
    country: Country,
) -> Result<(Lead, i64), CommandError> {
    let lead = lead_of(db.lead_row(id).await?);
    match (settled(lead.as_ref().map(|(l, _)| l)), lead) {
        (None, Some(lead)) => {
            // Only a lead the module itself asked a follow-up for, and once:
            // a call cannot pick some other lead.
            match db.follow_up(id).await? {
                None => Err(refuse("not_due", "no follow-up was asked for this lead")),
                Some(row) if !row["sent_at"].is_null() => {
                    Err(refuse("answered", "this lead was already answered"))
                }
                Some(_) => match number_settled(db, id, &lead.0.phone, country).await? {
                    None => Ok(lead),
                    Some(_) => Err(refuse("answered", "this number was already answered")),
                },
            }
        }
        (Some("answered"), _) => Err(refuse("answered", "this lead was already answered")),
        (Some("no_consent"), _) => {
            Err(refuse("no_consent", "this lead's form had no consent tick"))
        }
        _ => Err(refuse("gone", "this lead is no longer there")),
    }
}
