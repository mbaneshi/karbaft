//! One chat turn of the site agent. The agent reads pages and the business
//! brain directly; every write it asks for is simulated and queued into one
//! changeset for the owner to approve, never run (rulings S2-R2, S2-R3).
//! A change to a record whose type opted in (`Entity::AGENT_PROPOSES`) is
//! checked with the command's dry run and filed as a proposal when the turn
//! ends: it waits in the inbox with its preview, and nothing is written.
//! Everything sent to the model goes through one `Redactor` per turn; the
//! stored history is the restored text, because it is the owner's own data
//! (S2-R4). The event log gets counts only, never the text.
//! Every model call is metered (C1): a wallet hold of the price list's
//! estimate before it, the actual cost captured after, the hold released if
//! the call fails.
//! A turn whose caller can draw a view is also offered the two tools of
//! `answer.rs`, and its reply may carry a view (UI primitives stage 6b-3).

use super::answer::{self, Answer, TurnOptions};
use super::brain::{Brain, brain_prompt};
use super::telemetry::{self, ErrorCategory, InvStatus, Invocation};
use super::tools::{command_name, command_tools};
use crate::capability::{
    AiRequest, AiSender, CapabilityError, Message, Redactor, ToolCall, ToolSpec,
};
use crate::changeset::{Changesets, FieldErrorsAt, Op, SIMULATED_COMMANDS};
use crate::command::{Autonomy, CommandError, Commands, FieldErrors};
use crate::ctx::Ctx;
use crate::entity::{EntityDef, EntityStore};
use crate::eventlog::{self, NewEvent};
use crate::proposal::{Proposals, Provenance, Submitted, Why};
use crate::settings::SettingsStore;
use crate::wallet::{self, AI_CAPABILITY, WalletCtx, WalletError};
use anyhow::{Context, anyhow};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Weak};
use std::time::Instant;
use tokio::sync::{Mutex, OwnedMutexGuard};

/// Model calls per turn, at most.
pub const MAX_MODEL_CALLS: usize = 6;

/// The reply when the model is still calling tools after `MAX_MODEL_CALLS`.
pub const CAPPED_REPLY: &str = "کار را تا همین‌جا آماده کردم؛ پیشنهاد را بررسی کنید.";

/// The changeset summary is the reply, cut to this many characters.
const SUMMARY_CHARS: usize = 200;

/// The origin of the proposals a turn files.
pub const ASSISTANT_ORIGIN: &str = "assistant";

/// Added to the reply when some record changes could not be filed at the
/// end of the turn; `{n}` is how many, in Persian digits.
fn not_queued_note(n: usize) -> String {
    format!(
        "\n\n{} تغییر در صف تأیید ثبت نشد؛ دوباره بخواهید.",
        crate::jalali::persian_digits(&n.to_string())
    )
}

/// Record changes the assistant may propose: the proposal store, and the
/// record types that opted in, by type.
#[derive(Clone)]
pub struct RecordProposals {
    pub proposals: Proposals,
    pub defs: BTreeMap<String, Arc<EntityDef>>,
}

const INSTRUCTIONS: &str = "You are the site assistant of a small Iranian business. \
Always reply in Persian. \
Change the site only through the tools; never claim a change you did not make with a tool. \
Read a page (read__page) before editing it. \
Edit a page with page__change: a list of operations (add, remove, move, set, style, variant, bind, on, unwrap, wrap, pin, detach) \
applied in order; every section and block has an id in read__page, and the page itself is the \
parent with the empty id. Put all edits to one page in one page__change call. \
Style values are named steps, never sizes: a section takes gap, width, hide_below and \
hide_from, a block takes space_after, hide_below and hide_from; the site decides how large each \
step is. \
Any block may also take enter (fade, rise, zoom) and hover (lift, glow), named motion steps the \
site sizes; add motion only when the owner asks for it, and say that visitors who turned motion \
off will not see it. \
A block that reads data (the latest posts, the shop's products) may carry bind {from, where, limit}: \
from is the source its catalogue entry names, where filters on the names the source lists, limit is \
at most the source's maximum; you never see what a binding reads. \
A form may carry on.submit {command, input}: command is <target>.intake of the form's own target, \
input maps an intake field to {{form.<field>}} for a field the form posts; page and consent are set \
by the site. \
When the site's page builder is on, a section may also hold stack, grid and box containers, which \
hold blocks and other containers: wrap {ids, node} puts sibling blocks into a new empty container \
and unwrap {id} puts a container's blocks in its place; a container's direction, columns, align, \
justify and pad take a step or {base, tablet, desktop}; when the builder is off, adding a \
container is refused with layout.off: tell the owner it can be turned on in the settings. \
The site may have pieces, listed in x-compositions: place one with add {node: {id, type, version, \
props, children}}, where each children entry is a slot {type: slot, props: {name}, children: \
[blocks]}; pin {id, version} moves one use to another version, detach {id} turns a use into the \
page's own blocks, and composition.save proposes a new piece or a new version. A new version \
changes no page until the owner approves a pin for each use. Prices, counts and stock are never \
written as text: show them by binding a grid or stack to a source ({from, where, limit}) whose one \
child shows {{item.<field>}}. \
Some blocks also have a version 2 built from layout primitives with the same props (x-compositions \
entries with twin: true): add one with version 2, or convert a stored block with pin {id, version: \
2}; pin {id, version: 1} puts it back to its template. Never convert a block the owner did not ask about. \
Every edit you make is queued for the owner's approval and is not live until the owner \
approves it; say so in your reply. \
Page versions are handled for you: do not send a version.";

