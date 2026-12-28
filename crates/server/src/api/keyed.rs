//! The engine by code: the MCP door's keys over plain HTTP.
//!
//! - `GET /v1/api/openapi.json`: what this key may call, and how.
//! - `POST /v1/api/commands/{name}`: the body is the command's input.
//! - `GET /v1/api/proposals/{id}`: what became of a call that waits.
//! - `GET /v1/api/names`: for the keys screen, signed-in people only.
//!
//! **Guarantees.** A key acts as its maker's agent and never holds more. It
//! calls only the commands chosen when it was made, and of those only the
//! reviewed ones ([`surface`]). A call goes through [`Proposals::submit`], the
//! kernel's door for a non-human: a read runs, a change waits for the owner.
//!
//! [`Proposals::submit`]: karb_core::proposal::Proposals::submit

use super::{
    mcp::{McpCaller, PUBLISHED_ONLY, hide_rows, offered, published_only},
    partial,
};
use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use chrono::{DateTime, Duration, SecondsFormat::Millis, Utc};
use karb_core::{
    auth::Actor,
    command::{CommandError, FieldErrors},
    ctx::Ctx,
    policy::Decision,
    proposal::{ProposalStatus, Provenance, Submitted, Why, content_hash},
};
use serde_json::{Map, Value, json};
use sqlx::SqlitePool;
use std::collections::BTreeMap;
use std::time::Instant;

/// The origin of every proposal filed through this door.
pub const ORIGIN: &str = "api";
/// The version of what `openapi.json` describes. It moves whenever a command
/// a key may call changes its input (`tests/api_contract.rs` holds that).
pub const API_VERSION: &str = "1.4.0";
/// Commands a key may call besides the record reads and proposals. Reviewed:
/// each answers without personal data.
const COMMANDS: &[(&str, &str)] = &[("appointment.find_slots", "دیدن وقت‌های خالی نوبت")];
const MODULE: &str = "mcp";
/// How long a call that claimed an `Idempotency-Key` may take before another
/// with the same key may run in its place: longer than any call takes.
const CLAIM_SECS: i64 = 60;
/// How long an `Idempotency-Key` is remembered, in hours (the module's).
const REPLAY_HOURS: i64 = 24;
/// How many changes of one key may wait at once: half of the door's room, so
/// that one key never fills it.
pub const PER_KEY_PENDING: i64 = super::mcp::MAX_PENDING as i64 / 2;
/// Held from counting a key's waiting changes to filing the next one.
static FILING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/openapi.json", get(openapi))
        .route("/api/commands/{name}", post(run))
        .route("/api/proposals/{id}", get(proposal))
        .route("/api/names", get(names))
}

/// One command a key can be given: what it does in the owner's words, and
/// whether a call waits for the owner.
pub struct Grantable {
    pub label: String,
    pub waits: bool,
    /// A read only a key that also sees unpublished records can make.
    pub unpublished_only: bool,
}

/// Every command a key could be given on this site, for a caller who is
/// `agent`: the MCP door's offer and [`COMMANDS`]. Without `unpublished`, a
/// record type with no public rule has no read at all.
pub fn surface(state: &AppState, agent: &Actor, unpublished: bool) -> BTreeMap<String, Grantable> {
    let mut labels = BTreeMap::new();
    for def in state.modules.agent_readable() {
        labels.insert(
            format!("{}.read", def.type_),
            format!("دیدن یک مورد از «{}»", def.label_plural),
        );
        labels.insert(
            format!("{}.find", def.type_),
            format!("جست‌وجو در «{}»", def.label_plural),
        );
    }
    for def in state.modules.agent_proposed() {
        labels.insert(
            format!("{}.create", def.type_),
            format!("پیشنهاد افزودن به «{}»", def.label_plural),
        );
        labels.insert(
            format!("{}.update", def.type_),
            format!("پیشنهاد تغییر در «{}»", def.label_plural),
        );
    }
    let offered = offered(state, agent, None, unpublished);
    let published: Vec<Value> = if unpublished {
        super::mcp::offered(state, agent, None, false)
    } else {
        Vec::new()
    };
    let mine = state.commands.list_for(agent);
    let extra = mine
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            let name = c["name"].as_str()?;
            let (_, label) = COMMANDS.iter().find(|(n, _)| *n == name)?;
            labels.insert(name.to_owned(), (*label).to_owned());
            Some(c.clone())
        })
        .collect::<Vec<_>>();
    offered
        .iter()
        .chain(&extra)
        .filter_map(|c| {
            let name = c["name"].as_str()?;
            Some((
                name.to_owned(),
                Grantable {
                    label: labels.get(name)?.clone(),
                    waits: c["autonomy"] != "auto",
                    unpublished_only: unpublished
                        && (name.ends_with(".read") || name.ends_with(".find"))
                        && !published.iter().any(|p| p["name"] == name),
                },
            ))
        })
        .collect()
}

