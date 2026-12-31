//! The shared contract (`karb-contract`) against a running site: every
//! answer a client reads to learn the site is read here with the contract's
//! own types and written back: a key the answer had and the types did not
//! carry fails this suite.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_contract::{
    Autonomy, CommandInfo, InboxView, ModuleInfo, Node, Problem, SettingsSchemas, Tools, Views,
    command, inbox, problem, problem::codes, view,
};
use karb_core::{
    auth::{Actor, ActorKind, create_user},
    config::Config,
    ctx::Ctx,
    proposal::{NewProposal, Provenance},
};
use karb_server::app::{AppState, build_app};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
    admin: String,
    _dir: tempfile::TempDir,
}

struct Answer {
    status: StatusCode,
    content_type: String,
    body: Value,
}

impl Answer {
    /// The body as a contract type; the panic names what did not fit.
    fn read<C: DeserializeOwned + Serialize>(&self, what: &str) -> C {
        read(&self.body, what)
    }

    fn problem(&self) -> Problem {
        assert_eq!(self.content_type, problem::CONTENT_TYPE);
        let p: Problem = self.read("an error answer");
        assert!(p.well_formed(), "type and code disagree");
        assert_eq!(p.status, self.status.as_u16());
        p
    }
}

/// `value` as a contract type, with nothing of it lost on the way.
fn read<C: DeserializeOwned + Serialize>(value: &Value, what: &str) -> C {
    let parsed: C = serde_json::from_value(value.clone())
        .unwrap_or_else(|e| panic!("{what} does not read as its contract type: {e}"));
    let mut lost = Vec::new();
    missing(
        value,
        &serde_json::to_value(&parsed).unwrap(),
        "",
        &mut lost,
    );
    assert!(
        lost.is_empty(),
        "{what} has keys its contract type does not carry: {lost:?}"
    );
    parsed
}

/// The keys of `answer`, at every depth, that `written` does not have.
fn missing(answer: &Value, written: &Value, at: &str, out: &mut Vec<String>) {
    match (answer, written) {
        (Value::Object(a), Value::Object(w)) => {
            for (k, v) in a {
                match w.get(k) {
                    Some(w) => missing(v, w, &format!("{at}/{k}"), out),
                    None => out.push(format!("{at}/{k}")),
                }
            }
        }
        (Value::Array(a), Value::Array(w)) => {
            for (i, (a, w)) in a.iter().zip(w).enumerate() {
                missing(a, w, &format!("{at}/{i}"), out);
            }
        }
        _ => {}
    }
}

#[test]
fn a_key_the_types_do_not_carry_is_found_at_any_depth() {
    let answer = json!({"a": [{"b": 1, "new": 2}]});
    let mut lost = Vec::new();
    missing(&answer, &json!({"a": [{"b": 1}]}), "", &mut lost);
    assert_eq!(lost, ["/a/0/new"]);
}

/// The contract file (`karb contract export`) lists each record with the
/// module that owns it, a key these types read past.
#[tokio::test]
async fn a_record_of_the_contract_file_reads() {
    let t = setup().await;
    let modules = get(&t, view::MODULES).await.body;
    let mut read_any = false;
    for module in modules.as_array().unwrap() {
        for entity in module["entities"].as_array().into_iter().flatten() {
            let mut record = entity.clone();
            record["module"] = module["id"].clone();
            let def: karb_contract::Definition = serde_json::from_value(record).unwrap();
            assert_eq!(def.kind, view::Kind::Record);
            read_any = true;
        }
    }
    assert!(read_any);
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> Answer {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c);
    }
    let req = match body {
        Some(b) => req
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let content_type = res
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    Answer {
        status,
        content_type,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    }
}

