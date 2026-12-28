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
use karb_core::{
    agent::{self, AgentError, tools::command_tools},
    auth::Actor,
    capability::{Message, Picture},
    ctx::Ctx,
    policy::Decision,
    storage::{CHAT_SUBJECT, SITE_SUBJECT, Scope, StorageError},
};
use karb_docs::{Limits, Note, Refusal, sandbox::Sandbox};
use karb_engine::{ChatError, MAX_DOCUMENT_CHARS, TurnDocument, TurnOutcome, TurnProgress};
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

/// Starts the one line the server puts before the person's text when a turn
/// has a context. History hides it ([`shown_content`]); the model sees it.
const CONTEXT_MARK: &str = "[context] ";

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
            let title = page.title.replace(['\n', '\r'], " ");
            Ok(format!(
                "{CONTEXT_MARK}The owner is editing the page with id \"{id}\" \
                 (address /{}, title \"{title}\"). Unless they name another page, \
                 \"this page\" means this one.",
                page.slug
            ))
        }
    }
}

/// A stored user message without the context line the server added.
fn shown_content(content: &str) -> &str {
    match content.strip_prefix(CONTEXT_MARK) {
        Some(rest) => rest.split_once('\n').map_or("", |(_, text)| text),
        None => content,
    }
}

const MAX_TEXT: usize = 2000;
const MAX_ATTACHMENTS: usize = 2;

/// Whether `user` may attach a file of `subject`: one of the site's own, of
/// their own chat, or of a chat whose files they see; never a visitor's or a
/// member's.
fn attachable(state: &AppState, user: &Actor, subject: &str) -> bool {
    subject == SITE_SUBJECT
        || subject == crate::chat_files::subject(&user.sub)
        || (subject.starts_with(CHAT_SUBJECT)
            && matches!(state.policy.check(user, "data:read"), Decision::Allow))
}

/// The attached pictures as a model may be shown them. The switch is asked
/// first, so a refused turn reads no file; then the person must be allowed
/// to read files, and only what [`attachable`] allows is taken.
async fn attached_pictures(
    state: &AppState,
    user: &Actor,
    mut ids: Vec<String>,
) -> Result<Vec<Picture>, Problem> {
    ids.dedup();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    if ids.len() > MAX_ATTACHMENTS {
        return Err(Problem::invalid_field(
            "/attachments",
            "maxItems",
            "at most 2 pictures",
        ));
    }
    match state.policy.check(user, "storage:read") {
        Decision::Allow => {}
        Decision::Deny { .. } => return Err(Problem::forbidden()),
    }
    state
        .agent
        .gate
        .check_pictures()
        .await
        .map_err(|e| Problem::from(AgentError::from(e)))?;
    let mut pictures = Vec::new();
    for id in &ids {
        let kept = state
            .files
            .storage
            .get(id, Scope::All)
            .await
            .map_err(storage_problem)?;
        if !attachable(state, user, &kept.subject_id) {
            return Err(storage_problem(StorageError::NotFound));
        }
        let picture = state
            .files
            .storage
            .picture(id, Scope::Subject(&kept.subject_id))
            .await
            .map_err(storage_problem)?;
        pictures.push(picture);
    }
    Ok(pictures)
}

/// Whether this person can be offered a document to attach: the engine's
/// switch is on, and they may upload and read files.
pub(crate) async fn documents_offered(state: &AppState, user: &Actor) -> bool {
    let may = |perm| matches!(state.policy.check(user, perm), Decision::Allow);
    may("storage:read")
        && may("storage:write")
        && state.assistant.documents_on().await.unwrap_or(false)
}