/// Refuses, as the key is made, a program key that could never make a read it
/// names: a type with no public rule is read only with the box ticked. The
/// call itself is refused too ([`granted`]).
pub fn check_new_key(state: &AppState, input: &Value) -> Result<(), CommandError> {
    if input["unpublished"] == true {
        return Ok(());
    }
    let names = input["api"].as_array().into_iter().flatten();
    let unreadable = names.filter_map(Value::as_str).any(|name| {
        name.split_once('.')
            .filter(|(_, verb)| matches!(*verb, "read" | "find"))
            .and_then(|(type_, _)| state.modules.entity(type_))
            .is_some_and(|def| def.public.is_none())
    });
    if !unreadable {
        return Ok(());
    }
    let mut errors = FieldErrors::default();
    errors.insert(
        "/api".to_owned(),
        "mcp.api_unpublished".to_owned(),
        "a read of a record type with no published state needs unpublished".to_owned(),
    );
    Err(CommandError::Invalid(errors))
}

/// The commands `caller` may call now.
fn granted(state: &AppState, caller: &McpCaller) -> BTreeMap<String, Grantable> {
    let agent = Actor::agent_for(&caller.user);
    let mut all = surface(state, &agent, caller.unpublished);
    all.retain(|name, _| caller.api.iter().any(|n| n == name));
    all
}

/// One answer before it is sent: also what is kept for a repeat.
struct Answer {
    status: StatusCode,
    body: Value,
}

impl Answer {
    fn problem(status: StatusCode, code: &str, detail: &str) -> Answer {
        Answer {
            status,
            body: json!({
                "type": "about:blank",
                "title": status.canonical_reason().unwrap_or_default(),
                "status": status.as_u16(),
                "code": code,
                "detail": detail,
            }),
        }
    }
}

impl IntoResponse for Answer {
    fn into_response(self) -> Response {
        let kind = if self.status.is_success() {
            "application/json"
        } else {
            "application/problem+json"
        };
        (
            self.status,
            [(header::CONTENT_TYPE, HeaderValue::from_static(kind))],
            self.body.to_string(),
        )
            .into_response()
    }
}

/// Counts the call against the key's minute, or says how long to wait.
fn limited(state: &AppState, caller: &McpCaller) -> Option<Response> {
    let now = state.clock.now();
    // One step under one lock: calls at the same moment cannot all pass.
    if state.mcp_limits.allow(&caller.key_id, now) {
        return None;
    }
    let wait = state.mcp_limits.retry_after(&caller.key_id, now);
    let secs = wait.map_or(1, |w| w.num_seconds().max(1)).to_string();
    Some(
        (
            [(
                header::RETRY_AFTER,
                HeaderValue::from_str(&secs).expect("digits"),
            )],
            Problem::rate_limited(),
        )
            .into_response(),
    )
}

/// The one line every call leaves: which key, what, how it ended and how
/// long it took. Never what was sent or answered.
fn log(caller: &McpCaller, what: &str, status: StatusCode, from: Instant) {
    tracing::info!(
        key = %caller.key_id,
        call = what,
        status = status.as_u16(),
        ms = u64::try_from(from.elapsed().as_millis()).unwrap_or(u64::MAX),
        "api call"
    );
}