/// Commands whose `version` the loop sets from the queued chain, and the
/// input field naming their page.
const PAGE_OPS: [(&str, &str); 4] = [
    ("page.change", "page_id"),
    ("page.set_block", "page_id"),
    ("page.add_block", "page_id"),
    ("page.update", "id"),
];

fn page_key(command: &str) -> Option<&'static str> {
    PAGE_OPS
        .iter()
        .find(|(c, _)| *c == command)
        .map(|(_, k)| *k)
}

#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    /// Every ai provider failed over (`agent.unavailable`).
    #[error("ai unavailable: {0}")]
    Unavailable(String),
    /// No ai provider is configured (`capability.missing`).
    #[error("missing capability: ai")]
    Missing,
    /// No conversation with this id belongs to the caller
    /// (`agent.conversation_not_found`).
    #[error("conversation not found")]
    ConversationNotFound,
    /// The wallet cannot cover the next model call
    /// (`wallet.insufficient_funds`).
    #[error("insufficient funds: needed {needed_rial} rial, available {available_rial} rial")]
    InsufficientFunds {
        needed_rial: i64,
        available_rial: i64,
    },
    /// A turn with this caller and `turn_ref` is still running
    /// (`agent.turn_in_progress`).
    #[error("turn in progress")]
    TurnInProgress,
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl From<CapabilityError> for AgentError {
    fn from(e: CapabilityError) -> AgentError {
        match e {
            CapabilityError::Unavailable(d) => AgentError::Unavailable(d),
            CapabilityError::Quota => AgentError::Unavailable("quota exhausted".into()),
            CapabilityError::Auth => AgentError::Unavailable("credentials rejected".into()),
            CapabilityError::InvalidRecipient => {
                AgentError::Other(anyhow!("ai provider: invalid recipient"))
            }
            CapabilityError::Other(e) => AgentError::Other(e),
        }
    }
}

impl From<WalletError> for AgentError {
    fn from(e: WalletError) -> AgentError {
        match e {
            WalletError::InsufficientFunds {
                needed_rial,
                available_rial,
            } => AgentError::InsufficientFunds {
                needed_rial,
                available_rial,
            },
            WalletError::Other(e) => AgentError::Other(e.context("wallet")),
        }
    }
}

/// One lock per conversation, so turns on it run one after another.
#[derive(Clone, Default)]
pub struct ConversationLocks(Arc<std::sync::Mutex<HashMap<String, Weak<Mutex<()>>>>>);

impl ConversationLocks {
    async fn lock(&self, id: &str) -> OwnedMutexGuard<()> {
        let m = {
            let mut map = self.0.lock().expect("conversation locks");
            map.retain(|_, w| w.strong_count() > 0);
            match map.get(id).and_then(Weak::upgrade) {
                Some(m) => m,
                None => {
                    let m = Arc::new(Mutex::new(()));
                    map.insert(id.to_owned(), Arc::downgrade(&m));
                    m
                }
            }
        };
        m.lock_owned().await
    }
}

#[derive(Clone)]
pub struct AgentDeps {
    pub pool: SqlitePool,
    pub ai: AiSender,
    pub commands: Arc<Commands>,
    pub changesets: Changesets,
    pub settings: Arc<SettingsStore>,
    pub entities: EntityStore,
    /// The `page` entity; `None` without the site module (no page tools).
    pub page: Option<Arc<EntityDef>>,
    pub locks: ConversationLocks,
    /// `[wallet.prices]` from the site config; `None` uses the operator's
    /// stored list or the defaults (see [`wallet::prices`]).
    pub config_prices: Option<Arc<wallet::PriceList>>,
    /// `None`: the turn offers no record tools.
    pub records: Option<RecordProposals>,
}

impl AgentDeps {
    pub fn new(
        pool: SqlitePool,
        ai: AiSender,
        commands: Arc<Commands>,
        changesets: Changesets,
        settings: Arc<SettingsStore>,
        entities: EntityStore,
        page: Option<Arc<EntityDef>>,
    ) -> AgentDeps {
        AgentDeps {
            pool,
            ai,
            commands,
            changesets,
            settings,
            entities,
            page,
            locks: ConversationLocks::default(),
            config_prices: None,
            records: None,
        }
    }

    /// Lets the assistant propose changes to the record types that opted in
    /// (`Entity::AGENT_PROPOSES`); types that did not are left out.
    pub fn with_record_proposals(
        mut self,
        proposals: Proposals,
        defs: Vec<Arc<EntityDef>>,
    ) -> AgentDeps {
        self.records = Some(RecordProposals {
            proposals,
            defs: defs
                .into_iter()
                .filter(|d| d.agent_proposes)
                .map(|d| (d.type_.clone(), d))
                .collect(),
        });
        self
    }

