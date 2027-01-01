//! The MCP door (#459): `POST /v1/mcp` speaks the Model Context Protocol
//! (JSON-RPC 2.0 over HTTP, one JSON answer per request, no stream) so an
//! outside agent can work with this site.
//!
//! - **Who.** `Authorization: Bearer <access key>` only, never a session. A
//!   key is made by a person (`mcp.key.create`) and acts as that person's
//!   agent: it never holds more than they do.
//! - **What.** Only what records opted in to: the generated reads of a record
//!   with fields an agent may read (`<type>.read`, `<type>.find`, ADR 0050)
//!   and the changes of a record the assistant may propose (`<type>.create`,
//!   `<type>.update`, ADR 0037). Nothing else is listed and nothing else can
//!   be called.
//! - **How.** Every call goes through the kernel's door for a non-human: a
//!   read runs, a change becomes a proposal the owner decides in the inbox,
//!   and nothing is written before that.
//!
//! The addresses exist only in a build with the `mcp` feature, and say the
//! module is off while the site's `mcp` module is switched off.

use crate::{let_in, named};
use chrono::{DateTime, Utc};
use karb_core::sdk::{
    Address, AgentRefused, Answer, CommandError, Db, KeyHolder, Method, ModuleBuilder, Refuse,
    Request, Submitted, Takes, Who, async_trait,
};
use serde_json::{Value, json};

/// The origin of every proposal filed through this door.
const ORIGIN: &str = "mcp";
/// Protocol versions this door speaks, newest first.
const VERSIONS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

/// Calls per key per minute.
pub(crate) const CALLS: &str = "mcp-calls";
/// The largest message read.
const BODY: usize = 2 * 1024 * 1024;

/// What a key that sees published records only is told when it asks for more.
pub(crate) const PUBLISHED_ONLY: &str = "this key sees published records only";

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.limit(CALLS, 120, std::time::Duration::from_secs(60));
    m.address(Call);
    crate::http::register(m);
    crate::screen::register(m);
}

/// `POST /v1/mcp`.
struct Call;

#[async_trait]
impl Address for Call {
    fn path(&self) -> &'static str {
        "/v1/mcp"
    }
    fn who(&self) -> Who {
        Who::Key
    }
    fn method(&self) -> Method {
        Method::Post
    }
    fn takes(&self) -> Takes {
        Takes::Bytes(BODY)
    }
    async fn key(
        &self,
        db: &Db,
        now: DateTime<Utc>,
        token: &str,
    ) -> Result<Option<KeyHolder>, CommandError> {
        let found = let_in(db, now, token).await?;
        Ok(found.map(|(key, _)| KeyHolder {
            person: key.user_id,
            cause: format!("mcp:{}", key.key_id),
            id: key.key_id,
            types: key.types,
            unpublished: key.unpublished,
            // What a key for programs was given is nothing at this door.
            commands: None,
            also: Vec::new(),
            share: false,
        }))
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        // A body that is not JSON by its type and its text is one failure.
        let Some(msg) = sent(&req) else {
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
            (None, None) => {
                return failure(&Value::Null, INVALID_REQUEST, "not a JSON-RPC message");
            }
            // A notification, or a client's answer to us: nothing to say.
            _ => return data(202, Value::Null),
        };
        // The key was checked as it came in; here only which one it is.
        let header = req.header("authorization").unwrap_or_default();
        let token = header.strip_prefix("Bearer ").unwrap_or_default().trim();
        let mut read = req.read().await?;
        let (key_id, label) = named(&mut read, token).await?;
        drop(read);
        // One step under one lock: calls at the same moment cannot all pass.
        let _counted = req.limit(&[(CALLS, &key_id)])?;
        let params = obj.get("params").cloned().unwrap_or(Value::Null);
        match method {
            "initialize" => result(&id, initialize(&params, req.site().version)),
            "ping" => result(&id, json!({})),
            "tools/list" => {
                let tools: Vec<Value> = req
                    .agent()?
                    .offered()
                    .into_iter()
                    .map(|o| {
                        json!({
                            "name": o.tool,
                            "description": o.about,
                            "inputSchema": o.parameters(),
                        })
                    })
                    .collect();
                result(&id, json!({"tools": tools}))
            }
            "tools/call" => match call(&req, &label, &params).await? {
                Ok(done) => result(&id, done),
                Err(message) => failure(&id, INVALID_PARAMS, &message),
            },
            _ => failure(&id, METHOD_NOT_FOUND, "this door offers tools only"),
        }
    }
}