async fn run(
    State(state): State<AppState>,
    caller: McpCaller,
    Path(name): Path<String>,
    headers: HeaderMap,
    body: Result<Json<Value>, JsonRejection>,
) -> Response {
    let from = Instant::now();
    if let Some(wait) = limited(&state, &caller) {
        log(&caller, "limited", wait.status(), from);
        return wait;
    }
    // A name from the address goes to the log only once it is known.
    let grant = granted(&state, &caller).remove(&name);
    let known = grant.is_some();
    let waits = grant.is_some_and(|g| g.waits);
    if !known {
        let answer = Answer::problem(
            StatusCode::FORBIDDEN,
            "api.not_granted",
            "این کلید اجازهٔ این کار را ندارد.",
        );
        log(&caller, "unknown", answer.status, from);
        return answer.into_response();
    }
    let mut input = match body {
        Ok(Json(input @ Value::Object(_))) => input,
        _ => {
            let answer = Answer::problem(
                StatusCode::BAD_REQUEST,
                "api.body",
                "the body must be a JSON object: the command's input",
            );
            log(&caller, &name, answer.status, from);
            return answer.into_response();
        }
    };
    if !caller.unpublished && !published_only(&name, &mut input) {
        let answer = Answer::problem(StatusCode::FORBIDDEN, "api.published_only", PUBLISHED_ONLY);
        log(&caller, &name, answer.status, from);
        return answer.into_response();
    }
    // In a task of its own: a caller that hangs up does not stop the work
    // between filing a change and writing whose it is, nor the line about it.
    let work = tokio::spawn(async move {
        // A read is run again and keeps nothing: only a change has a repeat
        // to guard against.
        let mut answer = if waits {
            once(&state, &caller, &name, input.clone(), &headers).await
        } else {
            submit(&state, &caller, &name, input.clone(), false).await
        };
        if answer.status == StatusCode::ACCEPTED
            && let Some(kept) = partial::kept(&state, &name, &input)
        {
            answer.body["kept"] = kept.into();
        }
        log(&caller, &name, answer.status, from);
        answer
    });
    work.await
        .unwrap_or_else(|e| internal(&e.into()))
        .into_response()
}

/// A change that now waits for the owner.
fn waits_for_owner(id: &str) -> Answer {
    Answer {
        status: StatusCode::ACCEPTED,
        body: json!({
            "status": "waiting",
            "proposal_id": id,
            "status_url": format!("/v1/api/proposals/{id}"),
        }),
    }
}

/// Files the change, or gives the first answer again when this key already
/// sent this `Idempotency-Key`. What is kept for that is the proposal's id and
/// nothing the call sent or got. A refused call keeps nothing and runs again.
async fn once(
    state: &AppState,
    caller: &McpCaller,
    name: &str,
    input: Value,
    headers: &HeaderMap,
) -> Answer {
    let Some(header) = headers.get("idempotency-key") else {
        return submit(state, caller, name, input, true).await;
    };
    let Some(key) = header
        .to_str()
        .ok()
        .map(str::trim)
        .filter(|k| (1..=200).contains(&k.len()))
    else {
        return Answer::problem(
            StatusCode::BAD_REQUEST,
            "api.idempotency_key",
            "Idempotency-Key must be 1 to 200 visible characters",
        );
    };
    let hash = content_hash(name, &input);
    let now = state.clock.now();
    let stamp = match claim(&state.pool, now, &caller.key_id, key, &hash).await {
        Ok(Claim::Run(stamp)) => stamp,
        Ok(Claim::Give(earlier)) => return earlier,
        Err(e) => return internal(&e.into()),
    };
    let answer = submit(state, caller, name, input, true).await;
    if let Err(e) = settle(&state.pool, &caller.key_id, key, &stamp, &answer).await {
        tracing::warn!(error = %e, "api answer not kept for a repeat");
    }
    answer
}

enum Claim {
    /// This call runs; its claim is marked with this time.
    Run(String),
    /// The answer to give instead.
    Give(Answer),
}

async fn claim(
    pool: &SqlitePool,
    now: DateTime<Utc>,
    key_id: &str,
    key: &str,
    hash: &str,
) -> Result<Claim, sqlx::Error> {
    let at = now.to_rfc3339_opts(Millis, true);
    // Too old to count, whether or not the hourly sweep has passed.
    sqlx::query("DELETE FROM mcp_api_idempotency WHERE created_at < ?")
        .bind((now - Duration::hours(REPLAY_HOURS)).to_rfc3339_opts(Millis, true))
        .execute(pool)
        .await?;
    // The row can go between the insert and the read (its call was refused):
    // then the claim is made again.
    for _ in 0..3 {
        let first = sqlx::query(
            "INSERT OR IGNORE INTO mcp_api_idempotency \
             (key_id, idempotency_key, request_hash, created_at) VALUES (?, ?, ?, ?)",
        )
        .bind(key_id)
        .bind(key)
        .bind(hash)
        .bind(&at)
        .execute(pool)
        .await?
        .rows_affected()
            == 1;
        if first {
            return Ok(Claim::Run(at));
        }
        let held: Option<(String, Option<String>)> = sqlx::query_as(
            "SELECT request_hash, proposal_id FROM mcp_api_idempotency \
             WHERE key_id = ? AND idempotency_key = ?",
        )
        .bind(key_id)
        .bind(key)
        .fetch_optional(pool)
        .await?;
        let Some((earlier, proposal)) = held else {
            continue;
        };
        if earlier != hash {
            return Ok(Claim::Give(Answer::problem(
                StatusCode::UNPROCESSABLE_ENTITY,
                "api.idempotency_reused",
                "this Idempotency-Key was used for a different call",
            )));
        }
        if let Some(id) = proposal {
            return Ok(Claim::Give(waits_for_owner(&id)));
        }
        // The first call never answered (the program stopped): after a short
        // wait, one caller takes its place.
        let taken = sqlx::query(
            "UPDATE mcp_api_idempotency SET created_at = ? \
             WHERE key_id = ? AND idempotency_key = ? AND proposal_id IS NULL \
             AND created_at < ?",
        )
        .bind(&at)
        .bind(key_id)
        .bind(key)
        .bind((now - Duration::seconds(CLAIM_SECS)).to_rfc3339_opts(Millis, true))
        .execute(pool)
        .await?
        .rows_affected()
            == 1;
        if taken {
            return Ok(Claim::Run(at));
        }
        break;
    }
    Ok(Claim::Give(Answer::problem(
        StatusCode::CONFLICT,
        "api.in_progress",
        "the first call with this Idempotency-Key has not finished; try again in a minute",
    )))
}

