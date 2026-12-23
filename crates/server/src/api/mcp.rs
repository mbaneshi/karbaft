//! The MCP door (#459): `POST /v1/mcp` speaks the Model Context Protocol
//! (JSON-RPC 2.0 over HTTP, one JSON answer per request, no stream) so an
//! outside agent can work with this site.
//!
//! - **Who.** `Authorization: Bearer <access key>` only, never a session. A
//!   key is made by a person (`mcp.key.create`) and acts as that person's
//!   agent ([`Actor::agent_for`]): it never holds more than they do.
//! - **What.** Only what records opted in to: the generated reads of a
//!   record with fields an agent may read (`<type>.read`, `<type>.find`, ADR
//!   0050) and the changes of a record the assistant may propose
//!   (`<type>.create`, `<type>.update`, ADR 0037). Nothing else is listed and
//!   nothing else can be called.
//! - **How.** Every call goes through [`Proposals::submit`], the kernel's
//!   door for a non-human: a read runs, a change becomes a proposal the
//!   owner decides in the inbox, and nothing is written before that.
//!
//! The route exists only in a build with the `mcp` feature, and answers 404
//! while the site's `mcp` module is switched off.
//!
//! [`Proposals::submit`]: karb_core::proposal::Proposals::submit

use crate::{
    api::auth::CurrentUser, api::partial, app::AppState, forms::RateLimiter, problem::Problem,
};
use axum::{
    Json, Router,
    extract::{FromRequestParts, State, rejection::JsonRejection},
    http::{HeaderValue, StatusCode, header, request::Parts},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use chrono::Duration;
use karb_core::{
    agent::tools::{command_name, command_tools},
    auth::{self, Actor, ActorKind, User},
    command::CommandError,
    ctx::Ctx,
    policy::Decision,
    proposal::{Provenance, Submitted, Why, content_hash},
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// The origin of every proposal filed through this door.
pub const ORIGIN: &str = "mcp";
/// At most this many proposals from this door wait at once.
pub const MAX_PENDING: u32 = 20;
/// The module that holds the keys and switches the door on for a site.
const MODULE: &str = "mcp";
/// Protocol versions this door speaks, newest first.
const VERSIONS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/mcp", post(handle))
        .route("/mcp/types", get(types))
}

/// Calls per key per minute.
pub fn limiter() -> RateLimiter {
    RateLimiter::new(120, Duration::minutes(1), 1_000)
}

/// The person behind `Authorization: Bearer <access key>`, with the key's
/// id and label. Any failure is a bare 401: the answer never says whether a
/// key existed, expired or was revoked.
#[derive(Clone)]
pub struct McpCaller {
    pub(crate) user: User,
    pub(crate) key_id: String,
    pub(crate) label: String,
    /// The record types the key is limited to; `None` for no limit.
    types: Option<Vec<String>>,
    /// Whether the key also sees what is not published.
    pub(crate) unpublished: bool,
    /// The commands a key for programs may call over plain HTTP.
    pub(crate) api: Vec<String>,
}

fn unauthorized() -> Response {
    (
        [(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"))],
        Problem::unauthorized(),
    )
        .into_response()
}

impl FromRequestParts<AppState> for McpCaller {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Response> {
        if !state.modules.is_enabled(MODULE) {
            return Err(Problem::module_disabled().into_response());
        }
        let token = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .ok_or_else(unauthorized)?;
        let key = match karb_modules::mcp_key_user(&state.pool, state.clock.now(), token).await {
            Ok(Some(key)) => key,
            Ok(None) => return Err(unauthorized()),
            Err(e) => {
                tracing::warn!(error = %e, "access key lookup failed");
                return Err(unauthorized());
            }
        };
        match auth::user_by_id(&state.pool, &key.user_id).await {
            // A key acts for a person, with the permissions they hold now.
            Ok(Some(user)) if user.kind == ActorKind::Human => Ok(McpCaller {
                user,
                key_id: key.key_id,
                label: key.label,
                types: key.types,
                unpublished: key.unpublished,
                api: key.api,
            }),
            Ok(_) => Err(unauthorized()),
            Err(e) => {
                tracing::warn!(error = %e, "access key user lookup failed");
                Err(unauthorized())
            }
        }
    }
}

/// The commands this door offers `agent`: what records opted in to, of
/// those only what the agent's person may run, and of those only the record
/// types the key is limited to (`types`; `None` for no limit). Without
/// `unpublished`, a type with no public rule has no read at all.
pub(crate) fn offered(
    state: &AppState,
    agent: &Actor,
    types: Option<&[String]>,
    unpublished: bool,
) -> Vec<Value> {
    let within = |type_: &str| types.is_none_or(|t| t.iter().any(|x| x == type_));
    let mut names = BTreeSet::new();
    for def in state.modules.agent_readable() {
        if within(&def.type_) && (unpublished || def.public.is_some()) {
            names.insert(format!("{}.read", def.type_));
            names.insert(format!("{}.find", def.type_));
        }
    }
    for def in state.modules.agent_proposed() {
        if within(&def.type_) {
            names.insert(format!("{}.create", def.type_));
            names.insert(format!("{}.update", def.type_));
        }
    }
    state
        .commands
        .list_for(agent)
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["name"].as_str().is_some_and(|n| names.contains(n)))
        .cloned()
        .collect()
}

/// `GET /v1/mcp/types`, for the keys screen: the record types a key of the
/// signed-in person could reach, each with its label and whether an agent
/// may read it and propose changes to it. Session only; a key never sees it.
async fn types(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Value>, Problem> {
    if !state.modules.is_enabled(MODULE) {
        return Err(Problem::module_disabled());
    }
    if let Decision::Deny { .. } = state.policy.check(&user, "mcp:manage") {
        return Err(Problem::forbidden());
    }
    let agent = Actor::agent_for(&user);
    let names: BTreeSet<String> = offered(&state, &agent, None, true)
        .iter()
        .filter_map(|c| c["name"].as_str().map(str::to_owned))
        .collect();
    let has = |type_: &str, verb: &str| names.contains(&format!("{type_}.{verb}"));
    let mut labels = BTreeMap::new();
    for def in state
        .modules
        .agent_readable()
        .into_iter()
        .chain(state.modules.agent_proposed())
    {
        labels.insert(def.type_.clone(), def.label_plural.clone());
    }
    let items: Vec<Value> = labels
        .iter()
        .map(|(type_, label)| {
            json!({
                "type": type_,
                "label": label,
                "read": has(type_, "read"),
                "propose": has(type_, "create") || has(type_, "update"),
            })
        })
        .filter(|t| t["read"] == true || t["propose"] == true)
        .collect();
    Ok(Json(json!({ "items": items })))
}

fn answer(id: &Value, result: Value) -> Response {
    Json(json!({"jsonrpc": "2.0", "id": id, "result": result})).into_response()
}

fn failure(id: &Value, code: i64, message: &str) -> Response {
    Json(json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}}))
        .into_response()
}

