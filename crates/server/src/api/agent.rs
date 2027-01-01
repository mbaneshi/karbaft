//! The agent over HTTP: its tools, the chat turn and conversation history.
//! A caller that can draw a view under a reply says so (`views`): its turn
//! is offered the view tools, and the reply and the history carry the
//! checked tree (UI primitives stage 6b-3).
//! A turn may carry one stored document: its text is read in a child process,
//! put in that turn only, and needs the site's engine switch.

use crate::{
    api::auth::CurrentUser, app::AppState, problem::Problem, public::load_page_by_id,
    storage::problem as storage_problem,
};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use karb_core::{auth::Actor, command_tools::command_tools, ctx::Ctx, policy::Decision};
use karb_docs::{Note, Refusal, sandbox::Sandbox};
use karb_engine::agent;
use karb_engine::chat::{self, AttachError};
use karb_engine::{ChatError, TurnDocument, TurnOutcome, TurnProgress};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/agent/tools", get(tools))
        .route("/agent/chat", post(chat))
        .route("/agent/conversations", get(conversations))
        .route("/agent/conversations/{id}", get(conversation))
        .route("/agent/turns/{turn_ref}", get(turn))
}

/// The actor's permitted commands as OpenAI-style function tools.
async fn tools(State(state): State<AppState>, CurrentUser(user): CurrentUser) -> Json<Value> {
    let tools: Vec<Value> = command_tools(&state.commands.list_for(&user))
        .into_iter()
        .map(|t| {
            json!({
                "type": "function",
                "function": {
                    "name": t.name,
                    "description": t.description,
                    "parameters": t.parameters,
                }
            })
        })
        .collect();
    Json(json!({ "tools": tools }))
}

