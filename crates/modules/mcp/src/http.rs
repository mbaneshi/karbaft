//! The engine by code: the MCP door's keys over plain HTTP.
//!
//! - `GET /v1/api/openapi.json`: what this key may call, and how.
//! - `POST /v1/api/commands/{name}`: the body is the command's input.
//! - `GET /v1/api/proposals/{id}`: what became of a call that waits.
//!
//! **Guarantees.** A key acts as its maker's agent and never holds more. It
//! calls only the commands chosen when it was made, and of those only the
//! reviewed ones ([`surface`]). A call goes through the kernel's agent door: a
//! read runs, a change waits for the owner.

use crate::door::{CALLS, PUBLISHED_ONLY, sent};
use crate::{REPLAY_HOURS, let_in, named, repeat_table, request_table};
use chrono::{DateTime, Duration, Utc};
use karb_core::sdk::{
    Address, AgentRefused, Answer, CommandError, Db, Find, KeyHolder, Method, ModuleBuilder,
    Offered, Refuse, Request, Submitted, Takes, Tx, Who, async_trait, to_db,
};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::time::Instant;

/// The origin of every proposal filed through this door.
pub const ORIGIN: &str = "api";
/// The version of what `openapi.json` describes. It moves whenever a command
/// a key may call changes its input (the server's `api_contract` holds that).
pub const API_VERSION: &str = "1.5.0";
/// Commands a key may call besides the record reads and proposals. Reviewed:
/// each answers without personal data.
const COMMANDS: &[(&str, &str)] = &[("appointment.find_slots", "دیدن وقت‌های خالی نوبت")];
/// How long a call that claimed an `Idempotency-Key` may take before another
/// with the same key may run in its place: longer than any call takes.
const CLAIM_SECS: i64 = 60;
/// The largest input read.
const BODY: usize = 2 * 1024 * 1024;

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.address(OpenApi);
    m.address(Run);
    m.address(State);
}

/// [`COMMANDS`], by name.
pub fn also() -> Vec<&'static str> {
    COMMANDS.iter().map(|c| c.0).collect()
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

/// `offered` by name, each with its label. `published` is what a key that sees
/// published records only is offered; `None` for a caller who is one.
pub fn surface(
    offered: Vec<Offered>,
    published: Option<&[Offered]>,
) -> BTreeMap<String, Grantable> {
    offered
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
            let unpublished_only = matches!(verb, "read" | "find")
                && published.is_some_and(|p| !p.iter().any(|p| p.command == o.command));
            let grantable = Grantable {
                label,
                waits: o.waits,
                unpublished_only,
                takes: o.takes,
            };
            Some((o.command, grantable))
        })
        .collect()
}

/// The holder of `token` at this door; its use is noted.
async fn holder(
    db: &Db,
    now: DateTime<Utc>,
    token: &str,
) -> Result<Option<KeyHolder>, CommandError> {
    let found = let_in(db, now, token).await?;
    Ok(found.map(|(key, _)| KeyHolder {
        person: key.user_id,
        cause: format!("api:{}", key.key_id),
        id: key.key_id,
        types: None,
        unpublished: key.unpublished,
        also: also()
            .into_iter()
            .filter(|c| key.api.iter().any(|a| a == c))
            .map(str::to_owned)
            .collect(),
        commands: Some(key.api),
        share: true,
    }))
}

/// Which key is calling, after the kernel let it in.
struct Caller {
    key_id: String,
    label: String,
    from: Instant,
}

impl Caller {
    /// The caller, when the call fits the key's minute.
    async fn counted(req: &Request) -> Result<Caller, Refuse> {
        let from = Instant::now();
        let header = req.header("authorization").unwrap_or_default();
        let token = header.strip_prefix("Bearer ").unwrap_or_default().trim();
        let mut read = req.read().await?;
        let (key_id, label) = named(&mut read, token).await?;
        drop(read);
        let caller = Caller {
            key_id,
            label,
            from,
        };
        if let Err(full) = req.limit(&[(CALLS, &caller.key_id)]) {
            caller.log("limited", "429");
            return Err(full);
        }
        Ok(caller)
    }

    /// The one line every call leaves: which key, what, how it ended and how
    /// long it took. Never what was sent or answered.
    fn log(&self, what: &str, status: &str) {
        tracing::info!(
            key = %self.key_id,
            call = what,
            status,
            ms = u64::try_from(self.from.elapsed().as_millis()).unwrap_or(u64::MAX),
            "api call"
        );
    }
}

/// How one call ends.
enum Ended {
    /// A status and its body.
    Done(u16, Value),
    /// This door's own refusal: status, code and text.
    Said(u16, &'static str, &'static str),
    /// A command's refusal, answered as the API answers it.
    Command(CommandError),
}