/// Keeps what a finished call leaves, only while the claim is still its own:
/// a call that answers after another took its place changes nothing.
async fn settle(
    pool: &SqlitePool,
    key_id: &str,
    key: &str,
    stamp: &str,
    answer: &Answer,
) -> Result<(), sqlx::Error> {
    let query = match answer.body["proposal_id"].as_str() {
        Some(id) if answer.status == StatusCode::ACCEPTED => sqlx::query(
            "UPDATE mcp_api_idempotency SET proposal_id = ? \
             WHERE key_id = ? AND idempotency_key = ? AND created_at = ?",
        )
        .bind(id.to_owned()),
        _ => sqlx::query(
            "DELETE FROM mcp_api_idempotency \
             WHERE key_id = ? AND idempotency_key = ? AND created_at = ? \
             AND proposal_id IS NULL",
        ),
    };
    query
        .bind(key_id)
        .bind(key)
        .bind(stamp)
        .execute(pool)
        .await?;
    Ok(())
}

/// Whether this key may file another change. The same change, still waiting,
/// is not another one.
async fn has_room(state: &AppState, key_id: &str, proposal_key: &str) -> Result<bool, sqlx::Error> {
    let prefix = format!("{key_id}:");
    let waiting: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM proposal WHERE origin = ? AND status = 'pending' \
         AND expires_at > ? AND substr(key, 1, ?) = ? AND key <> ?",
    )
    .bind(ORIGIN)
    .bind(state.clock.now().to_rfc3339_opts(Millis, true))
    .bind(i64::try_from(prefix.len()).unwrap_or(i64::MAX))
    .bind(&prefix)
    .bind(proposal_key)
    .fetch_one(&state.pool)
    .await?;
    Ok(waiting < PER_KEY_PENDING)
}

fn internal(e: &anyhow::Error) -> Answer {
    tracing::error!(error = %e, "an api call failed");
    Answer::problem(
        StatusCode::INTERNAL_SERVER_ERROR,
        "internal",
        "the site could not do this now",
    )
}

async fn submit(
    state: &AppState,
    caller: &McpCaller,
    name: &str,
    input: Value,
    waits: bool,
) -> Answer {
    let ctx = Ctx {
        lang: None,
        actor: Actor::agent_for(&caller.user),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        // Which key acted, on every event this call writes.
        cause: Some(format!("api:{}", caller.key_id)),
    };
    // The same call again, while its proposal waits, files nothing new.
    let key = format!("{}:{}", caller.key_id, content_hash(name, &input));
    let summary = format!("درخواست «{}» از بیرون: {name}", caller.label);
    let why = Why {
        origin: ORIGIN,
        key: &key,
        summary: &summary,
        provenance: Provenance::Untrusted,
    };
    let _filing = if waits {
        let held = FILING.lock().await;
        match has_room(state, &caller.key_id, &key).await {
            Ok(true) => Some(held),
            Ok(false) => {
                return Answer::problem(
                    StatusCode::TOO_MANY_REQUESTS,
                    "api.too_many_waiting",
                    "too many changes of this key wait for the owner",
                );
            }
            Err(e) => return internal(&e.into()),
        }
    } else {
        None
    };
    let published = !caller.unpublished;
    match partial::file(state, &ctx, name, &input, published, why).await {
        Ok(Submitted::Ran(value)) => Answer {
            status: StatusCode::OK,
            body: value,
        },
        Ok(Submitted::Proposed(id)) => {
            let kept = sqlx::query(
                "INSERT OR IGNORE INTO mcp_api_request (proposal_id, key_id, command) \
                 VALUES (?, ?, ?)",
            )
            .bind(&id)
            .bind(&caller.key_id)
            .bind(name)
            .execute(&state.pool)
            .await;
            if let Err(e) = kept {
                return internal(&e.into());
            }
            waits_for_owner(&id)
        }
        Err(e) => refused(e).await,
    }
}