/// The text of the stored file `id`, for a person with `storage:read`: one of
/// the site's own, or of a chat whose files they see; never a visitor's or a
/// member's file. The switch and the
/// right are asked first, so a refused turn reads no file.
async fn attached_document(
    state: &AppState,
    user: &Actor,
    id: &str,
) -> Result<(TurnDocument, Vec<Note>), Problem> {
    if !state
        .assistant
        .documents_on()
        .await
        .map_err(|e| Problem::internal(&e))?
    {
        return Err(Problem::new(
            StatusCode::CONFLICT,
            "agent.documents_off",
            "this site's assistant does not take documents",
        ));
    }
    match state.policy.check(user, "storage:read") {
        Decision::Allow => {}
        Decision::Deny { .. } => return Err(Problem::forbidden()),
    }
    let limits = Limits {
        max_output_chars: MAX_DOCUMENT_CHARS,
        ..Limits::default()
    };
    // The reading place comes before the file: no more files are held in
    // memory than are being read.
    let readers = *state.readers.get_or_init(Sandbox::this_program);
    let place = readers.place().map_err(refused)?;
    let most = limits.max_input_bytes.min(place.max_input_bytes()) as u64;
    let kept = state
        .files
        .storage
        .get(id, Scope::All)
        .await
        .map_err(storage_problem)?;
    if !attachable(state, user, &kept.subject_id) {
        return Err(storage_problem(StorageError::NotFound));
    }
    if kept.size_bytes.is_some_and(|n| n > most) {
        return Err(refused(Refusal::TooLarge));
    }
    let (file, bytes) = state
        .files
        .storage
        .read(id, Scope::Subject(&kept.subject_id), most)
        .await
        .map_err(storage_problem)?;
    let name = file.filename.clone();
    let read = tokio::task::spawn_blocking(move || place.read(&bytes, &name, &limits))
        .await
        .map_err(|e| Problem::internal(&e.into()))?
        .map_err(refused)?;
    let document = TurnDocument::new(
        &file.id,
        &file.filename,
        &read.text,
        read.truncated,
        read.pages.map(|p| (p.read, p.total)),
    )
    .with_notes(read.notes.iter().map(ToString::to_string).collect());
    Ok((document, read.notes))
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
        Refusal::NotHere => "document.not_here",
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
    let pictures = attached_pictures(&state, &user, input.attachments).await?;
    let document = match &input.document {
        Some(id) => Some(attached_document(&state, &user, id).await?),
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
        let tables = super::daftar::readable_tables(&state, &user).await?;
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

const LISTED: i64 = 20;
const MAX_TITLE: usize = 60;

/// The start of the typed words of a stored user message, on one line; empty
/// when nothing was typed. A row that cannot be read has no title either:
/// the error would quote it into the log.
fn title(stored: Option<&str>) -> String {
    let message = stored.and_then(|c| serde_json::from_str::<Message>(c).ok());
    let typed = message.as_ref().map_or("", |m| shown_content(&m.content));
    let line = typed.split_whitespace().collect::<Vec<_>>().join(" ");
    line.chars().take(MAX_TITLE).collect()
}

/// `{conversations: [{id, title, updated_at}]}`: the caller's own newest
/// [`LISTED`], by the last message. A conversation is theirs as
/// [`conversation`] has it: every message is.
async fn conversations(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Value>, Problem> {
    require_chat(&state, &user)?;
    let rows: Vec<(String, String, Option<String>)> = sqlx::query_as(
        "SELECT m.conversation_id, MAX(m.at) AS updated_at,
                (SELECT u.content FROM agent_message u
                 WHERE u.conversation_id = m.conversation_id AND u.role = 'user'
                 ORDER BY u.seq LIMIT 1)
         FROM agent_message m
         GROUP BY m.conversation_id
         HAVING MIN(m.owner) = ?1 AND MAX(m.owner) = ?1
         ORDER BY updated_at DESC, m.conversation_id DESC
         LIMIT ?2",
    )
    .bind(&user.sub)
    .bind(LISTED)
    .fetch_all(&state.pool)
    .await
    .map_err(|e| Problem::internal(&e.into()))?;
    let conversations: Vec<Value> = rows
        .into_iter()
        .map(|(id, updated_at, first)| {
            json!({"id": id, "title": title(first.as_deref()), "updated_at": updated_at})
        })
        .collect();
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
    let messages = agent::conversation_with_views(&state.pool, &user.sub, &id)
        .await
        .map_err(|e| Problem::internal(&e))?
        .ok_or_else(Problem::conversation_not_found)?;
    let messages: Vec<Value> = messages
        .into_iter()
        .filter(|(m, _)| m.role != karb_core::capability::Role::Tool)
        .map(|(m, view)| {
            let content = if m.role == karb_core::capability::Role::User {
                shown_content(&m.content)
            } else {
                &m.content
            };
            let mut message = json!({"role": m.role, "content": content});
            if !m.pictures.is_empty() {
                message["pictures"] = m.pictures.iter().map(|p| p.file.as_str()).collect();
            }
            if let Some(view) = view {
                message["view"] = view;
            }
            message
        })
        .collect();
    Ok(Json(json!({ "messages": messages })))
}