impl Ended {
    fn answered(self, caller: &Caller, what: &str) -> Result<Answer, Refuse> {
        match self {
            Ended::Done(status, body) => {
                caller.log(what, &status.to_string());
                Ok(Answer::Data { status, body })
            }
            Ended::Said(status, code, text) => {
                caller.log(what, &status.to_string());
                Err(Refuse::Said {
                    status,
                    code,
                    text: text.to_owned(),
                })
            }
            Ended::Command(e) => {
                caller.log(what, e.code());
                Err(Refuse::Command(e))
            }
        }
    }
}

const NOT_GRANTED: Ended = Ended::Said(403, "api.not_granted", "این کلید اجازهٔ این کار را ندارد.");
const OTHERS_ASKED: Ended = Ended::Said(403, "api.published_only", PUBLISHED_ONLY);
const NOT_AN_OBJECT: Ended = Ended::Said(
    400,
    "api.body",
    "the body must be a JSON object: the command's input",
);
const IN_PROGRESS: Ended = Ended::Said(
    409,
    "api.in_progress",
    "the first call with this Idempotency-Key has not finished; try again in a minute",
);

fn internal(e: &dyn std::fmt::Display) -> Ended {
    tracing::error!(error = %e, "an api call failed");
    Ended::Said(500, "internal", "the site could not do this now")
}

/// What `req`'s key may call now.
fn granted(req: &Request) -> Result<BTreeMap<String, Grantable>, Refuse> {
    Ok(surface(req.agent()?.offered(), None))
}

/// `POST /v1/api/commands/{name}`.
struct Run;

#[async_trait]
impl Address for Run {
    fn path(&self) -> &'static str {
        "/v1/api/commands/{name}"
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
        holder(db, now, token).await
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let caller = Caller::counted(&req).await?;
        let name = req.param("name").to_owned();
        // A name from the address goes to the log only once it is known.
        let Some(grant) = granted(&req)?.remove(&name) else {
            return NOT_GRANTED.answered(&caller, "unknown");
        };
        let Some(mut input @ Value::Object(_)) = sent(&req) else {
            return NOT_AN_OBJECT.answered(&caller, &name);
        };
        if !req.agent()?.held(&name, &mut input) {
            return OTHERS_ASKED.answered(&caller, &name);
        }
        // A read is run again and keeps nothing: only a change has a repeat
        // to guard against.
        let mut ended = if grant.waits {
            once(&req, &caller, &name, &input).await?
        } else {
            submit(&req, &caller, &name, &input).await?
        };
        if let Ended::Done(202, body) = &mut ended
            && let Some(kept) = req.agent()?.kept(&name, &input)
        {
            body["kept"] = kept.into();
        }
        ended.answered(&caller, &name)
    }
}

/// A change that now waits for the owner.
fn waits_for_owner(id: &str) -> Ended {
    let body = json!({
        "status": "waiting",
        "proposal_id": id,
        "status_url": format!("/v1/api/proposals/{id}"),
    });
    Ended::Done(202, body)
}

async fn submit(
    req: &Request,
    caller: &Caller,
    name: &str,
    input: &Value,
) -> Result<Ended, Refuse> {
    let summary = format!("درخواست «{}» از بیرون: {name}", caller.label);
    let filed = req.agent()?.submit(name, input, ORIGIN, &summary).await;
    Ok(match filed {
        Ok(Submitted::Ran(value)) => Ended::Done(200, value),
        Ok(Submitted::Proposed(id)) => match remember(req, &id, &caller.key_id, name).await {
            Ok(()) => waits_for_owner(&id),
            Err(e) => internal(&e),
        },
        Err(AgentRefused::ShareFull) => Ended::Said(
            429,
            "api.too_many_waiting",
            "too many changes of this key wait for the owner",
        ),
        Err(AgentRefused::Uncounted(e)) => internal(&e),
        Err(AgentRefused::Command(e)) => Ended::Command(e),
        // Both are asked before, so that they answer before anything else.
        Err(AgentRefused::NotOffered) => NOT_GRANTED,
        Err(AgentRefused::OthersAsked) => OTHERS_ASKED,
    })
}

/// Which key asked for a proposal, for [`State`].
async fn remember(
    req: &Request,
    proposal: &str,
    key_id: &str,
    command: &str,
) -> Result<(), CommandError> {
    let mut tx = req.write("mcp.api.request").await?;
    let values = [("key_id", json!(key_id)), ("command", json!(command))];
    tx.add_row(&request_table(), proposal, &values).await?;
    tx.commit().await
}

