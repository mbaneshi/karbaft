//! A chat turn as a run: created already claimed by the request, worked
//! inline to its end, and settled once. The settle step is the only step
//! with an effect, and it only files: one changeset, the record proposals,
//! and the history.

use super::document::{self, DOCUMENT_RULE, TurnDocument};
use super::history::{self, ConversationLocks};
use super::prompt::{CAPPED_REPLY, STOPPED_REPLY, not_queued_note, system_prompt};
use super::tools::{self, Drafts};
use super::{ASSISTANT_ROLE, AssistantDeps, MAX_MODEL_CALLS, assistant_role, replay, views};
use crate::agent::answer::{self, Answer};
use crate::agent::{ASSISTANT_ORIGIN, Brain, TurnOptions};
use crate::alert::AlertSink;
use crate::approval::ApprovalStore;
use crate::budget::BudgetGuard;
use crate::config::{
    Budgets, ConfigHash, ConfigStore, EngineConfig, Nodes, PolicyFile, RiskTier, Routing,
};
use crate::control::{Control, ControlDecision};
use crate::credit::CostModel;
use crate::gateway::Gateway;
use crate::journal::{Journal, StepKind, StepRecord, effect_cause};
use crate::run::{
    CHAT_KIND, Claim, Lease, NewRun, RunId, RunRow, RunStatus, RunStore, StartedChat,
};
use crate::runner::{Ending, EngineDeps, Halted, RunKind, Runner};
use crate::store::chat;
use anyhow::{Context as _, anyhow};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use karb_core::auth::Actor;
use karb_core::capability::{
    AiGate, AiGateError, AiUsage, Message, Picture, Role, ToolCall, ToolSpec,
};
use karb_core::changeset::Op;
use karb_core::clock::{Clock, to_db};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_core::ids::IdGen;
use karb_core::proposal::{Provenance, Submitted, Why};
use karb_core::wallet::{self, HoldId};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{SqliteConnection, SqlitePool};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::Mutex;

/// What [`Assistant::end_one`] did with a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ended {
    Finished,
    Failed,
    /// Held by a worker again, or its settle step failed once more.
    Left,
}

/// The changeset summary is the reply, cut to this many characters.
const SUMMARY_CHARS: usize = 200;
/// The worker name on a chat run's lease.
const WORKER: &str = "chat";

/// Why a chat turn did not answer. `Debug` prints the variant only: an
/// error's detail can quote what was written.
#[derive(thiserror::Error)]
pub enum ChatError {
    /// No ai provider is configured (`capability.missing`).
    #[error("missing capability: ai")]
    Missing,
    /// The site's `ai` setting is `off` (`ai.off`).
    #[error("ai is switched off for this site")]
    Off,
    /// The site's `ai` setting is `local_only` with no local model.
    #[error("this site uses a local model only and none is configured")]
    NoLocalModel,
    /// A picture while `ai.pictures` is off (`ai.pictures_off`).
    #[error("reading pictures is switched off for this site")]
    PicturesOff,
    /// A picture on a `local_only` site (`ai.pictures_local_only`).
    #[error("this site uses a local model only and no picture is sent")]
    PicturesLocalOnly,
    /// The model refused the picture (`ai.picture_unreadable`).
    #[error("the model could not read the picture")]
    PictureUnreadable,
    /// Every ai provider failed over (`agent.unavailable`).
    #[error("ai unavailable: {0}")]
    Unavailable(String),
    #[error("insufficient funds: needed {needed_rial} rial, available {available_rial} rial")]
    InsufficientFunds {
        needed_rial: i64,
        available_rial: i64,
    },
    /// No conversation with this id belongs to the caller.
    #[error("conversation not found")]
    ConversationNotFound,
    /// A turn with this caller and `turn_ref` is still running.
    #[error("turn in progress")]
    TurnInProgress,
    /// A kill switch stops the agents (`agent.paused`).
    #[error("the agents are paused")]
    Paused,
    /// A kill switch stopped a turn that had started: it is not finished.
    /// `charged_rial` is what the wallet took for it; `None` when that could
    /// not be read.
    #[error("the turn was stopped before it finished")]
    Stopped { charged_rial: Option<i64> },
    #[error("over budget")]
    OverBudget,
    #[error("the turn failed")]
    Other(#[from] anyhow::Error),
}

impl std::fmt::Debug for ChatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ChatError::Missing => "Missing",
            ChatError::Off => "Off",
            ChatError::NoLocalModel => "NoLocalModel",
            ChatError::PicturesOff => "PicturesOff",
            ChatError::PicturesLocalOnly => "PicturesLocalOnly",
            ChatError::PictureUnreadable => "PictureUnreadable",
            ChatError::Unavailable(_) => "Unavailable",
            ChatError::InsufficientFunds { .. } => "InsufficientFunds",
            ChatError::ConversationNotFound => "ConversationNotFound",
            ChatError::TurnInProgress => "TurnInProgress",
            ChatError::Paused => "Paused",
            ChatError::Stopped { .. } => "Stopped",
            ChatError::OverBudget => "OverBudget",
            ChatError::Other(_) => "Other",
        })
    }
}