    /// The prices from the site config file, which take precedence.
    pub fn with_config_prices(mut self, prices: Option<wallet::PriceList>) -> AgentDeps {
        self.config_prices = prices.map(Arc::new);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnOutcome {
    pub conversation_id: String,
    pub reply: String,
    pub changeset_id: Option<String>,
    /// The proposals this turn filed for record changes, in the order asked.
    pub proposal_ids: Vec<String>,
    /// The view the reply carries: the root node of the checked tree.
    pub view: Option<Value>,
}

/// The person a turn acts for: the human behind an `Actor::agent_for` sub.
fn owner_of(ctx: &Ctx) -> &str {
    ctx.actor
        .sub
        .strip_prefix("agent:")
        .unwrap_or(&ctx.actor.sub)
}

/// The stored messages of `owner`'s conversation `id`, oldest first; `None`
/// when it does not exist or belongs to someone else.
pub async fn conversation(
    pool: &SqlitePool,
    owner: &str,
    id: &str,
) -> anyhow::Result<Option<Vec<Message>>> {
    let all = conversation_with_views(pool, owner, id).await?;
    Ok(all.map(|rows| rows.into_iter().map(|(m, _)| m).collect()))
}

/// [`conversation`], each message with the view its reply carries: the
/// stored tree, if it still passes today's check.
pub async fn conversation_with_views(
    pool: &SqlitePool,
    owner: &str,
    id: &str,
) -> anyhow::Result<Option<Vec<(Message, Option<Value>)>>> {
    let rows: Vec<(String, String, Option<String>)> = sqlx::query_as(
        "SELECT owner, content, view FROM agent_message WHERE conversation_id = ? ORDER BY seq",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    if rows.is_empty() || rows.iter().any(|(o, _, _)| o != owner) {
        return Ok(None);
    }
    rows.iter()
        .map(|(_, c, v)| {
            let message = serde_json::from_str(c).context("stored agent message corrupt")?;
            Ok((message, v.as_deref().and_then(answer::still_valid)))
        })
        .collect::<anyhow::Result<_>>()
        .map(Some)
}

/// What one turn offers the model.
struct Toolbox {
    specs: Vec<ToolSpec>,
    /// Read tools offered (`read__pages`, ...).
    reads: BTreeSet<&'static str>,
    /// Commands offered, by command name.
    commands: BTreeSet<String>,
    /// Record writes offered (`<type>.create`, `<type>.update`): proposed, never queued in the changeset.
    records: BTreeSet<String>,
}

impl Toolbox {
    /// True when `name` is one of the tools this turn offered.
    fn offers(&self, name: &str) -> bool {
        self.specs.iter().any(|s| s.name == name)
    }
}

fn object(properties: Value, required: &[&str]) -> Value {
    json!({"type": "object", "properties": properties, "required": required})
}

fn toolbox(deps: &AgentDeps, ctx: &Ctx) -> Toolbox {
    let mut specs = Vec::new();
    let mut reads = BTreeSet::new();
    if deps.page.is_some() && ctx.actor.can("page:read") {
        specs.push(ToolSpec {
            name: "read__pages".into(),
            description: "List the site's pages: id, slug, title and version.".into(),
            parameters: object(json!({}), &[]),
        });
        specs.push(ToolSpec {
            name: "read__page".into(),
            description: "Read one page in full: its blocks and their props.".into(),
            parameters: object(json!({"id": {"type": "string"}}), &["id"]),
        });
        reads.extend(["read__pages", "read__page"]);
    }
    if ctx.actor.can("settings:read") {
        specs.push(ToolSpec {
            name: "read__brain".into(),
            description: "Read the business profile: services, area, hours, tone, FAQs.".into(),
            parameters: object(json!({}), &[]),
        });
        reads.insert("read__brain");
    }
    let list = deps.commands.list_for(&ctx.actor);
    let mut commands = BTreeSet::new();
    let mut records = BTreeSet::new();
    for mut spec in command_tools(&list) {
        let command = command_name(&spec.name);
        if proposes(deps, &command) {
            // The loop fills the version of the row an update names.
            if command.ends_with(".update") {
                without_version(&mut spec.parameters);
            }
            without_form_hints(&mut spec.parameters);
            records.insert(command);
            specs.push(spec);
            continue;
        }
        // Only what the changeset preview can show (`SIMULATED_COMMANDS`).
        if !SIMULATED_COMMANDS.contains(&command.as_str()) {
            continue;
        }
        if page_key(&command).is_some() {
            without_version(&mut spec.parameters);
        }
        commands.insert(command);
        specs.push(spec);
    }
    Toolbox {
        specs,
        reads,
        commands,
        records,
    }
}

/// True for `<type>.create` and `<type>.update` of a record type that opted in.
fn proposes(deps: &AgentDeps, command: &str) -> bool {
    let Some(records) = &deps.records else {
        return false;
    };
    command.split_once('.').is_some_and(|(type_, verb)| {
        matches!(verb, "create" | "update") && records.defs.contains_key(type_)
    })
}

/// The loop owns page versions, so the model is not asked for one.
fn without_version(params: &mut Value) {
    if let Some(p) = params.get_mut("properties").and_then(Value::as_object_mut) {
        p.remove("version");
    }
    if let Some(r) = params.get_mut("required").and_then(Value::as_array_mut) {
        r.retain(|v| v != "version");
    }
}

/// What only the dashboard's form reads in a record's schema. A model is
/// given the fields, their types, limits and labels, not how the form lays
/// them out or the examples it shows a person.
const FORM_ONLY: &[&str] = &[
    "x-hint",
    "x-widget",
    "x-order",
    "x-icon",
    "x-section",
    "x-menu",
    "x-menu-order",
    "x-menu-advanced",
    "x-show-when",
];

/// Removes the form-only keywords from a schema, at every depth.
fn without_form_hints(schema: &mut Value) {
    match schema {
        Value::Object(o) => {
            o.retain(|k, _| !FORM_ONLY.contains(&k.as_str()));
            o.values_mut().for_each(without_form_hints);
        }
        Value::Array(a) => a.iter_mut().for_each(without_form_hints),
        _ => {}
    }
}

fn tool_error(message: &str) -> String {
    json!({ "error": message }).to_string()
}

fn simulation_error(e: &FieldErrorsAt) -> String {
    json!({"error": "the edit was not queued", "errors": field_errors(&e.errors)}).to_string()
}

/// Field errors as the model reads them: `{pointer: {code, message}}`.
pub(super) fn field_errors(errors: &FieldErrors) -> Value {
    let map: serde_json::Map<String, Value> = errors
        .codes
        .iter()
        .map(|(ptr, code)| {
            (
                ptr.clone(),
                json!({"code": code, "message": errors.messages[ptr]}),
            )
        })
        .collect();
    Value::Object(map)
}

/// A record change the model asked for: checked now with the command's dry
/// run, so the model sees a refusal and can correct it; filed when the turn
/// ends. An update gets the version of the row it names.
async fn record_tool(
    deps: &AgentDeps,
    ctx: &Ctx,
    proposed: &mut Vec<Op>,
    command: String,
    mut input: Value,
) -> anyhow::Result<String> {
    let Some(records) = &deps.records else {
        return Ok(tool_error("unknown tool"));
    };
    // Only a write that needs a person is proposed: a command an agent could
    // run itself is never taken here.
    if deps.commands.autonomy(&command) != Some(Autonomy::Ask) {
        return Ok(tool_error("this change cannot be proposed"));
    }
    // The queue has a cap: a call that would not fit is refused now, so the
    // model can say so, and not after the turn was billed.
    let room = records.proposals.room(ASSISTANT_ORIGIN).await?;
    if proposed.len() >= room as usize {
        return Ok(tool_error(
            "too many changes are waiting for the owner; this one was not queued",
        ));
    }
    if let Some((type_, "update")) = command.split_once('.')
        && let Some(def) = records.defs.get(type_)
        && let Some(id) = input.get("id").and_then(Value::as_str)
    {
        let stored = deps.entities.get(def, id).await?;
        input["version"] = json!(stored.and_then(|row| row["version"].as_i64()).unwrap_or(0));
    }
    Ok(
        match deps.commands.dry_run(ctx, &command, input.clone()).await {
            Ok(Some(_)) => {
                proposed.push(Op { command, input });
                "queued for owner approval".to_owned()
            }
            Ok(None) => tool_error("this change cannot be proposed"),
            Err(CommandError::Invalid(errors)) => {
                json!({"error": "the change was not queued", "errors": field_errors(&errors)})
                    .to_string()
            }
            Err(e) => json!({"error": "the change was not queued", "code": e.code()}).to_string(),
        },
    )
}

/// The `version` the next op on `page_id` must carry: the stored version
/// plus one per op already queued on that page (what simulation expects).
async fn chain_version(deps: &AgentDeps, draft: &[Op], page_id: &str) -> anyhow::Result<i64> {
    let Some(def) = deps.page.as_deref() else {
        return Ok(0);
    };
    let stored = deps
        .entities
        .get(def, page_id)
        .await?
        .and_then(|row| row["version"].as_i64())
        .unwrap_or(0);
    let queued = draft
        .iter()
        .filter(|op| {
            page_key(&op.command)
                .is_some_and(|k| op.input.get(k).and_then(Value::as_str) == Some(page_id))
        })
        .count();
    Ok(stored + i64::try_from(queued)?)
}

async fn read_tool(deps: &AgentDeps, name: &str, args: &Value) -> anyhow::Result<String> {
    match name {
        "read__pages" => {
            let def = deps.page.as_deref().context("no page entity")?;
            let list = deps.entities.list(def, None, None, 200).await?;
            let pages: Vec<Value> = list["items"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|p| {
                    json!({"id": p["id"], "slug": p["data"]["slug"], "title": p["data"]["title"],
                           "version": p["version"]})
                })
                .collect();
            Ok(Value::Array(pages).to_string())
        }
        "read__page" => {
            let def = deps.page.as_deref().context("no page entity")?;
            let Some(id) = args.get("id").and_then(Value::as_str) else {
                return Ok(tool_error("id is required"));
            };
            Ok(match deps.entities.get(def, id).await? {
                Some(mut row) => {
                    // Every section's id, so page__change can name it.
                    crate::site::node::fill_section_ids(&mut row["data"]["doc"]);
                    row.to_string()
                }
                None => tool_error("no page with this id"),
            })
        }
        "read__brain" => {
            let (value, _) = deps
                .settings
                .get(<Brain as crate::settings::SettingsGroup>::GROUP)
                .await
                .map_err(|e| anyhow!("{e}"))?;
            Ok(value.to_string())
        }
        other => Err(anyhow!("not a read tool: {other}")),
    }
}

/// Runs one tool call; the result is what goes back to the model.
async fn run_tool(
    deps: &AgentDeps,
    ctx: &Ctx,
    tools: &Toolbox,
    draft: &mut Vec<Op>,
    proposed: &mut Vec<Op>,
    call: &ToolCall,
) -> anyhow::Result<String> {
    let command = command_name(&call.name);
    let is_read = tools.reads.contains(call.name.as_str());
    let is_record = tools.records.contains(&command);
    if !is_read && !is_record && !tools.commands.contains(&command) {
        return Ok(tool_error("unknown tool"));
    }
    let raw = call.arguments.trim();
    let args = if raw.is_empty() {
        json!({})
    } else {
        match serde_json::from_str::<Value>(raw) {
            Ok(v @ Value::Object(_)) => v,
            _ => return Ok(tool_error("arguments must be a JSON object")),
        }
    };
    if is_read {
        return read_tool(deps, &call.name, &args).await;
    }
    if is_record {
        return record_tool(deps, ctx, proposed, command, args).await;
    }
    let mut input = args;
    if let Some(key) = page_key(&command)
        && let Some(page_id) = input.get(key).and_then(Value::as_str).map(str::to_owned)
    {
        input["version"] = json!(chain_version(deps, draft, &page_id).await?);
    }
    draft.push(Op { command, input });
    Ok(match deps.changesets.simulate(draft).await {
        Ok(_) => "queued for owner approval".to_owned(),
        Err(e) => {
            draft.pop();
            simulation_error(&e)
        }
    })
}

fn system_prompt(brain: &Brain) -> String {
    let profile = brain_prompt(brain);
    if profile.is_empty() {
        format!("{INSTRUCTIONS}\n\nThe business profile is still empty.")
    } else {
        format!("{INSTRUCTIONS}\n\nBusiness profile:\n{profile}")
    }
}

/// One turn: `ctx` is the agent actor (`Actor::agent_for` the owner).
pub async fn run_turn(
    deps: &AgentDeps,
    ctx: &Ctx,
    conversation_id: Option<&str>,
    text: &str,
) -> Result<TurnOutcome, AgentError> {
    run_turn_with(deps, ctx, conversation_id, text, TurnOptions::default()).await
}

/// [`run_turn`] for a caller that says what it can do with the reply:
/// `options.views` offers the turn the tools that put a view under it.
pub async fn run_turn_with(
    deps: &AgentDeps,
    ctx: &Ctx,
    conversation_id: Option<&str>,
    text: &str,
    options: TurnOptions,
) -> Result<TurnOutcome, AgentError> {
    if !deps.ai.has_provider() {
        return Err(AgentError::Missing);
    }
    let continuing = conversation_id.is_some();
    let conversation_id = conversation_id.map_or_else(|| ctx.ids.new_id(), str::to_owned);
    // The dashboard's chat: the text is the signed-in person's own.
    run_turn_inner(
        deps,
        ctx,
        continuing,
        conversation_id,
        text,
        None,
        Provenance::Internal,
        options,
    )
    .await
}

/// One turn sent by an external client that may deliver the same message
/// twice. `turn_ref` is the client's id for the message; with the caller it
/// forms the key `"{owner}:{turn_ref}"`, which is also the turn's id (hold
/// refs `ai:{key}:{n}`, `ai_invocation.turn_ref`). The same key again
/// returns the stored outcome when the first turn is done (no model call, no
/// charge, nothing stored) and `TurnInProgress` while it still runs. A
/// failed turn deletes its record, so the same `turn_ref` can be retried.
///
/// A replay returns the first outcome whatever `conversation_id` or `text`
/// it carries: the same key is the same message.
///
/// Known window: if `store` fails after the changeset was proposed, the
/// record is deleted and a retry with the same `turn_ref` may propose a
/// second changeset. That is money-safe (every model call is billed once
/// per hold), and the first changeset stays `proposed` for review on the
/// dashboard.
pub async fn run_bot_turn(
    deps: &AgentDeps,
    ctx: &Ctx,
    conversation_id: Option<&str>,
    text: &str,
    turn_ref: &str,
) -> Result<TurnOutcome, AgentError> {
    if !deps.ai.has_provider() {
        return Err(AgentError::Missing);
    }
    let key = format!("{}:{turn_ref}", owner_of(ctx));
    let conversation = match claim(deps, ctx, &key, conversation_id).await? {
        Claim::Replay(outcome) => return Ok(outcome),
        Claim::InProgress => return Err(AgentError::TurnInProgress),
        Claim::New(conversation) => conversation,
    };
    let mut guard = RunningGuard {
        pool: deps.pool.clone(),
        key: Some(key.clone()),
    };
    let result = run_turn_inner(
        deps,
        ctx,
        conversation_id.is_some(),
        conversation,
        text,
        Some(&key),
        // The bot's turn comes from the owner's linked chat.
        Provenance::Internal,
        // A chat client shows text only: the turn is offered no view tool.
        TurnOptions::default(),
    )
    .await;
    guard.key = None;
    if result.is_err() {
        // Every failure after the claim ends here. Best effort: a row left
        // behind only makes this `turn_ref` answer `TurnInProgress`.
        clear_running(&deps.pool, &key).await;
    }
    result
}

/// Deletes the `running` row of `key`; never touches a `done` row.
async fn clear_running(pool: &SqlitePool, key: &str) {
    if let Err(e) = sqlx::query("DELETE FROM bot_turn WHERE key = ? AND state = 'running'")
        .bind(key)
        .execute(pool)
        .await
    {
        tracing::warn!(error = %e, "bot turn record not cleared");
    }
}

/// Clears a claimed turn's `running` row when the turn never returns: it
/// panicked or its future was dropped. `run_bot_turn` disarms it (sets
/// `key` to `None`) once the turn returns. `Drop` cannot await, so the
/// delete is spawned on the current runtime.
struct RunningGuard {
    pool: SqlitePool,
    key: Option<String>,
}

impl Drop for RunningGuard {
    fn drop(&mut self) {
        let Some(key) = self.key.take() else {
            return;
        };
        match tokio::runtime::Handle::try_current() {
            Ok(rt) => {
                let pool = self.pool.clone();
                rt.spawn(async move { clear_running(&pool, &key).await });
            }
            Err(_) => tracing::warn!("bot turn record not cleared: no runtime"),
        }
    }
}

enum Claim {
    /// This call owns the turn; it runs on this conversation id.
    New(String),
    /// The turn is done: its stored outcome.
    Replay(TurnOutcome),
    InProgress,
}

/// Finds or claims the `bot_turn` row for `key` in one immediate
/// transaction, so two deliveries of one message cannot both claim it.
async fn claim(
    deps: &AgentDeps,
    ctx: &Ctx,
    key: &str,
    conversation_id: Option<&str>,
) -> Result<Claim, AgentError> {
    let mut tx = deps
        .pool
        .begin_with("BEGIN IMMEDIATE")
        .await
        .context("claiming the bot turn")?;
    let found: Option<(String, String, Option<i64>, Option<String>)> = sqlx::query_as(
        "SELECT conversation_id, state, reply_seq, changeset_id FROM bot_turn WHERE key = ?",
    )
    .bind(key)
    .fetch_optional(&mut *tx)
    .await
    .context("reading the bot turn")?;
    let Some((conversation, state, reply_seq, changeset_id)) = found else {
        let conversation = conversation_id.map_or_else(|| ctx.ids.new_id(), str::to_owned);
        let claimed = sqlx::query(
            "INSERT INTO bot_turn (key, conversation_id, state, at) VALUES (?, ?, 'running', ?)
             ON CONFLICT (key) DO NOTHING",
        )
        .bind(key)
        .bind(&conversation)
        .bind(crate::clock::to_db(ctx.clock.now()))
        .execute(&mut *tx)
        .await
        .context("claiming the bot turn")?
        .rows_affected();
        tx.commit().await.context("claiming the bot turn")?;
        return Ok(if claimed == 1 {
            Claim::New(conversation)
        } else {
            Claim::InProgress
        });
    };
    tx.commit().await.context("reading the bot turn")?;
    if state != "done" {
        return Ok(Claim::InProgress);
    }
    let seq = reply_seq.context("done bot turn without a reply")?;
    let stored: Option<(String, String)> = sqlx::query_as(
        "SELECT owner, content FROM agent_message WHERE conversation_id = ? AND seq = ?",
    )
    .bind(&conversation)
    .bind(seq)
    .fetch_optional(&deps.pool)
    .await
    .context("reading the stored reply")?;
    // The key already holds the caller; the owner check is a second lock.
    // A reply removed by retention reads as a conversation that is gone.
    let Some((_, content)) = stored.filter(|(o, _)| o == owner_of(ctx)) else {
        return Err(AgentError::ConversationNotFound);
    };
    let reply: Message = serde_json::from_str(&content).context("stored agent message corrupt")?;
    // The turn keyed its proposals `<key>:<n>`: the same ones are found again.
    let proposal_ids = match &deps.records {
        Some(records) => records
            .proposals
            .ids_by_key_prefix(ASSISTANT_ORIGIN, &format!("{key}:"))
            .await
            .context("reading the turn's proposals")?,
        None => Vec::new(),
    };
    Ok(Claim::Replay(TurnOutcome {
        conversation_id: conversation,
        reply: reply.content,
        changeset_id,
        proposal_ids,
        view: None,
    }))
}

/// The first call index not yet used by an earlier attempt of turn `key`:
/// one past the highest `n` among its holds and its telemetry rows. The
/// numbering can have gaps (a refused hold uses an index and leaves a
/// telemetry row but no hold), so the holds are read by their highest index,
/// never counted. Only refs that are exactly `ai:{key}:` plus digits count,
/// so key `a:1` never sees the holds of key `a:1:x`.
async fn next_call_index(pool: &SqlitePool, key: &str) -> anyhow::Result<i64> {
    let prefix = format!("ai:{key}:");
    let holds: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(CAST(substr(ref, length(?1) + 1) AS INTEGER)) + 1, 0)
         FROM wallet_hold
         WHERE substr(ref, 1, length(?1)) = ?1
           AND substr(ref, length(?1) + 1) <> ''
           AND substr(ref, length(?1) + 1) NOT GLOB '*[^0-9]*'",
    )
    .bind(&prefix)
    .fetch_one(pool)
    .await?;
    let rows: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(call_index) + 1, 0) FROM ai_invocation WHERE turn_ref = ?",
    )
    .bind(key)
    .fetch_one(pool)
    .await?;
    Ok(holds.max(rows))
}