/// The body is read the way every other route reads one (`Json`, under the
/// server's body limit), after the key was checked.
async fn handle(
    State(state): State<AppState>,
    caller: McpCaller,
    body: Result<Json<Value>, JsonRejection>,
) -> Response {
    let Ok(Json(msg)) = body else {
        return failure(&Value::Null, PARSE_ERROR, "the body is not JSON");
    };
    // One message per request: batches left the protocol in 2025-06-18.
    let Some(obj) = msg.as_object() else {
        return failure(&Value::Null, INVALID_REQUEST, "send one JSON-RPC message");
    };
    let method = obj.get("method").and_then(Value::as_str);
    let id = obj.get("id").cloned();
    let (method, id) = match (method, id) {
        (Some(method), Some(id)) => (method, id),
        // Neither a call nor a notification nor an answer.
        (None, None) => return failure(&Value::Null, INVALID_REQUEST, "not a JSON-RPC message"),
        // A notification, or a client's answer to us: nothing to say.
        _ => return StatusCode::ACCEPTED.into_response(),
    };
    let now = state.clock.now();
    // One step under one lock: calls at the same moment cannot all pass.
    if !state.mcp_limits.allow(&caller.key_id, now) {
        let wait = state.mcp_limits.retry_after(&caller.key_id, now);
        let secs = wait.map_or(1, |w| w.num_seconds().max(1)).to_string();
        return (
            [(
                header::RETRY_AFTER,
                HeaderValue::from_str(&secs).expect("digits"),
            )],
            Problem::rate_limited(),
        )
            .into_response();
    }
    let params = obj.get("params").cloned().unwrap_or(Value::Null);
    let agent = Actor::agent_for(&caller.user);
    match method {
        "initialize" => answer(&id, initialize(&params)),
        "ping" => answer(&id, json!({})),
        "tools/list" => answer(&id, json!({"tools": tools(&state, &agent, &caller)})),
        "tools/call" => match call(&state, &caller, agent, &params).await {
            Ok(result) => answer(&id, result),
            Err(message) => failure(&id, INVALID_PARAMS, &message),
        },
        _ => failure(&id, METHOD_NOT_FOUND, "this door offers tools only"),
    }
}

/// What a key that sees published records only is told when it asks for more.
pub(crate) const PUBLISHED_ONLY: &str = "this key sees published records only";

/// Holds a record read of such a key to published rows; `false`: it asked for
/// others. An agent carries its person's right to edit, which would show it
/// every row. One rule for both doors.
pub(crate) fn published_only(command: &str, input: &mut Value) -> bool {
    if !(command.ends_with(".read") || command.ends_with(".find")) {
        return true;
    }
    if input.get("rows").is_some_and(|r| r != "public") {
        return false;
    }
    input["rows"] = json!("public");
    true
}

/// Which rows to read is not such a key's to choose.
pub(crate) fn hide_rows(schema: &mut Value) {
    if let Some(props) = schema["properties"].as_object_mut() {
        props.remove("rows");
    }
}