impl From<AiGateError> for ChatError {
    fn from(e: AiGateError) -> ChatError {
        match e {
            AiGateError::Off => ChatError::Off,
            AiGateError::NoLocalModel => ChatError::NoLocalModel,
            AiGateError::PicturesOff => ChatError::PicturesOff,
            AiGateError::PicturesLocalOnly => ChatError::PicturesLocalOnly,
            AiGateError::PictureUnreadable => ChatError::PictureUnreadable,
            other => ChatError::Other(anyhow::Error::new(other)),
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct TurnOutcome {
    pub conversation_id: String,
    pub reply: String,
    pub changeset_id: Option<String>,
    /// The proposals this turn filed for record changes, in the order asked.
    pub proposal_ids: Vec<String>,
    /// The view the reply carries: the root node of the checked tree.
    pub view: Option<Value>,
}

/// Never the reply, nor its view.
impl std::fmt::Debug for TurnOutcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TurnOutcome")
            .field("conversation_id", &self.conversation_id)
            .field("changeset_id", &self.changeset_id)
            .field("proposal_ids", &self.proposal_ids)
            .finish_non_exhaustive()
    }
}

/// The engine's stores a chat run needs, and the site's gate.
pub struct AssistantEngine {
    pub pool: SqlitePool,
    /// The site's one door for a model call: `[[ai]]` in order.
    pub gate: AiGate,
    pub control: Control,
    pub approvals: ApprovalStore,
    pub budgets: BudgetGuard,
    pub sink: Arc<dyn AlertSink>,
    pub clock: Arc<dyn Clock>,
    pub ids: Arc<dyn IdGen>,
}

/// A chat run is not under the engine's money limits (founder decision
/// F-1a), so nothing of its cost is counted here; the wallet charges it.
struct Uncounted;

impl CostModel for Uncounted {
    fn estimate(&self) -> i64 {
        0
    }
    fn charge(&self, usage: Option<&AiUsage>) -> (i64, Option<i64>) {
        (0, usage.and_then(|u| u.cost_rial))
    }
}

/// What works a chat run: the tools, the opening and the settle step.
struct Chat {
    deps: AssistantDeps,
    pool: SqlitePool,
    gate: AiGate,
    journal: Journal,
    /// One settle at a time: its "already filed?" checks and its writes must
    /// not interleave with those of another worker of the same run.
    settling: Mutex<()>,
    /// The documents of the turns now being worked, by run id. Never stored.
    documents: Documents,
    /// The loaded pictures of the turns being worked, by run id. Only in
    /// memory: the run keeps their file ids, and a turn cut off is never
    /// sent to a model again without them having been sent once.
    pictures: std::sync::Mutex<HashMap<String, Vec<Picture>>>,
}

#[derive(Clone, Default)]
struct Documents(Arc<std::sync::Mutex<HashMap<String, TurnDocument>>>);

impl Documents {
    fn get(&self, run: &str) -> Option<TurnDocument> {
        self.0.lock().expect("turn documents").get(run).cloned()
    }

    /// Holds `document` for `run` until the guard is dropped.
    fn hold(&self, run: &RunId, document: TurnDocument) -> Held {
        let mut map = self.0.lock().expect("turn documents");
        map.insert(run.0.clone(), document);
        Held(self.clone(), run.0.clone())
    }
}

struct Held(Documents, String);

impl Drop for Held {
    fn drop(&mut self) {
        self.0.0.lock().expect("turn documents").remove(&self.1);
    }
}

/// What a new run keeps in its input beside the text.
#[derive(Default)]
struct Extras<'a> {
    pictures: &'a [Picture],
    /// The id of the attached file.
    document: Option<&'a str>,
    turn_ref: Option<&'a str>,
    /// The view choices the caller offered.
    views: Option<Value>,
}

/// Whether what the run read may carry a file's words: it had a document, or
/// an earlier turn of its conversation did.
fn may_quote_a_file(run: &RunRow) -> bool {
    has_document(run) || run.input["after_document"] == 1
}

/// Whether the run was asked with a document: its input holds the file's id.
fn has_document(run: &RunRow) -> bool {
    run.input.get("document").is_some()
}

fn field<'a>(run: &'a RunRow, name: &str) -> anyhow::Result<&'a str> {
    run.input
        .get(name)
        .and_then(Value::as_str)
        .with_context(|| format!("chat run without {name}"))
}

/// The person's message of `run`, its pictures as stored: ids only.
fn user_message(run: &RunRow) -> anyhow::Result<Message> {
    let mut message = Message::user(field(run, "text")?);
    let files = run.input["pictures"].as_array();
    message.pictures = files
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|file| Picture {
            file: file.to_owned(),
            ..Default::default()
        })
        .collect();
    Ok(message)
}

fn owner_of(run: &RunRow) -> anyhow::Result<&str> {
    run.owner_sub
        .as_deref()
        .context("chat run without an owner")
}

impl Chat {
    /// What `run` already filed, as the value `settle` returns.
    async fn filed_turn(&self, run: &RunRow) -> anyhow::Result<Option<Value>> {
        match replay::chat_turn(&self.pool, &run.id, owner_of(run)?).await {
            Ok(found) => Ok(found.map(outcome_value)),
            Err(ChatError::Other(e)) => Err(e),
            Err(e) => Err(anyhow::Error::new(e)),
        }
    }

    /// The changeset of `ops`, proposed once under the step's effect cause.
    async fn propose_once(
        &self,
        ctx: &Ctx,
        run: &RunRow,
        step_no: i64,
        summary: &str,
        ops: Vec<Op>,
    ) -> anyhow::Result<Option<String>> {
        if ops.is_empty() {
            return Ok(None);
        }
        let cause = effect_cause(&self.pool, &run.id, step_no).await?;
        let filed: Option<String> = sqlx::query_scalar(
            "SELECT entity_id FROM event_log WHERE cause = ? AND event = 'changeset.proposed'",
        )
        .bind(&cause)
        .fetch_optional(&self.pool)
        .await?;
        if filed.is_some() {
            return Ok(filed);
        }
        let mut ctx = ctx.clone();
        ctx.cause = Some(cause);
        let id = self
            .deps
            .changesets
            .propose(&ctx, summary, ops, Some(field(run, "conversation_id")?))
            .await
            .map_err(|e| anyhow::Error::new(e).context("proposing the turn's changeset"))?;
        Ok(Some(id))
    }

    /// What this turn's proposals say about where they came from: a picture
    /// or a document is outside content, now and for the rest of its
    /// conversation.
    async fn provenance(&self, run: &RunRow) -> anyhow::Result<Provenance> {
        let id = field(run, "conversation_id")?;
        let prior = history::conversation(&self.pool, owner_of(run)?, id).await?;
        let pictured = !user_message(run)?.pictures.is_empty()
            || prior.iter().flatten().any(|m| !m.pictures.is_empty());
        Ok(if pictured || may_quote_a_file(run) {
            Provenance::Untrusted
        } else {
            // The text is the owner's own, from the dashboard or their
            // linked chat.
            Provenance::Internal
        })
    }

