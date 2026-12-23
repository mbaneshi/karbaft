//! The agent over HTTP: its tools, the chat turn and conversation history.
//! A caller that can draw a view under a reply says so (`views`): its turn
//! is offered the view tools, and the reply and the history carry the
//! checked tree (UI primitives stage 6b-3).

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem, public::load_page_by_id};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use karb_core::{
    agent::{self, tools::command_tools},
    auth::Actor,
    capability::Message,
    ctx::Ctx,
    policy::Decision,
};
use karb_engine::{ChatError, TurnOutcome, TurnProgress};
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
    /// The caller's own id for this message, to read the turn's steps by
    /// while it runs ([`turn`]).
    #[serde(default)]
    turn_ref: Option<String>,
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
    let mut options = agent::TurnOptions::default();
    if input.views && input.context.is_none() {
        let tables = super::daftar::readable_tables(&state, &user).await?;
        let choices = tables
            .into_iter()
            .filter(|t| t.entity_type.is_some())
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
    if state
        .assistant
        .on()
        .await
        .map_err(|e| Problem::internal(&e))?
    {
        // A turn that can draw a view stays on the kernel's path: the view
        // tools are not the engine's yet. The kill switches still stop it.
        if options.views.is_none() {
            let (conversation_id, turn_ref) = (input.conversation_id, input.turn_ref);
            let out = engine_turn(&state, user, conversation_id, text, turn_ref).await?;
            return Ok(Json(json!({
                "conversation_id": out.conversation_id,
                "reply": out.reply,
                "changeset_id": out.changeset_id,
                "proposal_ids": out.proposal_ids,
                "view": null,
            })));
        }
        if state
            .assistant
            .paused()
            .await
            .map_err(|e| Problem::internal(&e))?
        {
            return Err(ChatError::Paused.into());
        }
    }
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

/// A turn on the engine, spawned so a client that goes away cannot cancel it
/// mid-way.
async fn engine_turn(
    state: &AppState,
    user: Actor,
    conversation_id: Option<String>,
    text: String,
    turn_ref: Option<String>,
) -> Result<TurnOutcome, Problem> {
    let assistant = state.assistant.clone();
    let turn = tokio::spawn(async move {
        assistant
            .chat_marked(
                &user,
                conversation_id.as_deref(),
                &text,
                turn_ref.as_deref(),
            )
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

/// `{messages: [{role, content, view?}]}`, oldest first, without tool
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
            if let Some(view) = view {
                message["view"] = view;
            }
            message
        })
        .collect();
    Ok(Json(json!({ "messages": messages })))
}