/// Files the change, or gives the first answer again when this key already
/// sent this `Idempotency-Key`. What is kept for that is the proposal's id and
/// nothing the call sent or got. A refused call keeps nothing and runs again.
/// The claim and its settling are each a write of their own.
async fn once(req: &Request, caller: &Caller, name: &str, input: &Value) -> Result<Ended, Refuse> {
    let Some(header) = req.header("idempotency-key") else {
        return submit(req, caller, name, input).await;
    };
    let key = header.trim();
    if !(1..=200).contains(&key.len()) {
        return Ok(Ended::Said(
            400,
            "api.idempotency_key",
            "Idempotency-Key must be 1 to 200 visible characters",
        ));
    }
    let claim_of = Claimed {
        key_id: &caller.key_id,
        key,
    };
    let hash = req.agent()?.digest(name, input);
    let mut tx = req.write("mcp.api.claim").await?;
    let claim = claim_of.claim(&mut tx, req.now(), &hash).await?;
    tx.commit().await?;
    let stamp = match claim {
        Claim::Run(stamp) => stamp,
        Claim::Give(earlier) => return Ok(earlier),
    };
    let ended = submit(req, caller, name, input).await?;
    let filed = match &ended {
        Ended::Done(202, body) => body["proposal_id"].as_str(),
        _ => None,
    };
    let settled = async {
        let mut tx = req.write("mcp.api.settle").await?;
        claim_of.settle(&mut tx, &stamp, filed).await?;
        tx.commit().await
    };
    if let Err(e) = settled.await {
        tracing::warn!(error = %e, "api answer not kept for a repeat");
    }
    Ok(ended)
}

enum Claim {
    /// This call runs; its claim is marked with this time.
    Run(String),
    /// The answer to give instead.
    Give(Ended),
}

/// One `Idempotency-Key` of one access key.
struct Claimed<'a> {
    key_id: &'a str,
    key: &'a str,
}

impl Claimed<'_> {
    fn row(&self) -> Find {
        Find::all()
            .eq("key_id", self.key_id)
            .eq("idempotency_key", self.key)
    }

    async fn claim(
        &self,
        tx: &mut Tx,
        now: DateTime<Utc>,
        hash: &str,
    ) -> Result<Claim, CommandError> {
        let at = to_db(now);
        // Too old to count, whether or not the hourly sweep has passed.
        let old = to_db(now - Duration::hours(REPLAY_HOURS));
        let old = Find::all().lt("created_at", old);
        tx.drop_rows(&repeat_table(), &old).await?;
        let values = [
            ("idempotency_key", json!(self.key)),
            ("request_hash", json!(hash)),
            ("created_at", json!(at)),
        ];
        if tx.add_row(&repeat_table(), self.key_id, &values).await? {
            return Ok(Claim::Run(at));
        }
        let held = tx.rows(&repeat_table(), &self.row()).await?;
        let Some(held) = held.first() else {
            return Ok(Claim::Give(IN_PROGRESS));
        };
        if held["request_hash"] != hash {
            return Ok(Claim::Give(Ended::Said(
                422,
                "api.idempotency_reused",
                "this Idempotency-Key was used for a different call",
            )));
        }
        if let Some(id) = held["proposal_id"].as_str() {
            return Ok(Claim::Give(waits_for_owner(id)));
        }
        // The first call never answered (the program stopped): after a short
        // wait, one caller takes its place.
        let stale = to_db(now - Duration::seconds(CLAIM_SECS));
        let unfinished = self.row().empty("proposal_id").lt("created_at", stale);
        let at_new = [("created_at", json!(at))];
        let taken = tx.set_rows(&repeat_table(), &unfinished, &at_new).await?;
        Ok(match taken {
            1 => Claim::Run(at),
            _ => Claim::Give(IN_PROGRESS),
        })
    }

    /// Keeps what a finished call leaves, only while the claim is still its
    /// own: a call that answers after another took its place changes nothing.
    async fn settle(
        &self,
        tx: &mut Tx,
        stamp: &str,
        filed: Option<&str>,
    ) -> Result<(), CommandError> {
        let own = self.row().eq("created_at", stamp.to_owned());
        match filed {
            Some(id) => {
                let id = [("proposal_id", json!(id))];
                tx.set_rows(&repeat_table(), &own, &id).await?
            }
            None => {
                let own = own.empty("proposal_id");
                tx.drop_rows(&repeat_table(), &own).await?
            }
        };
        Ok(())
    }
}

/// `GET /v1/api/proposals/{id}`.
struct State;