/// A command's refusal in the API's one problem form.
async fn refused(e: CommandError) -> Answer {
    let response = Problem::from(e).into_response();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 64 * 1024).await;
    match bytes.ok().and_then(|b| serde_json::from_slice(&b).ok()) {
        Some(body) => Answer { status, body },
        None => Answer::problem(status, "internal", "the site could not do this now"),
    }
}

async fn proposal(
    State(state): State<AppState>,
    caller: McpCaller,
    Path(id): Path<String>,
) -> Response {
    let from = Instant::now();
    if let Some(wait) = limited(&state, &caller) {
        log(&caller, "limited", wait.status(), from);
        return wait;
    }
    let answer = state_of(&state, &caller, &id).await;
    log(&caller, "proposal", answer.status, from);
    answer.into_response()
}

/// Where a call of this key stands. It holds no record data: at most the id
/// of what was made.
async fn state_of(state: &AppState, caller: &McpCaller, id: &str) -> Answer {
    let command: Result<Option<String>, _> = sqlx::query_scalar(
        "SELECT command FROM mcp_api_request WHERE proposal_id = ? AND key_id = ?",
    )
    .bind(id)
    .bind(&caller.key_id)
    .fetch_optional(&state.pool)
    .await;
    let command = match command {
        Ok(Some(command)) => command,
        Ok(None) => {
            return Answer::problem(
                StatusCode::NOT_FOUND,
                "api.unknown_proposal",
                "this key has no such call",
            );
        }
        Err(e) => return internal(&e.into()),
    };
    let status = match state.proposals.status(id).await {
        Ok(status) => status,
        Err(e) => return internal(&e),
    };
    let word = match status {
        ProposalStatus::Pending => "waiting",
        ProposalStatus::Approved => "accepted",
        ProposalStatus::Rejected => "refused",
        ProposalStatus::Expired => "expired",
    };
    let mut body = Map::new();
    body.insert("proposal_id".to_owned(), id.into());
    body.insert("command".to_owned(), command.into());
    body.insert("status".to_owned(), word.into());
    if matches!(status, ProposalStatus::Approved) {
        match state.proposals.result(id).await {
            Ok(result) => {
                if let Some(made) = result.as_ref().and_then(|r| r["id"].as_str()) {
                    body.insert("result_id".to_owned(), made.into());
                }
            }
            Err(e) => return internal(&e),
        }
    }
    Answer {
        status: StatusCode::OK,
        body: Value::Object(body),
    }
}