/// The turn itself. `bot_key` is set for [`run_bot_turn`]: it is the turn's
/// id, and the stored messages mark its `bot_turn` row done.
#[allow(clippy::too_many_arguments)]
async fn run_turn_inner(
    deps: &AgentDeps,
    ctx: &Ctx,
    continuing: bool,
    conversation_id: String,
    text: &str,
    bot_key: Option<&str>,
    // What the proposals this turn files say about where the request came
    // from. A new entry point that carries outside content passes `Untrusted`.
    provenance: Provenance,
    options: TurnOptions,
) -> Result<TurnOutcome, AgentError> {
    let owner = owner_of(ctx);
    let _one_at_a_time = deps.locks.lock(&conversation_id).await;
    // Only an existing conversation of the caller's can be continued; a new
    // one always gets a fresh id.
    let prior = if continuing {
        conversation_with_views(&deps.pool, owner, &conversation_id)
            .await?
            .ok_or(AgentError::ConversationNotFound)?
    } else {
        Vec::new()
    };
    // The conversation's latest view that still passes: what a follow-up changes.
    let last = prior.iter().rev().find_map(|(_, view)| view.clone());
    let last = last.and_then(|view| serde_json::from_value(view).ok());
    let prior = prior.into_iter().map(|(message, _)| message);

    let brain: Brain = deps.settings.get_typed().await?;
    let mut prompt = system_prompt(&brain);
    let mut tools = toolbox(deps, ctx);
    // A caller that can draw a view: the two view tools and their sentences.
    let mut answer = options.views.map(|choices| Answer::new(choices, last));
    if answer.is_some() {
        tools.specs.extend(Answer::specs());
        prompt = format!("{prompt}\n\n{}", answer::INSTRUCTIONS);
    }
    let mut context = vec![Message::system(&prompt)];
    context.extend(prior);
    let (prices, _) = wallet::prices(&deps.pool, deps.config_prices.as_deref()).await?;
    let purse = WalletCtx::new(&deps.pool, ctx);
    let turn_ref = bot_key.map_or_else(|| ctx.ids.new_id(), str::to_owned);
    // A retried bot turn reuses its id, so its calls continue the numbering
    // of the failed attempts: a hold ref is never reused (a reused ref would
    // return the old, settled hold and the call would go unbilled).
    let first_call = match bot_key {
        Some(key) => next_call_index(&deps.pool, key).await?,
        None => 0,
    };

    let mut new = vec![Message::user(text)];
    let mut redactor = Redactor::default();
    let mut draft: Vec<Op> = Vec::new();
    let mut proposed: Vec<Op> = Vec::new();
    let mut model_calls = 0;
    let mut tool_calls = 0;
    let mut reply = None;
    while model_calls < MAX_MODEL_CALLS {
        let messages = context.iter().chain(&new).cloned().collect();
        let call_index = first_call + i64::try_from(model_calls).unwrap_or(i64::MAX);
        let failed = |category, latency_ms| {
            Invocation::failed(
                &turn_ref,
                call_index,
                &conversation_id,
                owner,
                &ctx.actor.sub,
                category,
                latency_ms,
            )
        };
        let held = match wallet::hold(
            &purse,
            AI_CAPABILITY,
            &format!("ai:{turn_ref}:{call_index}"),
            prices.ai_hold_rial,
        )
        .await
        {
            Ok(held) => held,
            Err(e) => {
                if matches!(e, WalletError::InsufficientFunds { .. }) {
                    note(deps, ctx, &failed(ErrorCategory::InsufficientFunds, None)).await;
                }
                return Err(e.into());
            }
        };
        let started = Instant::now();
        let resp = match deps
            .ai
            .complete(
                AiRequest {
                    messages,
                    tools: tools.specs.clone(),
                    ..Default::default()
                },
                &mut redactor,
            )
            .await
        {
            Ok(resp) => resp,
            Err(e) => {
                let latency = i64::try_from(started.elapsed().as_millis()).ok();
                // A failed release is not fatal: the expiry task frees it.
                let _ = wallet::release(&purse, held).await;
                note(deps, ctx, &failed(ErrorCategory::from(&e), latency)).await;
                return Err(e.into());
            }
        };
        let latency_ms = i64::try_from(started.elapsed().as_millis()).ok();
        let usage = resp.usage.as_ref();
        let list_price_rial = prices.ai_charge(usage);
        let mut row = Invocation {
            provider: usage.map(|u| u.provider.clone()),
            model: usage.map(|u| u.model.clone()),
            prompt_tokens: usage.map(|u| u.prompt_tokens),
            completion_tokens: usage.map(|u| u.completion_tokens),
            estimated_cost_rial: usage.and_then(|u| u.cost_rial),
            list_price_rial,
            latency_ms,
            status: InvStatus::Ok,
            error_category: None,
            // Only names the turn offered: anything else is free text
            // chosen by the model and is kept as "unknown".
            tool_call_names: resp
                .tool_calls
                .iter()
                .map(|c| {
                    if tools.offers(&c.name) {
                        c.name.clone()
                    } else {
                        "unknown".to_owned()
                    }
                })
                .collect(),
            ..failed(ErrorCategory::Other, None)
        };
        let captured = wallet::capture(
            &purse,
            held,
            list_price_rial,
            "token",
            usage.map_or(0.0, |u| (u.prompt_tokens + u.completion_tokens) as f64),
            usage.map_or("", |u| u.provider.as_str()),
        )
        .await;
        if captured.is_err() {
            // The model call happened even though billing failed: keep its row.
            row.status = InvStatus::Error;
            row.error_category = Some(ErrorCategory::Other);
        }
        row.customer_charge_rial = match wallet::charged_for_hold(&deps.pool, held).await {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!(error = %e, "charge for ai invocation not read");
                0
            }
        };
        note(deps, ctx, &row).await;
        captured?;
        model_calls += 1;
        let mut said = Message::assistant(&resp.content);
        said.tool_calls = resp.tool_calls;
        let calls = said.tool_calls.clone();
        new.push(said);
        if calls.is_empty() {
            reply = Some(resp.content);
            break;
        }
        for call in &calls {
            tool_calls += 1;
            // A view tool is the turn's own: it is taken before the commands.
            let result = match answer.as_mut().and_then(|a| a.run(call)) {
                Some(result) => result,
                None => run_tool(deps, ctx, &tools, &mut draft, &mut proposed, call).await?,
            };
            new.push(Message::tool(&call.id, &result));
        }
    }
    // A view needs its text, and a turn that ran out of calls on a view
    // that never passed says so: the fixed sentence is the stored reply.
    let queued = !draft.is_empty() || !proposed.is_empty();
    let fixed = answer.as_ref();
    if let Some(fixed) = fixed.and_then(|a| a.fixed_reply(reply.as_deref(), queued)) {
        if reply.is_some() {
            new.pop();
        }
        new.push(Message::assistant(fixed));
        reply = Some(fixed.to_owned());
    }
    let view = answer.and_then(Answer::take);
    let reply = reply.unwrap_or_else(|| {
        new.push(Message::assistant(CAPPED_REPLY));
        CAPPED_REPLY.to_owned()
    });

    let summary: String = reply.chars().take(SUMMARY_CHARS).collect();
    let changeset_id = if draft.is_empty() {
        None
    } else {
        Some(
            deps.changesets
                .propose(ctx, &summary, draft, Some(&conversation_id))
                .await
                .map_err(|e| anyhow::Error::new(e).context("proposing the turn's changeset"))?,
        )
    };
    // Each record change becomes its own proposal, keyed `<turn>:<n>`: a
    // retried bot turn carries the same key, so nothing is filed twice.
    let mut proposal_ids = Vec::new();
    let mut not_queued = 0;
    if let Some(records) = &deps.records {
        for (n, op) in proposed.into_iter().enumerate() {
            let key = format!("{turn_ref}:{n}");
            let why = Why {
                origin: ASSISTANT_ORIGIN,
                key: &key,
                summary: &summary,
                provenance,
            };
            match records
                .proposals
                .submit(ctx, &op.command, op.input, why)
                .await
            {
                Ok(Submitted::Proposed(id)) => proposal_ids.push(id),
                // `record_tool` takes only `Ask` commands, which an agent never runs itself.
                Ok(Submitted::Ran(_)) => debug_assert!(false, "an agent ran {}", op.command),
                // The turn is already paid for and the model already said
                // "queued" (the row moved on since, or the queue filled): the
                // turn still answers, and the reply says how many were left out.
                Err(e) => {
                    tracing::warn!(command = %op.command, code = e.code(), "a record change was not filed");
                    not_queued += 1;
                }
            }
        }
    }
    let reply = if not_queued == 0 {
        reply
    } else {
        let reply = reply + &not_queued_note(not_queued);
        // The stored reply is the one the person reads.
        if let Some(last) = new.last_mut() {
            last.content.clone_from(&reply);
        }
        reply
    };
    let mut after = json!({"conversation_id": conversation_id, "model_calls": model_calls,
                           "tool_calls": tool_calls, "changeset_id": changeset_id,
                           "proposal_ids": proposal_ids});
    if view.is_some() {
        // That there was a view, never the view.
        after["view"] = json!(true);
    }
    store(
        deps,
        ctx,
        owner,
        &conversation_id,
        &new,
        view.as_ref(),
        after,
        bot_key.map(|key| (key, changeset_id.as_deref())),
    )
    .await?;
    Ok(TurnOutcome {
        conversation_id,
        reply,
        changeset_id,
        proposal_ids,
        view,
    })
}

