//! One chat turn of the site agent. The agent reads pages and the business
//! brain directly; every write it asks for is simulated and queued into one
//! changeset for the owner to approve, never run (rulings S2-R2, S2-R3).
//! Everything sent to the model goes through one `Redactor` per turn; the
//! stored history is the restored text, because it is the owner's own data
//! (S2-R4). The event log gets counts only, never the text.
//! Every model call is metered (C1): a wallet hold of the price list's
//! estimate before it, the actual cost captured after, the hold released if
//! the call fails.

use super::brain::{Brain, brain_prompt};
use super::telemetry::{self, ErrorCategory, InvStatus, Invocation};
use super::tools::{command_name, command_tools};
use crate::capability::{
    AiRequest, AiSender, CapabilityError, Message, Redactor, ToolCall, ToolSpec,
};
use crate::changeset::{Changesets, FieldErrorsAt, Op, SIMULATED_COMMANDS};
use crate::command::Commands;
use crate::ctx::Ctx;
use crate::entity::{EntityDef, EntityStore};
use crate::eventlog::{self, NewEvent};
use crate::settings::SettingsStore;
use crate::wallet::{self, AI_CAPABILITY, WalletCtx, WalletError};
use anyhow::{Context, anyhow};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Weak};
use std::time::Instant;
use tokio::sync::{Mutex, OwnedMutexGuard};

/// Model calls per turn, at most.
pub const MAX_MODEL_CALLS: usize = 6;

/// The reply when the model is still calling tools after `MAX_MODEL_CALLS`.
pub const CAPPED_REPLY: &str = "کار را تا همین‌جا آماده کردم؛ پیشنهاد را بررسی کنید.";

/// The changeset summary is the reply, cut to this many characters.
const SUMMARY_CHARS: usize = 200;

const INSTRUCTIONS: &str = "You are the site assistant of a small Iranian business. \
Always reply in Persian. \
Change the site only through the tools; never claim a change you did not make with a tool. \
Read a page (read__page) before editing it. \
Every edit you make is queued for the owner's approval and is not live until the owner \
approves it; say so in your reply. \
Page versions are handled for you: do not send a version.";

/// Commands whose `version` the loop sets from the queued chain, and the
/// input field naming their page.
const PAGE_OPS: [(&str, &str); 3] = [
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
        }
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
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT owner, content FROM agent_message WHERE conversation_id = ? ORDER BY seq",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    if rows.is_empty() || rows.iter().any(|(o, _)| o != owner) {
        return Ok(None);
    }
    rows.iter()
        .map(|(_, c)| serde_json::from_str(c).context("stored agent message corrupt"))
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
    for mut spec in command_tools(&list) {
        let command = command_name(&spec.name);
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
    }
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

fn tool_error(message: &str) -> String {
    json!({ "error": message }).to_string()
}

fn simulation_error(e: &FieldErrorsAt) -> String {
    let errors: serde_json::Map<String, Value> = e
        .errors
        .codes
        .iter()
        .map(|(ptr, code)| {
            (
                ptr.clone(),
                json!({"code": code, "message": e.errors.messages[ptr]}),
            )
        })
        .collect();
    json!({"error": "the edit was not queued", "errors": errors}).to_string()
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
                Some(row) => row.to_string(),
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
    tools: &Toolbox,
    draft: &mut Vec<Op>,
    call: &ToolCall,
) -> anyhow::Result<String> {
    let command = command_name(&call.name);
    let is_read = tools.reads.contains(call.name.as_str());
    if !is_read && !tools.commands.contains(&command) {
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
    if !deps.ai.has_provider() {
        return Err(AgentError::Missing);
    }
    let continuing = conversation_id.is_some();
    let owner = owner_of(ctx);
    let conversation_id = conversation_id.map_or_else(|| ctx.ids.new_id(), str::to_owned);
    let _one_at_a_time = deps.locks.lock(&conversation_id).await;
    // Only an existing conversation of the caller's can be continued; a new
    // one always gets a fresh id.
    let prior = if continuing {
        conversation(&deps.pool, owner, &conversation_id)
            .await?
            .ok_or(AgentError::ConversationNotFound)?
    } else {
        Vec::new()
    };

    let brain: Brain = deps.settings.get_typed().await?;
    let mut context = vec![Message::system(&system_prompt(&brain))];
    context.extend(prior);
    let tools = toolbox(deps, ctx);
    let (prices, _) = wallet::prices(&deps.pool, deps.config_prices.as_deref()).await?;
    let purse = WalletCtx::new(&deps.pool, ctx);
    let turn_ref = ctx.ids.new_id();

    let mut new = vec![Message::user(text)];
    let mut redactor = Redactor::default();
    let mut draft: Vec<Op> = Vec::new();
    let mut model_calls = 0;
    let mut tool_calls = 0;
    let mut reply = None;
    while model_calls < MAX_MODEL_CALLS {
        let messages = context.iter().chain(&new).cloned().collect();
        let call_index = i64::try_from(model_calls).unwrap_or(i64::MAX);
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
            &format!("ai:{turn_ref}:{model_calls}"),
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
            tool_call_names: resp.tool_calls.iter().map(|c| c.name.clone()).collect(),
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
            let result = run_tool(deps, &tools, &mut draft, call).await?;
            new.push(Message::tool(&call.id, &result));
        }
    }
    let reply = reply.unwrap_or_else(|| {
        new.push(Message::assistant(CAPPED_REPLY));
        CAPPED_REPLY.to_owned()
    });

    let changeset_id = if draft.is_empty() {
        None
    } else {
        let summary: String = reply.chars().take(SUMMARY_CHARS).collect();
        Some(
            deps.changesets
                .propose(ctx, &summary, draft, Some(&conversation_id))
                .await
                .map_err(|e| anyhow::Error::new(e).context("proposing the turn's changeset"))?,
        )
    };
    store(
        deps,
        ctx,
        owner,
        &conversation_id,
        &new,
        json!({"conversation_id": conversation_id, "model_calls": model_calls,
               "tool_calls": tool_calls, "changeset_id": changeset_id}),
    )
    .await?;
    Ok(TurnOutcome {
        conversation_id,
        reply,
        changeset_id,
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
async fn store(
    deps: &AgentDeps,
    ctx: &Ctx,
    owner: &str,
    conversation_id: &str,
    messages: &[Message],
    after: Value,
) -> anyhow::Result<()> {
    let now = crate::clock::to_db(ctx.clock.now());
    let mut tx = deps.pool.begin_with("BEGIN IMMEDIATE").await?;
    let last: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(seq), 0) FROM agent_message WHERE conversation_id = ?",
    )
    .bind(conversation_id)
    .fetch_one(&mut *tx)
    .await?;
    for (seq, m) in (last + 1..).zip(messages) {
        let role = serde_json::to_value(m.role)?;
        sqlx::query(
            "INSERT INTO agent_message (conversation_id, owner, seq, role, content, at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(conversation_id)
        .bind(owner)
        .bind(seq)
        .bind(role.as_str().unwrap_or_default())
        .bind(serde_json::to_string(m)?)
        .bind(&now)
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
    tx.commit().await?;
    Ok(())
}