    /// Each record change as its own proposal, keyed `<run>:<n>`; returns
    /// the ids and how many could not be filed.
    async fn submit(
        &self,
        ctx: &Ctx,
        run: &RunRow,
        summary: &str,
        changes: Vec<Op>,
    ) -> anyhow::Result<(Vec<String>, usize)> {
        let (mut ids, mut left) = (Vec::new(), 0);
        let ctx = &for_asker(ctx, run)?;
        let Some(records) = &self.deps.records else {
            return Ok((ids, left));
        };
        let provenance = self.provenance(run).await?;
        for (n, op) in changes.into_iter().enumerate() {
            let key = format!("{}:{n}", run.id.0);
            // Filed by an earlier attempt, and maybe decided since.
            let filed: Option<String> = sqlx::query_scalar(
                "SELECT id FROM proposal WHERE origin = ? AND key = ?
                 ORDER BY created_at, id LIMIT 1",
            )
            .bind(ASSISTANT_ORIGIN)
            .bind(&key)
            .fetch_optional(&self.pool)
            .await?;
            if let Some(id) = filed {
                ids.push(id);
                continue;
            }
            let why = Why {
                origin: ASSISTANT_ORIGIN,
                key: &key,
                summary,
                provenance,
            };
            match records
                .proposals
                .submit(ctx, &op.command, op.input, why)
                .await
            {
                Ok(Submitted::Proposed(id)) => ids.push(id),
                // Only `Ask` commands are drafted, which an agent never runs.
                Ok(Submitted::Ran(_)) => debug_assert!(false, "an agent ran {}", op.command),
                // The turn is already paid for and the model already said
                // "queued": it still answers, and says how many were left out.
                Err(e) => {
                    tracing::warn!(command = %op.command, code = e.code(), "a record change was not filed");
                    left += 1;
                }
            }
        }
        Ok((ids, left))
    }
}

/// `ctx` naming the person who asked: a record change is proposed by their
/// assistant, so each person's waiting changes are counted as theirs.
fn for_asker(ctx: &Ctx, run: &RunRow) -> anyhow::Result<Ctx> {
    let mut ctx = ctx.clone();
    ctx.actor.sub = format!("agent:{}", owner_of(run)?);
    Ok(ctx)
}

/// Errors unless `run` is still `running` under the lease it was loaded with.
async fn ensure_held(conn: &mut SqliteConnection, run: &RunRow) -> anyhow::Result<()> {
    let held: Option<i64> = sqlx::query_scalar(
        "SELECT 1 FROM engine_run WHERE id = ? AND lease_token = ? AND status = 'running'",
    )
    .bind(&run.id.0)
    .bind(run.lease_token)
    .fetch_optional(conn)
    .await?;
    held.map(drop).context("the run is no longer this worker's")
}

fn outcome_value(o: TurnOutcome) -> Value {
    json!({"conversation_id": o.conversation_id, "reply": o.reply,
           "changeset_id": o.changeset_id, "proposal_ids": o.proposal_ids, "view": o.view})
}

fn outcome_of(v: &Value) -> anyhow::Result<TurnOutcome> {
    let text = |k: &str| v[k].as_str().map(str::to_owned).context("settled turn");
    Ok(TurnOutcome {
        conversation_id: text("conversation_id")?,
        reply: text("reply")?,
        changeset_id: v["changeset_id"].as_str().map(str::to_owned),
        proposal_ids: serde_json::from_value(v["proposal_ids"].clone())
            .context("settled turn proposals")?,
        view: v.get("view").filter(|view| !view.is_null()).cloned(),
    })
}

#[async_trait]
impl RunKind for Chat {
    async fn tools(&self, ctx: &Ctx, run: &RunRow) -> anyhow::Result<Vec<ToolSpec>> {
        let mut specs = tools::specs(&self.deps, ctx);
        if views::offered(run) {
            specs.extend(Answer::specs());
        }
        Ok(specs)
    }

    async fn opening(&self, run: &RunRow) -> anyhow::Result<Vec<Message>> {
        let brain: Brain = self.deps.settings.get_typed().await?;
        let mut prompt = system_prompt(&brain);
        if views::offered(run) {
            prompt = format!("{prompt}\n\n{}", answer::INSTRUCTIONS);
        }
        if has_document(run) {
            prompt = format!("{prompt}\n\n{DOCUMENT_RULE}");
        }
        let mut opening = vec![Message::system(&prompt)];
        let seen = run.input["history_seq"].as_i64().unwrap_or(0);
        if seen > 0 {
            let id = field(run, "conversation_id")?;
            let prior = history::read(&self.pool, owner_of(run)?, id, seen).await?;
            opening.extend(prior.unwrap_or_default());
        }
        let mut message = user_message(run)?;
        if has_document(run) {
            let document = self.documents.get(&run.id.0);
            message.content = document::message(&message.content, document.as_ref()).content;
        }
        let held = self.pictures.lock().expect("held pictures");
        if let Some(loaded) = held.get(&run.id.0) {
            message.pictures.clone_from(loaded);
        }
        drop(held);
        opening.push(message);
        Ok(opening)
    }

    async fn handle(
        &self,
        ctx: &Ctx,
        run: &RunRow,
        call: &ToolCall,
        earlier: &[StepRecord],
    ) -> anyhow::Result<Option<Value>> {
        // A view tool is the turn's own: it is taken before the commands.
        if views::is_view(&call.name) && views::offered(run) {
            let Some(mut view) = views::opened(&self.pool, run, owner_of(run)?).await else {
                return Ok(Some(Value::String(
                    "The view is not available. Answer in text.".into(),
                )));
            };
            views::again(&mut view, &views::answered(earlier)?);
            // The model reads the kernel's text as it is.
            return Ok(view.run(call).map(Value::String));
        }
        // Always answered: no call of this role reaches the command path.
        let ctx = for_asker(ctx, run)?;
        Ok(Some(tools::handle(&self.deps, &ctx, call, earlier).await))
    }