fn initialize(params: &Value) -> Value {
    let asked = params["protocolVersion"].as_str().unwrap_or_default();
    let version = VERSIONS
        .iter()
        .find(|v| **v == asked)
        .copied()
        .unwrap_or(VERSIONS[0]);
    json!({
        "protocolVersion": version,
        "capabilities": {"tools": {}},
        "serverInfo": {"name": "karb", "version": env!("KARB_VERSION")},
        "instructions": "You work for the owner of this site, as their agent. \
            Reads return only the fields the site lets an agent see. An update takes \
            the id, the version and only the fields to change. A change is never \
            applied directly: it becomes a proposal that the owner approves or rejects in \
            the site's inbox, and the tool result gives you its id. Tell the owner to \
            look in their inbox; do not say a change was made until they approve it.",
    })
}

fn tools(state: &AppState, agent: &Actor, caller: &McpCaller) -> Vec<Value> {
    let types = caller.types.as_deref();
    let mut list = offered(state, agent, types, caller.unpublished);
    for c in &mut list {
        let Some(name) = c["name"].as_str().map(str::to_owned) else {
            continue;
        };
        let schema = c["input_schema"].take();
        c["input_schema"] = partial::door_schema(state, &name, schema);
        if !caller.unpublished {
            hide_rows(&mut c["input_schema"]);
        }
    }
    command_tools(&Value::Array(list))
        .into_iter()
        .map(|t| {
            json!({
                "name": t.name,
                "description": t.description,
                "inputSchema": t.parameters,
            })
        })
        .collect()
}

/// One tool call. `Err` is a call this door refuses to make (unknown tool,
/// malformed arguments); a command that ran and failed is an `Ok` result
/// with `isError`, as the protocol asks, so the model can read why.
async fn call(
    state: &AppState,
    caller: &McpCaller,
    agent: Actor,
    params: &Value,
) -> Result<Value, String> {
    let name = params["name"].as_str().ok_or("params.name is required")?;
    let command = command_name(name);
    let types = caller.types.as_deref();
    if !offered(state, &agent, types, caller.unpublished)
        .iter()
        .any(|c| c["name"] == command.as_str())
    {
        return Err(format!("unknown tool: {name}"));
    }
    let mut input = match params.get("arguments") {
        None | Some(Value::Null) => json!({}),
        Some(v @ Value::Object(_)) => v.clone(),
        Some(_) => return Err("params.arguments must be an object".to_owned()),
    };
    if !caller.unpublished && !published_only(&command, &mut input) {
        return Err(PUBLISHED_ONLY.to_owned());
    }
    let ctx = Ctx {
        lang: None,
        actor: agent,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        // Which key acted, on every event this call writes.
        cause: Some(format!("mcp:{}", caller.key_id)),
    };
    // The same request again, while its proposal waits, files nothing new.
    let key = format!("{}:{}", caller.key_id, content_hash(&command, &input));
    let summary = format!("درخواست «{}» از بیرون: {command}", caller.label);
    let why = Why {
        origin: ORIGIN,
        key: &key,
        summary: &summary,
        provenance: Provenance::Untrusted,
    };
    let whole = match partial::fill(state, &command, input.clone()).await {
        Ok(whole) => whole,
        Err(e) => return Ok(refused(&e)),
    };
    Ok(
        match state.proposals.submit(&ctx, &command, whole, why).await {
            Ok(Submitted::Ran(value)) => {
                let mut result = json!({
                    "content": [{"type": "text", "text": value.to_string()}],
                    "isError": false,
                });
                if value.is_object() {
                    result["structuredContent"] = value;
                }
                result
            }
            Ok(Submitted::Proposed(id)) => {
                let mut said = format!(
                    "Nothing was changed. This change needs the owner's approval and now \
                     waits in the site's inbox as proposal {id}."
                );
                let mut content = json!({"status": "proposed", "proposal_id": id});
                if let Some(kept) = partial::kept(state, &command, &input) {
                    if !kept.is_empty() {
                        said = format!("{said} Kept as they are: {}.", kept.join(", "));
                    }
                    content["kept"] = kept.into();
                }
                json!({
                    "content": [{"type": "text", "text": said}],
                    "structuredContent": content,
                    "isError": false,
                })
            }
            Err(e) => refused(&partial::guard(state, &command, &input, e)),
        },
    )
}

/// A command's refusal as a tool result the model can act on. An internal
/// error says only that: its text may hold what a caller must not see.
fn refused(e: &CommandError) -> Value {
    let text = match e {
        CommandError::Other(err) => {
            tracing::error!(error = %err, "a tool call failed");
            "internal: the site could not do this now".to_owned()
        }
        CommandError::Invalid(errors) => {
            let fields: Vec<String> = errors
                .iter()
                .map(|(pointer, message)| format!("{pointer} {message}"))
                .collect();
            format!("{}: {}", e.code(), fields.join("; "))
        }
        other => format!("{}: {other}", other.code()),
    };
    json!({"content": [{"type": "text", "text": text}], "isError": true})
}