fn require_chat(state: &AppState, user: &Actor) -> Result<(), Problem> {
    match state.policy.check(user, "agent:chat") {
        Decision::Allow => Ok(()),
        Decision::Deny { .. } => Err(Problem::forbidden()),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChatIn {
    conversation_id: Option<String>,
    text: String,
    /// What the person is looking at, so the turn knows which page "this
    /// page" is (conversation-first editing, slice 1).
    #[serde(default)]
    context: Option<ChatContext>,
    /// The caller can draw a view under the reply (the assistant screen).
    #[serde(default)]
    views: bool,
    /// A stored file, by id, whose text goes into this turn.
    #[serde(default)]
    document: Option<String>,
    /// The caller's own id for this message, to read the turn's steps by
    /// while it runs ([`turn`]).
    #[serde(default)]
    turn_ref: Option<String>,
    /// Stored pictures of the site's own, by file id, for the assistant to
    /// read with this message (`ai.pictures`).
    #[serde(default)]
    attachments: Vec<String>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum ChatContext {
    Page { id: String },
}

/// The context line for a page the person may read: 404 `entity.not_found`
/// when there is no such page, 403 without `page:read`.
async fn context_line(
    state: &AppState,
    user: &Actor,
    ctx: &ChatContext,
) -> Result<String, Problem> {
    match ctx {
        ChatContext::Page { id } => {
            match state.policy.check(user, "page:read") {
                Decision::Allow => {}
                Decision::Deny { .. } => return Err(Problem::forbidden()),
            }
            let page = load_page_by_id(state, id)
                .await
                .map_err(|e| Problem::internal(&e))?
                .ok_or_else(Problem::entity_not_found)?;
            Ok(karb_engine::chat::page_context_line(
                id,
                &page.slug,
                &page.title,
            ))
        }
    }
}

const MAX_TEXT: usize = 2000;

/// Whether this person can be offered a document to attach: the engine's
/// switch is on, and they may upload and read files.
pub(crate) async fn documents_offered(state: &AppState, user: &Actor) -> bool {
    let may = |perm| matches!(state.policy.check(user, perm), Decision::Allow);
    may("storage:read")
        && may("storage:write")
        && state.assistant.documents_on().await.unwrap_or(false)
}

/// Why a file was not taken into the turn, as this door says it.
fn not_taken(why: AttachError) -> Problem {
    match why {
        AttachError::Forbidden => Problem::forbidden(),
        AttachError::TooMany => {
            Problem::invalid_field("/attachments", "maxItems", "at most 2 pictures")
        }
        AttachError::DocumentsOff => Problem::new(
            StatusCode::CONFLICT,
            "agent.documents_off",
            "this site's assistant does not take documents",
        ),
        AttachError::Storage(e) => storage_problem(e),
        AttachError::Refused(why) => refused(why),
        AttachError::Agent(e) => e.into(),
        AttachError::Internal(e) => Problem::internal(&e),
    }
}

/// A note as the dashboard names it, which has its own words per language.
fn note_json(note: &Note) -> Value {
    match note {
        Note::PicturePages(count) => json!({"kind": "picture_pages", "count": count}),
        Note::PictureText => json!({"kind": "picture_text"}),
        Note::HeadersFooters => json!({"kind": "headers_footers"}),
        Note::Footnotes => json!({"kind": "footnotes"}),
        Note::Comments => json!({"kind": "comments"}),
        Note::HiddenSheets => json!({"kind": "hidden_sheets"}),
        Note::HiddenRows => json!({"kind": "hidden_rows"}),
    }
}

/// Why a file gave no text, as a code of its own and a fixed sentence.
fn refused(why: Refusal) -> Problem {
    let code = match why {
        Refusal::TooLarge => "document.too_large",
        Refusal::UnpacksTooLarge => "document.unpacks_too_large",
        Refusal::TooSlow => "document.too_slow",
        Refusal::Protected => "document.protected",
        Refusal::NoTextLayer => "document.no_text",
        Refusal::Unreadable => "document.unreadable",
        Refusal::Unsupported => "document.unsupported",
        Refusal::Busy => "document.busy",
        Refusal::NoRoom => "document.no_room",
    };
    let status = match why {
        Refusal::Busy | Refusal::NoRoom => StatusCode::TOO_MANY_REQUESTS,
        _ => StatusCode::UNPROCESSABLE_ENTITY,
    };
    Problem::new(status, code, why.to_string())
}

/// One agent turn as the agent of the signed-in person.
async fn chat(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    body: Result<Json<ChatIn>, axum::extract::rejection::JsonRejection>,
) -> Result<Json<Value>, Problem> {
    require_chat(&state, &user)?;
    let Json(input) = body?;
    let len = input.text.chars().count();
    if input.text.trim().is_empty() || len > MAX_TEXT {
        return Err(Problem::invalid_field(
            "/text",
            if len > MAX_TEXT {
                "maxLength"
            } else {
                "minLength"
            },
            "text must be 1 to 2000 characters",
        ));
    }
    if let Some(turn_ref) = &input.turn_ref
        && !super::bot::valid_turn_ref(turn_ref)
    {
        return Err(super::bot::bad_turn_ref());
    }
    // The view tools go to a caller that can draw a view and is not editing
    // a page. A table a view may list is one this person may open: the same
    // list `GET /v1/daftar/tables` gives them, the records' tables of it.
    let policy = &*state.policy;
    let storage = &state.files.storage;
    let pictures = chat::pictures(policy, &state.agent.gate, storage, &user, input.attachments)
        .await
        .map_err(not_taken)?;
    let document = match &input.document {
        Some(id) => {
            let on = state
                .assistant
                .documents_on()
                .await
                .map_err(|e| Problem::internal(&e))?;
            let readers = *state.readers.get_or_init(Sandbox::this_program);
            let taken = chat::document(on, policy, storage, readers, &user, id).await;
            Some(taken.map_err(not_taken)?)
        }
        None => None,
    };
    let after_document = match &input.conversation_id {
        Some(id) => state
            .assistant
            .had_document(&user.sub, id)
            .await
            .map_err(|e| Problem::internal(&e))?,
        None => false,
    };
    // Such a conversation continues on the engine only, which files what it
    // proposes as untrusted.
    if after_document
        && !state
            .assistant
            .on()
            .await
            .map_err(|e| Problem::internal(&e))?
    {
        return Err(Problem::new(
            StatusCode::CONFLICT,
            "agent.conversation_needs_engine",
            "this conversation had a document; start a new one",
        ));
    }
    // A document turn, and each one after it, is the engine's.
    let engine_only = document.is_some() || after_document;
    let mut options = agent::TurnOptions {
        pictures,
        ..Default::default()
    };
    if input.views && input.context.is_none() {
        let tables = karb_daftar::tables_of(&state.modules, &state.pool, &user)
            .await
            .map_err(|e| Problem::internal(&anyhow::anyhow!(e)))?;
        let withheld = state.modules.withheld_tables();
        let choices = tables
            .into_iter()
            .filter(|t| t.entity_type.is_some())
            .filter(|t| !withheld.iter().any(|p| t.name.starts_with(p)))
            .map(|t| agent::Choice {
                label: t.label.unwrap_or_else(|| t.name.clone()),
                value: t.name,
            })
            .collect();
        options.views = Some([("daftar.browse.table".to_owned(), choices)].into());
    }
    let text = match &input.context {
        Some(c) => format!("{}\n{}", context_line(&state, &user, c).await?, input.text),
        None => input.text,
    };
    let id = input.conversation_id.as_deref();
    // Such a turn never falls back to the kernel's path, even when the
    // switch is turned off while it is being set up.
    if engine_only
        || state
            .assistant
            .on()
            .await
            .map_err(|e| Problem::internal(&e))?
    {
        let read = document.as_ref().map(|(d, notes)| {
            let pages = d.pages();
            json!({"truncated": d.truncated(), "chars": d.chars(),
                   "pages_read": pages.map(|p| p.0), "pages_total": pages.map(|p| p.1),
                   "notes": notes.iter().map(note_json).collect::<Vec<_>>()})
        });
        let out = engine_turn(
            &state,
            user,
            input.conversation_id,
            text,
            options,
            document.map(|d| d.0),
            input.turn_ref,
        )
        .await?;
        let mut body = json!({
            "conversation_id": out.conversation_id,
            "reply": out.reply,
            "changeset_id": out.changeset_id,
            "proposal_ids": out.proposal_ids,
            "view": out.view,
        });
        if let Some(read) = read {
            body["document"] = read;
        }
        return Ok(Json(body));
    }
    refuse_if_paused(&state).await?;
    let ctx = Ctx {
        lang: None,
        actor: Actor::agent_for(&user),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let out = agent::run_turn_with(&state.agent, &ctx, id, &text, options).await?;
    Ok(Json(json!({
        "conversation_id": out.conversation_id,
        "reply": out.reply,
        "changeset_id": out.changeset_id,
        "proposal_ids": out.proposal_ids,
        "view": out.view,
    })))
}

/// The kernel's chat stops on the engine's switches too: "stop all agents"
/// and the assistant's own role paused. The same check and the same answer
/// as the engine's path (`agent.paused`, nothing begun), made before the
/// kernel's turn stores anything or calls a model. A turn already running
/// is not stopped half way; only the engine's path can do that (#834).
pub(crate) async fn refuse_if_paused(state: &AppState) -> Result<(), Problem> {
    if assistant_paused(state).await? {
        return Err(ChatError::Paused.into());
    }
    Ok(())
}

/// Whether the engine's switches stop the assistant now.
pub(crate) async fn assistant_paused(state: &AppState) -> Result<bool, Problem> {
    state
        .assistant
        .paused()
        .await
        .map_err(|e| Problem::internal(&e))
}

/// A turn on the engine, spawned so a client that goes away cannot cancel it
/// mid-way.
async fn engine_turn(
    state: &AppState,
    user: Actor,
    conversation_id: Option<String>,
    text: String,
    options: agent::TurnOptions,
    document: Option<TurnDocument>,
    turn_ref: Option<String>,
) -> Result<TurnOutcome, Problem> {
    let assistant = state.assistant.clone();
    let turn = tokio::spawn(async move {
        let id = conversation_id.as_deref();
        assistant
            .ask(&user, id, &text, options, document, turn_ref.as_deref())
            .await
    });
    match turn.await {
        Ok(result) => Ok(result?),
        Err(e) => {
            tracing::error!(panicked = e.is_panic(), "chat turn task failed");
            Err(Problem::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal",
                "internal server error",
            ))
        }
    }
}

/// `{conversations: [{id, title, updated_at}]}`: the caller's own newest, by
/// the last message.
async fn conversations(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Value>, Problem> {
    require_chat(&state, &user)?;
    let conversations = chat::conversations(&state.pool, &user.sub)
        .await
        .map_err(|e| Problem::internal(&e))?;
    Ok(Json(json!({ "conversations": conversations })))
}

/// What the caller's turn marked `turn_ref` is doing: `{state, steps: [{kind,
/// tool, status}]}`. Only a turn on the engine has steps. 404
/// `agent.turn_not_found` when the caller has no such turn (yet).
async fn turn(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(turn_ref): Path<String>,
) -> Result<Json<TurnProgress>, Problem> {
    require_chat(&state, &user)?;
    state
        .assistant
        .turn_progress(&user.sub, &turn_ref)
        .await
        .map_err(|e| Problem::internal(&e))?
        .map(Json)
        .ok_or_else(Problem::turn_not_found)
}

/// `{messages: [{role, content, pictures?, view?}]}`, oldest first, without tool
/// messages; `view` only on a reply that carries one and still passes the
/// check. 404 `agent.conversation_not_found` unless it is the caller's.
async fn conversation(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, Problem> {
    require_chat(&state, &user)?;
    let messages = chat::messages(&state.pool, &user.sub, &id)
        .await
        .map_err(|e| Problem::internal(&e))?
        .ok_or_else(Problem::conversation_not_found)?;
    Ok(Json(json!({ "messages": messages })))
}