/// Records one invocation. Telemetry never fails a turn (the ledger is the
/// truth); the warning carries the error only, never message content.
async fn note(deps: &AgentDeps, ctx: &Ctx, row: &Invocation) {
    if let Err(e) = telemetry::record(&deps.pool, ctx.clock.as_ref(), row).await {
        tracing::warn!(error = %e, "ai invocation not recorded");
    }
}

/// Appends the turn's messages and its `agent.turn` event in one write.
/// `view`, the reply's checked tree, goes on the last message's row. `bot`
/// (key, changeset id) marks that `bot_turn` row done in the same
/// write, pointing at the last message (the reply), so stored messages and
/// a `running` row never coexist.
#[allow(clippy::too_many_arguments)]
async fn store(
    deps: &AgentDeps,
    ctx: &Ctx,
    owner: &str,
    conversation_id: &str,
    messages: &[Message],
    view: Option<&Value>,
    after: Value,
    bot: Option<(&str, Option<&str>)>,
) -> anyhow::Result<()> {
    let now = crate::clock::to_db(ctx.clock.now());
    let mut tx = deps.pool.begin_with("BEGIN IMMEDIATE").await?;
    let last: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(seq), 0) FROM agent_message WHERE conversation_id = ?",
    )
    .bind(conversation_id)
    .fetch_one(&mut *tx)
    .await?;
    let mut reply_seq = last;
    let end = last + i64::try_from(messages.len())?;
    for (seq, m) in (last + 1..).zip(messages) {
        reply_seq = seq;
        let role = serde_json::to_value(m.role)?;
        sqlx::query(
            "INSERT INTO agent_message (conversation_id, owner, seq, role, content, at, view)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(conversation_id)
        .bind(owner)
        .bind(seq)
        .bind(role.as_str().unwrap_or_default())
        .bind(serde_json::to_string(m)?)
        .bind(&now)
        .bind(view.filter(|_| seq == end).map(Value::to_string))
        .execute(&mut *tx)
        .await?;
    }
    eventlog::append(
        &mut tx,
        ctx,
        None,
        NewEvent {
            entity_type: "agent_conversation",
            entity_id: conversation_id,
            event: "agent.turn",
            before: None,
            after: Some(after),
            changed: None,
        },
    )
    .await?;
    if let Some((key, changeset_id)) = bot {
        let done = sqlx::query(
            "UPDATE bot_turn SET state = 'done', reply_seq = ?, changeset_id = ?
             WHERE key = ? AND state = 'running'",
        )
        .bind(reply_seq)
        .bind(changeset_id)
        .bind(key)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        anyhow::ensure!(done == 1, "bot turn record missing");
    }
    tx.commit().await?;
    Ok(())
}