/// The message, when the body is JSON and says it is.
pub(crate) fn sent(req: &Request) -> Option<Value> {
    let said = req.header("content-type")?.split(';').next()?.trim();
    let said = said.to_ascii_lowercase();
    let (kind, sub) = said.split_once('/')?;
    if kind != "application" || !(sub == "json" || sub.ends_with("+json")) {
        return None;
    }
    serde_json::from_slice(req.bytes().ok()?).ok()
}

fn data(status: u16, body: Value) -> Result<Answer, Refuse> {
    Ok(Answer::Data { status, body })
}

fn result(id: &Value, result: Value) -> Result<Answer, Refuse> {
    data(200, json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

fn failure(id: &Value, code: i64, message: &str) -> Result<Answer, Refuse> {
    let error = json!({"code": code, "message": message});
    data(200, json!({"jsonrpc": "2.0", "id": id, "error": error}))
}

fn initialize(params: &Value, build: &str) -> Value {
    let asked = params["protocolVersion"].as_str().unwrap_or_default();
    let version = VERSIONS
        .iter()
        .find(|v| **v == asked)
        .copied()
        .unwrap_or(VERSIONS[0]);
    json!({
        "protocolVersion": version,
        "capabilities": {"tools": {}},
        "serverInfo": {"name": "karb", "version": build},
        "instructions": "You work for the owner of this site, as their agent. \
            Reads return only the fields the site lets an agent see. An update takes \
            the id, the version and only the fields to change. A change is never \
            applied directly: it becomes a proposal that the owner approves or rejects in \
            the site's inbox, and the tool result gives you its id. Tell the owner to \
            look in their inbox; do not say a change was made until they approve it.",
    })
}

/// One tool call. The inner `Err` is a call this door refuses to make
/// (unknown tool, malformed arguments); a command that ran and failed is a
/// result with `isError`, as the protocol asks, so the model can read why.
async fn call(req: &Request, label: &str, params: &Value) -> Result<Result<Value, String>, Refuse> {
    let Some(name) = params["name"].as_str() else {
        return Ok(Err("params.name is required".to_owned()));
    };
    let command = name.replace("__", ".");
    let unknown = || Ok(Err(format!("unknown tool: {name}")));
    let door = req.agent()?;
    if !door.offered().iter().any(|o| o.command == command) {
        return unknown();
    }
    let mut input = match params.get("arguments") {
        None | Some(Value::Null) => json!({}),
        Some(v @ Value::Object(_)) => v.clone(),
        Some(_) => return Ok(Err("params.arguments must be an object".to_owned())),
    };
    if !door.held(&command, &mut input) {
        return Ok(Err(PUBLISHED_ONLY.to_owned()));
    }
    let summary = format!("درخواست «{label}» از بیرون: {command}");
    // The same request again, while its proposal waits, files nothing new.
    let filed = door.submit(&command, &input, ORIGIN, &summary).await;
    Ok(Ok(match filed {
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
            if let Some(kept) = door.kept(&command, &input) {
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
        Err(AgentRefused::Command(e)) => refused(&e),
        // Both are asked above, so that they answer before anything else.
        Err(AgentRefused::NotOffered) => return unknown(),
        Err(AgentRefused::OthersAsked) => return Ok(Err(PUBLISHED_ONLY.to_owned())),
        // Only a filing that names a share meets these.
        Err(AgentRefused::Uncounted(e)) => refused(&CommandError::Other(e.into())),
        Err(AgentRefused::ShareFull) => return Ok(Err("too many changes wait".to_owned())),
    }))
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