/// `GET /v1/api/names`: what a key of the signed-in person could be given.
async fn names(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Value>, Problem> {
    if !state.modules.is_enabled(MODULE) {
        return Err(Problem::module_disabled());
    }
    if let Decision::Deny { .. } = state.policy.check(&user, "mcp:manage") {
        return Err(Problem::forbidden());
    }
    let items: Vec<Value> = surface(&state, &Actor::agent_for(&user), true)
        .into_iter()
        .map(|(name, g)| {
            json!({"name": name, "label": g.label, "waits": g.waits,
                "unpublished_only": g.unpublished_only})
        })
        .collect();
    Ok(Json(json!({ "items": items })))
}

/// Moves a schema's `$defs` into the document's `components/schemas`, under
/// names of their own, and points its references there.
fn lift(mut schema: Value, prefix: &str, components: &mut Map<String, Value>) -> Value {
    fn repoint(v: &mut Value, prefix: &str) {
        match v {
            Value::Object(map) => {
                if let Some(Value::String(r)) = map.get_mut("$ref")
                    && let Some(name) = r.strip_prefix("#/$defs/")
                {
                    *r = format!("#/components/schemas/{prefix}.{name}");
                }
                map.values_mut().for_each(|v| repoint(v, prefix));
            }
            Value::Array(list) => list.iter_mut().for_each(|v| repoint(v, prefix)),
            _ => {}
        }
    }
    repoint(&mut schema, prefix);
    if let Some(map) = schema.as_object_mut() {
        map.remove("$schema");
        if let Some(Value::Object(defs)) = map.remove("$defs") {
            for (name, def) in defs {
                components.insert(format!("{prefix}.{name}"), def);
            }
        }
    }
    schema
}

/// The description of what `granted` may call, from the command registry.
fn describe(state: &AppState, granted: &BTreeMap<String, Grantable>, unpublished: bool) -> Value {
    let mut paths = Map::new();
    let mut components = Map::new();
    components.insert(
        "Problem".to_owned(),
        json!({
            "type": "object",
            "properties": {
                "status": {"type": "integer"},
                "code": {"type": "string"},
                "detail": {"type": "string"},
                "errors": {"type": "object"},
            },
        }),
    );
    let problem = json!({
        "description": "Refused",
        "content": {"application/problem+json": {"schema": {"$ref": "#/components/schemas/Problem"}}},
    });
    let object = json!({"content": {"application/json": {"schema": {"type": "object"}}}});
    for (name, g) in granted {
        let input = state
            .commands
            .input_schema(name)
            .unwrap_or_else(|| json!({}));
        let mut input = partial::door_schema(state, name, input);
        if !unpublished {
            hide_rows(&mut input);
        }
        let done = if g.waits {
            json!({"202": {"description": "Waits for the owner", "content": object["content"]}})
        } else {
            json!({"200": {"description": "Done", "content": object["content"]}})
        };
        let mut responses = done;
        responses["default"] = problem.clone();
        paths.insert(
            format!("/v1/api/commands/{name}"),
            json!({"post": {
                "operationId": name,
                "summary": g.label,
                "parameters": [{
                    "name": "Idempotency-Key", "in": "header", "required": false,
                    "schema": {"type": "string", "maxLength": 200},
                }],
                "requestBody": {"required": true, "content": {"application/json": {
                    "schema": lift(input, name, &mut components),
                }}},
                "responses": responses,
            }}),
        );
    }
    if granted.values().any(|g| g.waits) {
        paths.insert(
            "/v1/api/proposals/{id}".to_owned(),
            json!({"get": {
                "operationId": "proposal.state",
                "summary": "waiting, accepted, refused or expired",
                "parameters": [{"name": "id", "in": "path", "required": true,
                    "schema": {"type": "string"}}],
                "responses": {"200": {"description": "Where the call stands",
                    "content": object["content"]}, "default": problem},
            }}),
        );
    }
    json!({
        "openapi": "3.1.0",
        "info": {"title": "karb", "version": API_VERSION},
        "security": [{"key": []}],
        "paths": paths,
        "components": {
            "schemas": components,
            "securitySchemes": {"key": {"type": "http", "scheme": "bearer"}},
        },
    })
}

async fn openapi(State(state): State<AppState>, caller: McpCaller) -> Response {
    let from = Instant::now();
    if let Some(wait) = limited(&state, &caller) {
        log(&caller, "limited", wait.status(), from);
        return wait;
    }
    let body = describe(&state, &granted(&state, &caller), caller.unpublished);
    log(&caller, "openapi", StatusCode::OK, from);
    Json(body).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_call_that_answers_late_changes_nothing() {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        sqlx::query(
            "CREATE TABLE mcp_api_idempotency (key_id TEXT, idempotency_key TEXT, \
             request_hash TEXT, proposal_id TEXT, created_at TEXT, \
             PRIMARY KEY (key_id, idempotency_key))",
        )
        .execute(&pool)
        .await
        .unwrap();
        let start = Utc::now();
        let run = async |at| match claim(&pool, at, "k", "x", "h").await.unwrap() {
            Claim::Run(stamp) => stamp,
            Claim::Give(a) => panic!("{}", a.body),
        };
        let first = run(start).await;
        let second = run(start + Duration::minutes(2)).await;
        let kept = waits_for_owner("p1");
        settle(&pool, "k", "x", &second, &kept).await.unwrap();
        let refused = Answer::problem(StatusCode::UNPROCESSABLE_ENTITY, "no", "no");
        settle(&pool, "k", "x", &first, &refused).await.unwrap();
        settle(&pool, "k", "x", &first, &waits_for_owner("p2"))
            .await
            .unwrap();
        let id: String = sqlx::query_scalar("SELECT proposal_id FROM mcp_api_idempotency")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(id, "p1");
    }
}