/// A password made once per test run, so no literal secret sits in the tests.
fn test_password() -> String {
    static PASSWORD: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PASSWORD
        .get_or_init(|| {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            format!("pw-{}-{nanos}", std::process::id())
        })
        .clone()
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    create_user(&state.pool, "admin", &test_password(), "admin")
        .await
        .unwrap();
    let login = json!({"username": "admin", "password": test_password()});
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(login.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let admin = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    T {
        app,
        state,
        admin,
        _dir: dir,
    }
}

async fn get(t: &T, path: &str) -> Answer {
    let a = call(&t.app, "GET", path, Some(&t.admin), None).await;
    assert_eq!(a.status, StatusCode::OK, "{path}: {}", a.body);
    a
}

#[tokio::test]
async fn every_command_description_reads() {
    let t = setup().await;
    let commands: Vec<CommandInfo> = get(&t, command::COMMANDS).await.read("the command list");
    assert!(commands.len() > 20, "a site describes its commands");
    for level in [Autonomy::Auto, Autonomy::Ask, Autonomy::Never] {
        assert!(
            commands.iter().any(|c| c.autonomy == level),
            "no command at {level:?}"
        );
    }
    assert!(commands.iter().all(|c| c.input_schema.is_object()));

    let tools: Tools = get(&t, command::AGENT_TOOLS).await.read("the tool list");
    assert!(!tools.tools.is_empty());
    assert!(tools.tools.iter().all(|tool| tool.kind == "function"));
}

#[tokio::test]
async fn a_refused_command_reads_as_a_problem_with_its_code() {
    let t = setup().await;

    let signed_out = call(&t.app, "GET", command::COMMANDS, None, None).await;
    assert!(signed_out.problem().is(codes::UNAUTHENTICATED));

    let path = command::run_path("no.such_command");
    let unknown = call(&t.app, "POST", &path, Some(&t.admin), Some(json!({}))).await;
    assert!(unknown.problem().is(codes::COMMAND_NOT_FOUND));

    let path = command::run_path("faq_item.create");
    let invalid = call(
        &t.app,
        "POST",
        &path,
        Some(&t.admin),
        Some(json!({"data": {}})),
    )
    .await;
    let p = invalid.problem();
    assert!(p.is(codes::VALIDATION_FAILED), "{}", invalid.body);
    let errors = p.errors.expect("a validation problem lists its fields");
    let kinds = p.error_codes.expect("and the keyword each one failed");
    assert!(!errors.is_empty() && errors.keys().eq(kinds.keys()));
}

#[tokio::test]
async fn the_inbox_reads() {
    let t = setup().await;
    let ctx = Ctx {
        lang: None,
        actor: Actor {
            sub: "agent:test".into(),
            username: "agent".into(),
            perms: vec!["*:*".into()],
            kind: ActorKind::Agent,
        },
        clock: t.state.clock.clone(),
        ids: t.state.ids.clone(),
        cause: None,
    };
    let input = json!({"data": {"question": "پرسش", "answer": "پاسخ", "position": 1,
                                "published": true}});
    t.state
        .proposals
        .propose(
            &ctx,
            NewProposal {
                origin: "assistant",
                key: "chat-1",
                command: "faq_item.create",
                input: &input,
                summary: "یک پرسش تازه",
                provenance: Provenance::Untrusted,
                effect_key: None,
                ttl: None,
            },
        )
        .await
        .unwrap();

    let view: InboxView = get(&t, inbox::INBOX).await.read("the inbox");
    assert!(view.failed.is_empty());
    let [item] = view.items.as_slice() else {
        panic!("one item waits, found {}", view.items.len());
    };
    assert_eq!(item.source, "proposal");
    let approve = item.approve.as_ref().expect("a proposal can be approved");
    assert!(commands_named(&t, &approve.command).await);
    let reject = item.reject.as_ref().expect("and rejected");
    assert!(commands_named(&t, &reject.command).await);
}

/// Whether the site describes a command of this name to the admin.
async fn commands_named(t: &T, name: &str) -> bool {
    let commands: Vec<CommandInfo> = get(t, command::COMMANDS).await.read("the command list");
    commands.iter().any(|c| c.name == name)
}

/// The word of a view that takes whichever one-answer read its node binds
/// (`ANY` in the kernel's `view.rs`). It is no read's name, so only the views
/// written here may say it: a new one is added by hand.
const ANY: &str = "any";
const READS_ANY: [&str; 6] = [
    "bar-chart",
    "donut-chart",
    "line-chart",
    "report-panel",
    "stat-card",
    "view-map",
];
/// And whichever read of rows, by its name.
const RECORDS: &str = "records";
const READS_RECORDS: [&str; 4] = ["data-table", "entity-form", "list-detail", "record-view"];

#[tokio::test]
async fn every_view_document_reads() {
    let t = setup().await;
    let views: Views = get(&t, view::VIEWS).await.read("the views");
    assert!(!views.views.is_empty() && !views.reads.is_empty());
    let mut nodes = 0;
    let mut any = Vec::new();
    let mut records = Vec::new();
    for def in &views.views {
        assert_eq!(def.kind, view::Kind::View, "{}", def.type_);
        assert!(!def.variants.is_empty(), "{} has no variant", def.type_);
        for fixture in &def.fixtures {
            let _: Node = read(&fixture["node"], &format!("a fixture of {}", def.type_));
            nodes += 1;
        }
        if let Some(read) = def.reads.as_ref().and_then(|r| r["source"].as_str()) {
            if read == ANY {
                any.push(def.type_.as_str());
                continue;
            }
            if read == RECORDS {
                records.push(def.type_.as_str());
                continue;
            }
            assert!(
                views.reads.iter().any(|r| r.name == read),
                "{} reads {read}, which is not listed",
                def.type_
            );
        }
    }
    assert!(nodes > 0, "no fixture was read as a node");
    any.sort_unstable();
    assert_eq!(any, READS_ANY, "the views that take any one-answer read");
    records.sort_unstable();
    assert_eq!(
        records, READS_RECORDS,
        "the views that take any read of rows"
    );
}

#[tokio::test]
async fn every_record_schema_reads() {
    let t = setup().await;
    let modules: Vec<ModuleInfo> = get(&t, view::MODULES).await.read("the module list");
    let records: Vec<_> = modules.iter().flat_map(|m| &m.entities).collect();
    assert!(!records.is_empty(), "a site has records");
    for record in records {
        assert_eq!(record.kind, view::Kind::Record, "{}", record.type_);
        assert!(record.label_plural.is_some(), "{}", record.type_);
        assert!(record.schema["properties"].is_object(), "{}", record.type_);
    }

    let settings: SettingsSchemas = get(&t, view::SCHEMA).await.read("the settings schemas");
    assert!(!settings.groups.is_empty());
    assert!(settings.groups.iter().all(|g| g.schema.is_object()));
}
