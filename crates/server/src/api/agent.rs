//! The agent over HTTP: its tools, the chat turn and conversation history.

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{get, post},
};
use karb_core::{
    agent::{self, tools::command_tools},
    auth::Actor,
    ctx::Ctx,
    policy::Decision,
};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/agent/tools", get(tools))
        .route("/agent/chat", post(chat))
        .route("/agent/conversations/{id}", get(conversation))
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
    let ctx = Ctx {
        lang: None,
        actor: Actor::agent_for(&user),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let out = agent::run_turn(
        &state.agent,
        &ctx,
        input.conversation_id.as_deref(),
        &input.text,
    )
    .await?;
    Ok(Json(json!({
        "conversation_id": out.conversation_id,
        "reply": out.reply,
        "changeset_id": out.changeset_id,
    })))
}

/// `{messages: [{role, content}]}`, oldest first, without tool messages;
/// 404 `agent.conversation_not_found` unless it is the caller's.
async fn conversation(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, Problem> {
    require_chat(&state, &user)?;
    let messages = agent::conversation(&state.pool, &user.sub, &id)
        .await
        .map_err(|e| Problem::internal(&e))?
        .ok_or_else(Problem::conversation_not_found)?;
    let messages: Vec<Value> = messages
        .into_iter()
        .filter(|m| m.role != karb_core::capability::Role::Tool)
        .map(|m| json!({"role": m.role, "content": m.content}))
        .collect();
    Ok(Json(json!({ "messages": messages })))
}
