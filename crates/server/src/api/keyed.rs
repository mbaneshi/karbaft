//! The engine by code: the MCP door's keys over plain HTTP.
//!
//! - `GET /v1/api/openapi.json`: what this key may call, and how.
//! - `POST /v1/api/commands/{name}`: the body is the command's input.
//! - `GET /v1/api/proposals/{id}`: what became of a call that waits.
//! - `GET /v1/api/names`: for the keys screen, signed-in people only.
//!
//! **Guarantees.** A key acts as its maker's agent and never holds more. It
//! calls only the commands chosen when it was made, and of those only the
//! reviewed ones ([`surface`]). A call goes through the kernel's agent door
//! ([`karb_core::agent_door`]): a read runs, a change waits for the owner.

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{FromRequestParts, Path, State, rejection::JsonRejection},
    http::{HeaderMap, HeaderValue, StatusCode, header, request::Parts},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use chrono::{DateTime, Duration, SecondsFormat::Millis, Utc};
use karb_core::{
    address::Declared,
    agent_door::{Ask, Offered, Refused, held_to_published},
    auth::{self, Actor, ActorKind},
    command::CommandError,
    ctx::Ctx,
    policy::Decision,
    proposal::{ProposalStatus, Provenance, Submitted, Why, content_hash},
};
use serde_json::{Map, Value, json};
use sqlx::SqlitePool;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

/// The module that holds the keys and switches this door on for a site.
const MODULE: &str = "mcp";

/// What a key that sees published records only is told when it asks for more.
const PUBLISHED_ONLY: &str = "this key sees published records only";

/// The address of the module's own door for keys, which counts the calls of a
/// key at both doors.
fn mcp_door(state: &AppState) -> Option<&Declared> {
    let mut all = state.modules.addresses().into_iter();
    all.find(|(_, a)| a.path == "/v1/mcp").map(|found| found.1)
}

/// The person behind `Authorization: Bearer <access key>`, with the key's
/// id and label. Any failure is a bare 401: the answer never says whether a
/// key existed, expired or was revoked.
#[derive(Clone)]
pub struct McpCaller {
    pub(crate) user: Actor,
    pub(crate) key_id: String,
    pub(crate) label: String,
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
        // The module's door notes the use, as for a call of its own.
        let door = mcp_door(state).ok_or_else(unauthorized)?;
        if let Err(e) = door.key(state.clock.now(), token).await {
            tracing::warn!(error = %e, "access key lookup failed");
            return Err(unauthorized());
        }
        let read = state.modules.read(MODULE, &state.pool);
        let key = match karb_modules::mcp_key_user(state.clock.now(), token, read).await {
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

/// The origin of every proposal filed through this door.
pub const ORIGIN: &str = "api";
/// The version of what `openapi.json` describes. It moves whenever a command
/// a key may call changes its input (`tests/api_contract.rs` holds that).
pub const API_VERSION: &str = "1.4.0";
/// Commands a key may call besides the record reads and proposals. Reviewed:
/// each answers without personal data.
const COMMANDS: &[(&str, &str)] = &[("appointment.find_slots", "دیدن وقت‌های خالی نوبت")];
/// How long a call that claimed an `Idempotency-Key` may take before another
/// with the same key may run in its place: longer than any call takes.
const CLAIM_SECS: i64 = 60;
/// How long an `Idempotency-Key` is remembered, in hours (the module's).
const REPLAY_HOURS: i64 = 24;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/mcp/types", get(types))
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
    /// The input the call takes.
    pub takes: Value,
}

/// [`COMMANDS`], by name.
fn also() -> Vec<&'static str> {
    COMMANDS.iter().map(|c| c.0).collect()
}

fn not_granted() -> Answer {
    Answer::problem(
        StatusCode::FORBIDDEN,
        "api.not_granted",
        "این کلید اجازهٔ این کار را ندارد.",
    )
}

/// Every command a key could be given on this site, for a caller who is
/// `agent`: the agent door's offer, [`COMMANDS`] with it. Without
/// `unpublished`, a record type with no public rule has no read at all.
pub fn surface(state: &AppState, agent: &Actor, unpublished: bool) -> BTreeMap<String, Grantable> {
    let door = state.agent_door();
    let published: Vec<Offered> = if unpublished {
        door.offered(agent, None, false, &[])
    } else {
        Vec::new()
    };
    door.offered(agent, None, unpublished, &also())
        .into_iter()
        .filter_map(|o| {
            let (_, verb) = o.command.split_once('.')?;
            let label = match &o.of {
                Some(of) => match verb {
                    "read" => format!("دیدن یک مورد از «{of}»"),
                    "find" => format!("جست‌وجو در «{of}»"),
                    "create" => format!("پیشنهاد افزودن به «{of}»"),
                    _ => format!("پیشنهاد تغییر در «{of}»"),
                },
                None => {
                    let (_, label) = COMMANDS.iter().find(|(n, _)| *n == o.command)?;
                    (*label).to_owned()
                }
            };
            let unpublished_only = unpublished
                && matches!(verb, "read" | "find")
                && !published.iter().any(|p| p.command == o.command);
            Some((
                o.command,
                Grantable {
                    label,
                    waits: o.waits,
                    unpublished_only,
                    takes: o.takes,
                },
            ))
        })
        .collect()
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
    let asks = [("mcp-calls", caller.key_id.as_str())];
    let taken = mcp_door(state)?.limits().take(&asks, state.clock.now());
    let wait = match taken {
        Ok(_) => return None,
        Err(karb_core::limits::Refused::Full(wait)) => wait,
        Err(_) => std::time::Duration::ZERO,
    };
    let secs = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
    let after = [(header::RETRY_AFTER, HeaderValue::from(secs.max(1)))];
    Some((after, Problem::rate_limited()).into_response())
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
    let names: BTreeSet<String> = state
        .agent_door()
        .offered(&agent, None, true, &[])
        .into_iter()
        .map(|o| o.command)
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
        let answer = not_granted();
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
    if !caller.unpublished && !held_to_published(&name, &mut input) {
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
            && let Some(kept) = state.agent_door().kept(&name, &input)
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
    let ask = Ask {
        command: name,
        input: &input,
        why,
        types: None,
        also: &also(),
        published_only: !caller.unpublished,
        share: waits.then_some(caller.key_id.as_str()),
    };
    match state.agent_door().submit(&ctx, ask).await {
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
        Err(Refused::ShareFull) => Answer::problem(
            StatusCode::TOO_MANY_REQUESTS,
            "api.too_many_waiting",
            "too many changes of this key wait for the owner",
        ),
        Err(Refused::Uncounted(e)) => internal(&e.into()),
        Err(Refused::Command(e)) => refused(e).await,
        // Both are asked in `run`, so that they answer before anything else.
        Err(Refused::NotOffered) => not_granted(),
        Err(Refused::OthersAsked) => {
            Answer::problem(StatusCode::FORBIDDEN, "api.published_only", PUBLISHED_ONLY)
        }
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
    let (status, made) = match state.agent_door().state(id).await {
        Ok(found) => found,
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
    if let Some(made) = made {
        body.insert("result_id".to_owned(), made.into());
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
fn describe(granted: &BTreeMap<String, Grantable>) -> Value {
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
        let input = g.takes.clone();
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
    let body = describe(&granted(&state, &caller));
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