#[async_trait]
impl Address for State {
    fn path(&self) -> &'static str {
        "/v1/api/proposals/{id}"
    }
    fn who(&self) -> Who {
        Who::Key
    }
    async fn key(
        &self,
        db: &Db,
        now: DateTime<Utc>,
        token: &str,
    ) -> Result<Option<KeyHolder>, CommandError> {
        holder(db, now, token).await
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let caller = Caller::counted(&req).await?;
        state_of(&req, &caller, req.param("id"))
            .await?
            .answered(&caller, "proposal")
    }
}

/// Where a call of this key stands. It holds no record data: at most the id
/// of what was made.
async fn state_of(req: &Request, caller: &Caller, id: &str) -> Result<Ended, Refuse> {
    const UNKNOWN: Ended = Ended::Said(404, "api.unknown_proposal", "this key has no such call");
    let mut read = req.read().await?;
    let asked = read.row(&request_table(), id).await?;
    drop(read);
    let Some(asked) = asked.filter(|a| a["key_id"] == caller.key_id.as_str()) else {
        return Ok(UNKNOWN);
    };
    let (status, made) = match req.agent()?.state(id).await {
        Ok(Some(found)) => found,
        Ok(None) => return Ok(UNKNOWN),
        Err(e) => return Ok(internal(&e)),
    };
    let word = match status {
        "pending" => "waiting",
        "approved" => "accepted",
        "rejected" => "refused",
        other => other,
    };
    let mut body = Map::new();
    body.insert("proposal_id".to_owned(), id.into());
    body.insert("command".to_owned(), asked["command"].clone());
    body.insert("status".to_owned(), word.into());
    if let Some(made) = made {
        body.insert("result_id".to_owned(), made.into());
    }
    Ok(Ended::Done(200, Value::Object(body)))
}

/// `GET /v1/api/openapi.json`.
struct OpenApi;

#[async_trait]
impl Address for OpenApi {
    fn path(&self) -> &'static str {
        "/v1/api/openapi.json"
    }
    fn who(&self) -> Who {
        Who::Key
    }
    async fn key(
        &self,
        db: &Db,
        now: DateTime<Utc>,
        token: &str,
    ) -> Result<Option<KeyHolder>, CommandError> {
        holder(db, now, token).await
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let caller = Caller::counted(&req).await?;
        let body = describe(&granted(&req)?);
        Ended::Done(200, body).answered(&caller, "openapi")
    }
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

#[cfg(test)]
mod tests {
    /// `also` is the only part of a key's holder that widens what the agent's
    /// door offers, so a new name is seen here.
    #[test]
    fn a_key_is_given_no_more_than_these_beside_the_records() {
        assert_eq!(super::also(), ["appointment.find_slots"]);
    }

    use super::*;
    use crate::Mcp;
    use karb_core::sdk::testkit::TestSite;
    use karb_core::sdk::{Missing, Module, Readiness, anyhow};
    use std::sync::{Arc, OnceLock};

    /// [`Mcp`], with its `Db` kept for the test.
    struct Held(Arc<OnceLock<Db>>);

    struct Nothing;

    #[async_trait]
    impl Readiness for Nothing {
        async fn missing(&self) -> anyhow::Result<Missing> {
            Ok(Missing::Nothing)
        }
    }

    impl Module for Held {
        fn manifest(&self) -> &'static str {
            Mcp.manifest()
        }
        fn register(&self, m: &mut ModuleBuilder) {
            Mcp.register(m);
            let slot = self.0.clone();
            m.readiness(move |db| {
                let _ = slot.set(db);
                Nothing
            });
        }
    }

    #[tokio::test]
    async fn a_call_that_answers_late_changes_nothing() {
        let held = Arc::new(OnceLock::new());
        let _site = TestSite::new(vec![Box::new(Held(held.clone()))]).await;
        let db = held.get().expect("the module's data");
        let claim = Claimed {
            key_id: "k",
            key: "x",
        };
        let run = async |at| {
            let mut tx = db.write("mcp.api.claim").await.unwrap();
            let Claim::Run(stamp) = claim.claim(&mut tx, at, "h").await.unwrap() else {
                panic!("not to run");
            };
            tx.commit().await.unwrap();
            stamp
        };
        let settle = async |stamp: &str, filed| {
            let mut tx = db.write("mcp.api.settle").await.unwrap();
            claim.settle(&mut tx, stamp, filed).await.unwrap();
            tx.commit().await.unwrap();
        };
        let start = Utc::now();
        let first = run(start).await;
        let second = run(start + Duration::minutes(2)).await;
        settle(&second, Some("p1")).await;
        settle(&first, None).await;
        settle(&first, Some("p2")).await;
        let mut read = db.read().await.unwrap();
        let rows = read.rows(&repeat_table(), &claim.row()).await.unwrap();
        assert_eq!(rows[0]["proposal_id"], "p1");
    }
}