    async fn settle(
        &self,
        ctx: &Ctx,
        run: &RunRow,
        step_no: i64,
        end: Ending,
        said: &[Message],
    ) -> anyhow::Result<Value> {
        let _one = self.settling.lock().await;
        if let Some(filed) = self.filed_turn(run).await? {
            return Ok(filed);
        }
        let owner = owner_of(run)?;
        let conversation_id = field(run, "conversation_id")?;
        let mut new = vec![user_message(run)?];
        new.extend_from_slice(said);
        let model_calls = said.iter().filter(|m| m.role == Role::Assistant).count();
        let tool_calls: usize = said.iter().map(|m| m.tool_calls.len()).sum();
        // A run ended under this worker (its person was switched off) files
        // nothing. Asked again inside the history's write below.
        let mut conn = self.pool.acquire().await?;
        ensure_held(&mut conn, run).await?;
        drop(conn);
        let Drafts { ops, records } = tools::drafts(&self.journal.steps(&run.id).await?)?;
        // A view needs its text, and a turn that ran out of calls on a view
        // that never passed says so: the fixed sentence is the stored reply.
        let queued = !ops.is_empty() || !records.is_empty();
        let mut view = views::opened(&self.pool, run, owner).await;
        if let Some(view) = view.as_mut() {
            views::again(view, said.iter().flat_map(|m| &m.tool_calls));
        }
        let spoke = match end {
            Ending::Answered => said.last().map(|m| m.content.as_str()),
            Ending::OutOfTurns => None,
        };
        if let Some(fixed) = view.as_ref().and_then(|v| v.fixed_reply(spoke, queued)) {
            if spoke.is_some() {
                new.pop();
            }
            new.push(Message::assistant(fixed));
        } else if end == Ending::OutOfTurns {
            new.push(Message::assistant(CAPPED_REPLY));
        }
        let view = view.and_then(Answer::take);
        let mut reply = new.last().map(|m| m.content.clone()).unwrap_or_default();
        let summary: String = reply.chars().take(SUMMARY_CHARS).collect();
        let changeset_id = self.propose_once(ctx, run, step_no, &summary, ops).await?;
        let (proposal_ids, left) = self.submit(ctx, run, &summary, records).await?;
        if left > 0 {
            reply += &not_queued_note(left);
            // The stored reply is the one the person reads.
            if let Some(last) = new.last_mut() {
                last.content.clone_from(&reply);
            }
        }

        // The history, the event and the "turn done" row are one write.
        let now = to_db(ctx.clock.now());
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        ensure_held(&mut tx, run).await?;
        let seq = chat::append(&mut tx, owner, conversation_id, &new, view.as_ref(), &now).await?;
        let mut after = json!({"conversation_id": conversation_id,
            "model_calls": model_calls, "tool_calls": tool_calls,
            "changeset_id": changeset_id, "proposal_ids": proposal_ids});
        if view.is_some() {
            // That there was a view, never the view.
            after["view"] = json!(true);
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
        sqlx::query(
            "INSERT INTO engine_chat_turn
                 (run_id, key, conversation_id, owner_sub, reply_seq, changeset_id,
                  proposal_ids, at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&run.id.0)
        .bind(&run.start_key)
        .bind(conversation_id)
        .bind(owner)
        .bind(seq)
        .bind(&changeset_id)
        .bind(serde_json::to_string(&proposal_ids)?)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(outcome_value(TurnOutcome {
            conversation_id: conversation_id.to_owned(),
            reply,
            changeset_id,
            proposal_ids,
            view,
        }))
    }

    fn interactive(&self) -> bool {
        true
    }

    fn capped(&self) -> bool {
        false
    }

    fn gate(&self) -> Option<AiGate> {
        Some(self.gate.clone())
    }

    fn conversation_id(&self, run: &RunRow) -> String {
        run.input["conversation_id"]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    }

    fn grants(&self) -> Vec<String> {
        vec!["page:read".to_owned(), "settings:read".to_owned()]
    }

    fn shown(&self, output: &Value) -> String {
        tools::shown(output)
    }
}

/// Releases the run's lease if the worker never returns (it panicked, or its
/// future was dropped), so the next request takes the run up at once.
struct Abandoned {
    runs: RunStore,
    lease: Option<Lease>,
}

impl Drop for Abandoned {
    fn drop(&mut self) {
        let Some(lease) = self.lease.take() else {
            return;
        };
        let runs = self.runs.clone();
        if let Ok(rt) = tokio::runtime::Handle::try_current() {
            rt.spawn(async move {
                if let Err(e) = runs.release(&lease).await {
                    tracing::warn!(error = %e, "chat run lease not released");
                }
            });
        }
    }
}

/// The key of a message's run. It holds the person: nobody replays another's
/// turn. The kernel's `bot_turn` rows are keyed the same way.
fn bot_key(owner: &Actor, turn_ref: &str) -> String {
    format!("{}:{turn_ref}", owner.sub)
}

/// The config of a site with no engine folder.
fn built_in() -> EngineConfig {
    EngineConfig {
        agents: BTreeMap::new(),
        routing: Routing {
            classes: BTreeMap::new(),
        },
        budgets: Budgets::default(),
        policy: PolicyFile {
            tiers: BTreeMap::new(),
            outbound_tools: Default::default(),
            internal_writes: Default::default(),
        },
        nodes: Nodes {
            this_node: "local".to_owned(),
            roles: BTreeMap::new(),
        },
        workflows: BTreeMap::new(),
        prompts: BTreeMap::new(),
    }
}

/// The dashboard chat and the Bale bot on the engine. Cheap to clone.
#[derive(Clone)]
pub struct Assistant {
    pub(super) inner: Arc<Inner>,
}

pub(super) struct Inner {
    chat: Arc<Chat>,
    runner: Runner,
    pub(super) runs: RunStore,
    control: Control,
    pub(super) config: EngineConfig,
    hash: ConfigHash,
    pub(super) locks: ConversationLocks,
    pub(super) clock: Arc<dyn Clock>,
    ids: Arc<dyn IdGen>,
    /// When this process built the assistant.
    pub(super) booted: DateTime<Utc>,
}

impl Inner {
    pub(super) fn pool(&self) -> &SqlitePool {
        &self.chat.pool
    }

    pub(super) fn journal(&self) -> &Journal {
        &self.chat.journal
    }
}

impl Assistant {
    /// `site` is the site's loaded engine config, when it has one; else the
    /// built-in one. Either way the built-in role is added. Every site builds
    /// this at boot, switch on or off, so nothing is written here: each run
    /// pins its own config.
    pub async fn new(
        deps: AssistantDeps,
        engine: AssistantEngine,
        site: Option<EngineConfig>,
    ) -> anyhow::Result<Assistant> {
        let role = assistant_role(&deps.commands, deps.records.as_ref());
        let config = site.unwrap_or_else(built_in).with_assistant(role)?;
        let digest = Sha256::digest(serde_json::to_vec(&config)?);
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        let hash = ConfigHash(format!("assistant-{hex}"));
        let (pool, clock) = (engine.pool, engine.clock);
        let runs = RunStore::new(pool.clone(), clock.clone())
            .with_lease_secs(config.budgets.run_lease_secs);
        let journal = Journal::new(pool.clone(), clock.clone());
        let chat = Arc::new(Chat {
            deps: deps.clone(),
            pool: pool.clone(),
            gate: engine.gate.clone(),
            journal: journal.clone(),
            settling: Mutex::new(()),
            documents: Documents::default(),
            pictures: Default::default(),
        });
        let gateway = Gateway::new(
            config.routing.clone(),
            &config.nodes.this_node,
            BTreeMap::new(),
        );
        let runner = Runner::new(EngineDeps {
            runs: runs.clone(),
            journal,
            approvals: engine.approvals,
            budgets: engine.budgets,
            control: engine.control.clone(),
            gateway: Arc::new(gateway),
            commands: deps.commands.clone(),
            configs: ConfigStore::new(pool.clone(), clock.clone()),
            // Every chat run has an owner of its own.
            owner: Actor::job(&[]),
            clock: clock.clone(),
            ids: engine.ids.clone(),
            sink: engine.sink,
            pool,
            cost: Arc::new(Uncounted),
            gate: engine.gate,
        })
        .with_kind(CHAT_KIND, chat.clone());
        Ok(Assistant {
            inner: Arc::new(Inner {
                chat,
                runner,
                runs,
                control: engine.control,
                config,
                hash,
                locks: ConversationLocks::default(),
                booted: clock.now(),
                clock,
                ids: engine.ids,
            }),
        })
    }

    /// Whether this site's switch sends chat through the engine.
    pub async fn on(&self) -> anyhow::Result<bool> {
        self.inner.control.assistant_on().await
    }

    /// Whether a document may be attached: its own setting, and the engine's
    /// switch.
    pub async fn documents_on(&self) -> anyhow::Result<bool> {
        Ok(self.inner.control.documents_on().await? && self.on().await?)
    }

    /// Whether a kill switch stops the assistant now: "stop all agents" or
    /// the assistant's own role paused. The server asks it for the kernel's
    /// chat too, so both paths stop on the same switches.
    pub async fn paused(&self) -> anyhow::Result<bool> {
        let decision = self
            .inner
            .control
            .check(ASSISTANT_ROLE, RiskTier::R0)
            .await?;
        Ok(matches!(decision, ControlDecision::Stop { .. }))
    }

    /// The stored messages of `owner_sub`'s conversation; `None` when it
    /// does not exist or is someone else's.
    pub async fn conversation(
        &self,
        owner_sub: &str,
        id: &str,
    ) -> anyhow::Result<Option<Vec<Message>>> {
        history::conversation(&self.inner.chat.pool, owner_sub, id).await
    }

    /// Whether a turn of this conversation was asked with a document. Its
    /// later turns are the engine's, which alone files them as untrusted.
    /// Read from the runs, which keep the mark while the history is kept.
    pub async fn had_document(
        &self,
        owner_sub: &str,
        conversation_id: &str,
    ) -> anyhow::Result<bool> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM engine_run
             WHERE kind = 'chat' AND owner_sub = ?
               AND json_extract(input, '$.conversation_id') = ?
               AND (json_extract(input, '$.document') IS NOT NULL
                    OR json_extract(input, '$.after_document') = 1))",
        )
        .bind(owner_sub)
        .bind(conversation_id)
        .fetch_one(self.inner.pool())
        .await?)
    }

    /// One turn of the signed-in person `owner` (never an agent actor).
    pub async fn chat(
        &self,
        owner: &Actor,
        conversation_id: Option<&str>,
        text: &str,
    ) -> Result<TurnOutcome, ChatError> {
        let options = TurnOptions::default();
        self.ask(owner, conversation_id, text, options, None, None)
            .await
    }

    /// Of `changesets`, those made in a conversation at or after a turn that
    /// had a file: what the approver is told. Read from the runs' stored
    /// input, so it holds after a restart.
    pub async fn from_a_file(&self, changesets: &[String]) -> anyhow::Result<HashSet<String>> {
        let found: Vec<String> = sqlx::query_scalar(
            "SELECT c.id FROM changeset c
             WHERE c.id IN (SELECT value FROM json_each(?))
               AND EXISTS (SELECT 1 FROM engine_run r
                           WHERE r.kind = 'chat'
                             AND json_extract(r.input, '$.conversation_id') = c.conversation_id
                             AND (json_extract(r.input, '$.document') IS NOT NULL
                                  OR json_extract(r.input, '$.after_document') = 1)
                             AND r.created_at <= c.created_at)",
        )
        .bind(serde_json::to_string(changesets)?)
        .fetch_all(self.inner.pool())
        .await?;
        Ok(found.into_iter().collect())
    }

    /// [`Assistant::chat`] with a file's text for this one turn. The caller
    /// has checked that the site's switch is on and that `owner` may read the
    /// file.
    pub async fn chat_with_document(
        &self,
        owner: &Actor,
        conversation_id: Option<&str>,
        text: &str,
        document: TurnDocument,
    ) -> Result<TurnOutcome, ChatError> {
        let options = TurnOptions::default();
        self.ask(owner, conversation_id, text, options, Some(document), None)
            .await
    }

    /// [`Assistant::chat`] with the client's own id for the message, by which
    /// its sender reads the turn's steps while it runs
    /// ([`Assistant::turn_progress`]). It is not a key: a repeat runs again.
    /// Reusing a `turn_ref` hides the older turn, even one still running.
    pub async fn chat_marked(
        &self,
        owner: &Actor,
        conversation_id: Option<&str>,
        text: &str,
        turn_ref: Option<&str>,
    ) -> Result<TurnOutcome, ChatError> {
        let options = TurnOptions::default();
        self.ask(owner, conversation_id, text, options, None, turn_ref)
            .await
    }

    /// [`Assistant::chat`] with pictures and nothing else.
    pub async fn chat_with_pictures(
        &self,
        owner: &Actor,
        conversation_id: Option<&str>,
        text: &str,
        pictures: Vec<Picture>,
    ) -> Result<TurnOutcome, ChatError> {
        let options = TurnOptions {
            pictures,
            ..TurnOptions::default()
        };
        self.chat_with(owner, conversation_id, text, options).await
    }

    /// [`Assistant::chat`] for a caller that says what it can do with the
    /// reply and what goes with the message: `options.views` offers the turn
    /// the tools that put a view under it, `options.pictures` are the loaded
    /// pictures the person attached. The bot sends neither.
    pub async fn chat_with(
        &self,
        owner: &Actor,
        conversation_id: Option<&str>,
        text: &str,
        options: TurnOptions,
    ) -> Result<TurnOutcome, ChatError> {
        self.ask(owner, conversation_id, text, options, None, None)
            .await
    }

    /// One turn with everything a message may go with: what `options` of
    /// [`Assistant::chat_with`] holds, the file of
    /// [`Assistant::chat_with_document`] and the id of
    /// [`Assistant::chat_marked`].
    pub async fn ask(
        &self,
        owner: &Actor,
        conversation_id: Option<&str>,
        text: &str,
        options: TurnOptions,
        document: Option<TurnDocument>,
        turn_ref: Option<&str>,
    ) -> Result<TurnOutcome, ChatError> {
        self.door(owner, conversation_id).await?;
        let TurnOptions { views, pictures } = options;
        if !pictures.is_empty() {
            self.inner.chat.gate.check_pictures().await?;
        }
        let file = document.as_ref().map(|d| d.id.clone());
        let extras = Extras {
            pictures: &pictures,
            document: file.as_deref(),
            turn_ref,
            views: views.as_ref().map(views::stored),
        };
        let claim = self
            .start(owner, conversation_id, text, None, extras)
            .await?;
        match claim {
            Claim::New(lease) => {
                let id = lease.run_id.0.clone();
                let documents = &self.inner.chat.documents;
                let _held = document.map(|d| documents.hold(&lease.run_id, d));
                let held = &self.inner.chat.pictures;
                held.lock()
                    .expect("held pictures")
                    .insert(id.clone(), pictures);
                let done = self.work(lease).await;
                held.lock().expect("held pictures").remove(&id);
                done
            }
            // A run with no key is always new.
            _ => Err(ChatError::Other(anyhow!("a new chat run was not claimed"))),
        }
    }

    /// One turn sent by a client that may deliver the same message twice.
    /// `turn_ref` is the client's id for the message; with the person it is
    /// the run's key. The same key again returns the stored outcome when the
    /// turn is done (no model call, no charge), [`ChatError::TurnInProgress`]
    /// while it runs, and takes up a turn that was cut off. A failed turn
    /// frees its key.
    pub async fn bot_chat(
        &self,
        owner: &Actor,
        conversation_id: Option<&str>,
        text: &str,
        turn_ref: &str,
    ) -> Result<TurnOutcome, ChatError> {
        let inner = &self.inner;
        if !inner.chat.gate.has_provider() {
            return Err(ChatError::Missing);
        }
        let key = bot_key(owner, turn_ref);
        match inner.runs.chat_by_key(&key).await? {
            // Cut off: taken up below.
            Some((_, true)) => {}
            Some((run, false)) => {
                if let Some(done) = replay::chat_turn(&inner.chat.pool, &run.id, &owner.sub).await?
                {
                    return Ok(done);
                }
                // Stopped with something already filed: the key stays, so
                // that nothing is filed twice, and this is the final answer.
                if run.status == RunStatus::Cancelled {
                    let conversation = run.input.get("conversation_id").and_then(Value::as_str);
                    return Ok(TurnOutcome {
                        conversation_id: conversation.unwrap_or_default().to_owned(),
                        reply: STOPPED_REPLY.to_owned(),
                        changeset_id: None,
                        proposal_ids: Vec::new(),
                        view: None,
                    });
                }
                return Err(ChatError::TurnInProgress);
            }
            None => {
                let records = inner.chat.deps.records.as_ref();
                let done = replay::bot_turn(&inner.chat.pool, records, &key, &owner.sub).await?;
                if let Some(done) = done {
                    return Ok(done);
                }
                self.door(owner, conversation_id).await?;
            }
        }
        // A chat client shows text only: the turn is offered no view tool.
        match self
            .start(owner, conversation_id, text, Some(key), Extras::default())
            .await?
        {
            Claim::New(lease) | Claim::Resume(lease) => self.work(lease).await,
            Claim::Done(run) => replay::chat_turn(&inner.chat.pool, &run, &owner.sub)
                .await?
                .ok_or_else(|| ChatError::Other(anyhow!("a done chat run without its turn"))),
            Claim::InProgress => Err(ChatError::TurnInProgress),
        }
    }

    /// The kernel's own record of this message, as [`Assistant::bot_chat`]
    /// reads it before a new turn: its answer when done,
    /// [`ChatError::TurnInProgress`] while it runs, `None` when the kernel
    /// holds none. Lets a paused site answer a message it already answered,
    /// as the engine's path does.
    pub async fn kernel_bot_turn(
        &self,
        owner: &Actor,
        turn_ref: &str,
    ) -> Result<Option<TurnOutcome>, ChatError> {
        let chat = &self.inner.chat;
        let key = bot_key(owner, turn_ref);
        replay::bot_turn(&chat.pool, chat.deps.records.as_ref(), &key, &owner.sub).await
    }

    /// Whether a run holds this message: one that is done, running or cut
    /// off. [`Assistant::bot_chat`] then answers it even with the switch off,
    /// so that the kernel's path never runs it a second time.
    pub async fn has_turn(&self, owner: &Actor, turn_ref: &str) -> anyhow::Result<bool> {
        let key = bot_key(owner, turn_ref);
        Ok(self.inner.runs.chat_by_key(&key).await?.is_some())
    }

    /// What a new turn must pass before anything is stored.
    async fn door(&self, owner: &Actor, conversation_id: Option<&str>) -> Result<(), ChatError> {
        let chat = &self.inner.chat;
        if !chat.gate.has_provider() {
            return Err(ChatError::Missing);
        }
        if let Some(id) = conversation_id
            && history::conversation(&chat.pool, &owner.sub, id)
                .await?
                .is_none()
        {
            return Err(ChatError::ConversationNotFound);
        }
        chat.gate.check().await?;
        if self.paused().await? {
            return Err(ChatError::Paused);
        }
        Ok(())
    }

    async fn start(
        &self,
        owner: &Actor,
        conversation_id: Option<&str>,
        text: &str,
        key: Option<String>,
        extras: Extras<'_>,
    ) -> Result<Claim, ChatError> {
        let inner = &self.inner;
        let ctx = Ctx {
            lang: None,
            actor: Actor::agent_in_role(owner, ASSISTANT_ROLE, &[]),
            clock: inner.clock.clone(),
            ids: inner.ids.clone(),
            cause: None,
        };
        let conversation_id = conversation_id.map_or_else(|| ctx.ids.new_id(), str::to_owned);
        let source = if key.is_some() { "bot" } else { "dashboard" };
        let mut input = json!({"conversation_id": conversation_id, "text": text,
            "source": source});
        if let Some(file) = extras.document {
            input["document"] = json!(file);
        }
        if let Some(turn_ref) = extras.turn_ref {
            input["turn_ref"] = json!(turn_ref);
        }
        if let Some(views) = extras.views {
            input[views::INPUT] = views;
        }
        if !extras.pictures.is_empty() {
            input["pictures"] = extras.pictures.iter().map(|p| p.file.as_str()).collect();
        }
        let claim = inner
            .runs
            .start_claimed(
                &ctx,
                StartedChat {
                    run: NewRun {
                        role: ASSISTANT_ROLE.to_owned(),
                        pack: "assistant".to_owned(),
                        config_hash: inner.hash.0.clone(),
                        code_version: env!("CARGO_PKG_VERSION").to_owned(),
                        input,
                        max_turns: MAX_MODEL_CALLS,
                        budget_usd_micros: 0,
                    },
                    config: &inner.config,
                    owner_sub: owner.sub.clone(),
                    key,
                },
                WORKER,
            )
            .await?;
        Ok(claim)
    }

    /// Works the claimed run to its end, one turn at a time per conversation.
    async fn work(&self, lease: Lease) -> Result<TurnOutcome, ChatError> {
        let inner = &self.inner;
        let mut abandoned = Abandoned {
            runs: inner.runs.clone(),
            lease: Some(lease.clone()),
        };
        // Leased through the wait for the conversation too.
        let halted = inner
            .runs
            .keep_leased(&lease, async {
                let run = inner
                    .runs
                    .get(&lease.run_id)
                    .await?
                    .context("claimed run not found")?;
                let conversation_id = field(&run, "conversation_id")?;
                let _one_at_a_time = inner.locks.lock(conversation_id).await;
                self.end_cut_off(conversation_id).await?;
                inner.runs.set_history_seq(&lease).await?;
                inner.runner.work_inline(lease.clone()).await
            })
            .await;
        if halted.is_err() {
            self.give_up(&lease).await;
        }
        abandoned.lease = None;
        match halted? {
            Halted::Done(output) => Ok(outcome_of(&output)?),
            Halted::Paused => Err(ChatError::Stopped {
                charged_rial: self
                    .charged(&lease.run_id)
                    .await
                    .inspect_err(
                        |e| tracing::warn!(error = %e, "charge of a stopped turn not read"),
                    )
                    .ok(),
            }),
            Halted::AiOff => Err(ChatError::Off),
            Halted::NoLocalModel => Err(ChatError::NoLocalModel),
            Halted::PictureUnreadable => Err(ChatError::PictureUnreadable),
            Halted::Unavailable => Err(ChatError::Unavailable("every provider failed".to_owned())),
            Halted::OverBudget => Err(ChatError::OverBudget),
            Halted::InsufficientFunds {
                needed_rial,
                available_rial,
            } => Err(ChatError::InsufficientFunds {
                needed_rial,
                available_rial,
            }),
        }
    }

    /// What the wallet took for the run's model calls, by their holds.
    async fn charged(&self, run: &RunId) -> anyhow::Result<i64> {
        let pool = &self.inner.chat.pool;
        // The gate names a hold `ai:engine:<run>:<step>:<call>`; `;` is the
        // character after `:`.
        let holds: Vec<i64> =
            sqlx::query_scalar("SELECT id FROM wallet_hold WHERE ref >= ? AND ref < ?")
                .bind(format!("ai:engine:{}:", run.0))
                .bind(format!("ai:engine:{};", run.0))
                .fetch_all(pool)
                .await?;
        let mut total = 0;
        for id in holds {
            total += wallet::charged_for_hold(pool, HoldId(id)).await?;
        }
        Ok(total)
    }

    /// Ends the dashboard turns of this conversation that were cut off: one
    /// whose settle step was begun may have filed already and is finished,
    /// any other is failed.
    async fn end_cut_off(&self, conversation_id: &str) -> anyhow::Result<()> {
        let inner = &self.inner;
        for id in inner.runs.cut_off_chats(conversation_id).await? {
            self.end_one(&id).await?;
        }
        Ok(())
    }

    /// Ends one cut-off chat run: finished when its settle step was begun,
    /// else failed. Call it with the conversation's lock held. A run whose
    /// lease is held is left alone.
    pub(super) async fn end_one(&self, id: &RunId) -> anyhow::Result<Ended> {
        let inner = &self.inner;
        let Some(lease) = inner.runs.claim_cut_off(id, WORKER).await? else {
            return Ok(Ended::Left);
        };
        if self.settle_begun(id).await? {
            let Err(e) = inner.runner.work_inline(lease.clone()).await else {
                return Ok(Ended::Finished);
            };
            tracing::warn!(run_id = id.0, error = %e, "cut-off chat turn not finished");
            self.give_up(&lease).await;
            // Failed when it had filed nothing, else left to be tried again.
            let run = inner.runs.get(id).await?;
            let failed = run.is_some_and(|r| r.status == RunStatus::Failed);
            return Ok(if failed { Ended::Failed } else { Ended::Left });
        }
        inner
            .runs
            .set_status(&lease, RunStatus::Failed, None, None)
            .await?;
        Ok(Ended::Failed)
    }

    async fn settle_begun(&self, id: &RunId) -> anyhow::Result<bool> {
        let steps = self.inner.chat.journal.steps(id).await?;
        Ok(steps.last().is_some_and(|s| s.kind == StepKind::Handoff))
    }

    /// After an error: a run that filed something is left to be taken up
    /// again, so it is not filed twice; any other is failed, so the same
    /// message starts over.
    async fn give_up(&self, lease: &Lease) {
        let done = async {
            if self.filed(&lease.run_id).await? {
                self.inner.runs.release(lease).await
            } else {
                self.inner
                    .runs
                    .set_status(lease, RunStatus::Failed, None, None)
                    .await
                    .map(drop)
            }
        };
        let done: anyhow::Result<()> = done.await;
        if let Err(e) = done {
            tracing::warn!(run_id = lease.run_id.0, error = %e, "chat run not ended");
        }
    }

    /// Whether the run's settle step wrote a turn, a changeset or a proposal.
    async fn filed(&self, run: &RunId) -> anyhow::Result<bool> {
        let found: i64 = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM engine_chat_turn WHERE run_id = ?1)
                 OR EXISTS (SELECT 1 FROM event_log
                            WHERE substr(cause, 1, length(?2)) = ?2
                              AND event = 'changeset.proposed')
                 OR EXISTS (SELECT 1 FROM proposal
                            WHERE origin = ?3 AND substr(key, 1, length(?4)) = ?4)",
        )
        .bind(&run.0)
        .bind(format!("engine:{}:", run.0))
        .bind(ASSISTANT_ORIGIN)
        .bind(format!("{}:", run.0))
        .fetch_one(&self.inner.chat.pool)
        .await?;
        Ok(found == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alert::FakeAlertSink;
    use crate::journal::Provenance as Source;
    use karb_core::capability::{AiSender, AiSettings, FakeAi};
    use karb_core::changeset::Changesets;
    use karb_core::command::Commands;
    use karb_core::entity::EntityStore;
    use karb_core::events::Bus;
    use karb_core::module::{Capabilities, ModuleRegistry};
    use karb_core::policy::RolePolicy;
    use karb_core::proposal::Proposals;
    use karb_core::settings::{Registry, SettingsStore};
    use karb_core::site::SiteModule;

    async fn assistant(dir: &std::path::Path) -> (Assistant, SqlitePool, Actor) {
        karb_module_blocks::install();
        let pool = karb_core::db::open(dir).await.unwrap();
        crate::schema::setup(&pool).await.unwrap();
        let password = format!("pw-{}-{}", std::process::id(), dir.display());
        let owner = karb_core::auth::create_user(&pool, "owner", &password, "admin")
            .await
            .unwrap();
        let (bus, mut registry) = (Bus::new(), Registry::new());
        registry.register::<Brain>();
        registry.register::<AiSettings>();
        let mut commands = Commands::new(Arc::new(RolePolicy));
        let clock: Arc<dyn Clock> = Arc::new(karb_core::clock::SystemClock);
        let ids: Arc<dyn IdGen> = Arc::new(karb_core::ids::UuidV7);
        let modules = ModuleRegistry::build(
            vec![Box::new(SiteModule)],
            vec![],
            pool.clone(),
            &mut registry,
            &mut commands,
            &Capabilities::default(),
            clock.clone(),
            ids.clone(),
            bus.clone(),
        )
        .await
        .unwrap();
        let settings = Arc::new(SettingsStore::new(
            pool.clone(),
            Arc::new(registry),
            bus.clone(),
        ));
        let page = modules.entity("page");
        let entities = EntityStore::new(pool.clone(), bus);
        let changesets = Changesets::new(entities.clone(), page.clone());
        changesets.register_commands(&mut commands);
        let commands = Arc::new(commands);
        changesets.bind(&commands);
        let deps = AssistantDeps {
            commands,
            changesets,
            settings: settings.clone(),
            entities,
            page,
            records: None,
        };
        let sink = Arc::new(FakeAlertSink::default());
        let engine = AssistantEngine {
            pool: pool.clone(),
            gate: AiGate::new(
                pool.clone(),
                settings,
                AiSender::new(vec![Arc::new(FakeAi::default())]),
            ),
            control: Control::new(pool.clone(), clock.clone()),
            approvals: ApprovalStore::new(
                Proposals::new(pool.clone(), clock.clone()),
                pool.clone(),
            ),
            budgets: BudgetGuard::new(
                pool.clone(),
                clock.clone(),
                Budgets::default(),
                sink.clone(),
            ),
            sink,
            clock,
            ids,
        };
        let assistant = Assistant::new(deps, engine, None).await.unwrap();
        (assistant, pool, owner)
    }

    #[tokio::test]
    async fn a_run_ended_under_its_worker_files_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let (a, pool, owner) = assistant(dir.path()).await;
        let Claim::New(lease) = a
            .start(&owner, None, "salam", None, Extras::default())
            .await
            .unwrap()
        else {
            panic!("not claimed");
        };
        let run = a.inner.runs.get(&lease.run_id).await.unwrap().unwrap();
        let ctx = Ctx {
            lang: None,
            actor: Actor::system(),
            clock: a.inner.clock.clone(),
            ids: a.inner.ids.clone(),
            cause: None,
        };
        assert_eq!(
            a.inner.runs.end_owned_by(&ctx, &owner.sub).await.unwrap(),
            1
        );

        let said = [Message::assistant("done")];
        let settled = a
            .inner
            .chat
            .settle(&ctx, &run, 1, Ending::Answered, &said)
            .await;

        assert!(settled.is_err());
        let n: i64 = sqlx::query_scalar(
            "SELECT (SELECT COUNT(*) FROM agent_message)
                  + (SELECT COUNT(*) FROM engine_chat_turn)",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(n, 0);
    }

    #[tokio::test]
    async fn settle_run_twice_at_once_files_once() {
        let dir = tempfile::tempdir().unwrap();
        let (a, pool, owner) = assistant(dir.path()).await;
        let Claim::New(lease) = a
            .start(&owner, None, "salam", None, Extras::default())
            .await
            .unwrap()
        else {
            panic!("not claimed");
        };
        let journal = &a.inner.chat.journal;
        let doc = json!({"slug": "new", "title": "t", "published": false,
                         "doc": {"sections": []}});
        let step = journal
            .begin(&lease, StepKind::Tool, &json!({}), Source::Untrusted)
            .await
            .unwrap();
        let drafted = json!({"$queued": {"command": "page.create", "input": {"data": doc}},
                             "record": false});
        journal
            .finish(&lease, step, drafted, 0, json!({}))
            .await
            .unwrap();
        let run = a.inner.runs.get(&lease.run_id).await.unwrap().unwrap();
        let ctx = Ctx {
            lang: None,
            actor: Actor::system(),
            clock: a.inner.clock.clone(),
            ids: a.inner.ids.clone(),
            cause: None,
        };
        let said = [Message::assistant("done")];
        let settle = || a.inner.chat.settle(&ctx, &run, 2, Ending::Answered, &said);
        let (one, two) = tokio::join!(settle(), settle());
        assert_eq!(one.unwrap(), two.unwrap());
        for (sql, want) in [
            ("SELECT COUNT(*) FROM changeset", 1),
            ("SELECT COUNT(*) FROM agent_message", 2),
            ("SELECT COUNT(*) FROM engine_chat_turn", 1),
        ] {
            let n: i64 = sqlx::query_scalar(sql).fetch_one(&pool).await.unwrap();
            assert_eq!(n, want, "{sql}");
        }
    }
}
