//! An answer's view over HTTP (UI primitives stage 6b-3, #670): the chat
//! reply and the conversation carry the checked tree; the view tools are
//! offered only to a caller that says it can draw a view; the tables a view
//! may list are the ones the person may open; a view's values reach neither
//! the model nor the reply; a chat client gets text only. The model is a
//! script, and the view is the proof answer the dashboard's browser test
//! draws (`web/dashboard/e2e/fixtures/answer.json`), read from disk.
//!
//! No feature is needed: the site module alone gives the entity tables
//! `site_page` and `site_post`. Every test boots a site in this process, so
//! every test holds the file's one lock.

mod bot_common;

use axum::{Router, http::StatusCode};
use bot_common::{Call, send};
use karb_core::{
    auth::create_user,
    capability::{AiRequest, AiResponse, CapabilityError, FakeAi, Role, ToolCall},
    config::Config,
    module::Capabilities,
};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;

/// Every test boots a site, which fills the process-wide registries: the
/// tests of this file run one at a time.
static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A password made at run time from the process id and the clock.
fn password() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("p{}-{nanos:x}", std::process::id())
}

struct T {
    app: Router,
    state: AppState,
    ai: Arc<FakeAi>,
    /// The owner's session cookie.
    owner: String,
    _dir: tempfile::TempDir,
    _one: tokio::sync::MutexGuard<'static, ()>,
}

async fn sign_in(app: &Router, username: &str, password: &str) -> String {
    let body = json!({"username": username, "password": password});
    let req = axum::http::Request::post("/v1/auth/login")
        .header(axum::http::header::CONTENT_TYPE, "application/json")
        .body(axum::body::Body::from(body.to_string()))
        .unwrap();
    let res = tower::ServiceExt::oneshot(app.clone(), req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let cookie = res.headers()[axum::http::header::SET_COOKIE].to_str();
    cookie.unwrap().split(';').next().unwrap().to_owned()
}

/// A site with the site module, a scripted model and a signed-in owner.
async fn setup() -> T {
    let one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let ai = Arc::new(FakeAi::default());
    let caps = Capabilities::default().with_ai(ai.clone());
    let (app, state) = build_app_with(
        Config::minimal(dir.path()),
        vec![Box::new(SiteModule)],
        caps,
    )
    .await
    .unwrap();
    // `assistant_parity` runs this file again with the site's switch on.
    if module_path!().starts_with("assistant_parity") {
        sqlx::query(
            "INSERT INTO engine_control (key, value, set_by, set_at)
             VALUES ('assistant', 1, 'test', '2026-12-22T00:00:00.000Z')",
        )
        .execute(&state.pool)
        .await
        .unwrap();
    }
    let pw = password();
    create_user(&state.pool, "owner", &pw, "admin")
        .await
        .unwrap();
    let owner = sign_in(&app, "owner", &pw).await;
    T {
        app,
        state,
        ai,
        owner,
        _dir: dir,
        _one: one,
    }
}

/// A second person whose role holds exactly `perms`; their session cookie.
async fn person(t: &T, name: &str, perms: &[&str]) -> String {
    sqlx::query("INSERT INTO roles (id, name, perms) VALUES (?, ?, ?)")
        .bind(format!("r-{name}"))
        .bind(name)
        .bind(json!(perms).to_string())
        .execute(&t.state.pool)
        .await
        .unwrap();
    let pw = password();
    create_user(&t.state.pool, name, &pw, name).await.unwrap();
    sign_in(&t.app, name, &pw).await
}

async fn get(t: &T, cookie: &str, uri: &str) -> (StatusCode, Value) {
    let call = Call {
        cookie: Some(cookie),
        ..Call::default()
    };
    send(&t.app, "GET", uri, call).await
}

async fn post(t: &T, cookie: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    let call = Call {
        cookie: Some(cookie),
        body: Some(body),
        ..Call::default()
    };
    send(&t.app, "POST", uri, call).await
}

/// One chat turn that must succeed; the reply.
async fn chat(t: &T, cookie: &str, body: Value) -> Value {
    let (status, reply) = post(t, cookie, "/v1/agent/chat", body).await;
    assert_eq!(status, StatusCode::OK, "{reply}");
    reply
}

async fn conversation(t: &T, cookie: &str, id: &str) -> (StatusCode, Value) {
    get(t, cookie, &format!("/v1/agent/conversations/{id}")).await
}

fn tool(name: &str, args: Value) -> Result<AiResponse, CapabilityError> {
    Ok(AiResponse {
        content: String::new(),
        tool_calls: vec![ToolCall {
            id: "c0".into(),
            name: name.into(),
            arguments: args.to_string(),
        }],
        usage: None,
    })
}

fn text(s: &str) -> Result<AiResponse, CapabilityError> {
    Ok(AiResponse {
        content: s.into(),
        tool_calls: vec![],
        usage: None,
    })
}

fn script(t: &T, steps: Vec<Result<AiResponse, CapabilityError>>) {
    t.ai.script.lock().unwrap().extend(steps);
}

fn seen(ai: &FakeAi) -> Vec<AiRequest> {
    ai.seen.lock().unwrap().clone()
}

fn offered(r: &AiRequest, name: &str) -> bool {
    r.tools.iter().any(|t| t.name == name)
}

/// The tool results the model was sent, in order, each read as JSON.
fn tool_results(ai: &FakeAi) -> Vec<Value> {
    let requests = seen(ai);
    let last = requests.last().expect("a model call");
    last.messages
        .iter()
        .filter(|m| m.role == Role::Tool)
        .map(|m| serde_json::from_str(&m.content).unwrap_or(Value::String(m.content.clone())))
        .collect()
}

/// The proof answer: a whole chat reply, as the dashboard's browser test mocks it.
fn proof() -> Value {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/dashboard/e2e/fixtures/answer.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// `view__show` with one `add` for each node directly under the view.
fn show(view: &Value) -> Result<AiResponse, CapabilityError> {
    let mut after = Value::Null;
    let mut ops = vec![];
    for child in view["children"].as_array().unwrap() {
        ops.push(json!({"op": "add", "parent": "", "after": after, "node": child}));
        after = child["id"].clone();
    }
    tool("view__show", json!({ "ops": ops }))
}

/// An object's keys, sorted.
fn keys(v: &Value) -> Vec<&str> {
    let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    keys
}

async fn count(t: &T, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql)
        .fetch_one(&t.state.pool)
        .await
        .unwrap()
}

async fn events(t: &T) -> Vec<String> {
    let rows: Vec<(String,)> = sqlx::query_as("SELECT event FROM event_log ORDER BY seq")
        .fetch_all(&t.state.pool)
        .await
        .unwrap();
    rows.into_iter().map(|(e,)| e).collect()
}

#[tokio::test]
async fn the_chat_reply_and_the_conversation_carry_the_view() {
    let t = setup().await;
    let proof = proof();
    let said = proof["reply"].as_str().unwrap();
    script(&t, vec![show(&proof["view"]), text(said)]);
    let reply = chat(
        &t,
        &t.owner,
        json!({"text": "بازدید این ماه چطور بود؟", "views": true}),
    )
    .await;

    // The reply has the shape the dashboard's mock has, and carries the tree
    // as the kernel checked and serialized it.
    assert_eq!(keys(&reply), keys(&proof));
    assert_eq!(reply["view"], proof["view"]);
    assert_eq!(reply["reply"], said);
    assert_eq!(reply["changeset_id"], Value::Null);
    assert_eq!(reply["proposal_ids"], json!([]));

    // The conversation: the reply with its view, every other message without the key.
    let id = reply["conversation_id"].as_str().unwrap();
    let (status, history) = conversation(&t, &t.owner, id).await;
    assert_eq!(status, StatusCode::OK);
    let messages = history["messages"].as_array().unwrap();
    assert!(messages.iter().all(|m| m["role"] != "tool"));
    let (last, earlier) = messages.split_last().unwrap();
    assert_eq!(keys(last), ["content", "role", "view"]);
    assert_eq!(last["view"], proof["view"]);
    assert_eq!(last["content"], said);
    assert_eq!(earlier[0]["content"], "بازدید این ماه چطور بود؟");
    for m in earlier {
        assert_eq!(keys(m), ["content", "role"], "{m}");
    }

    // A turn that does not ask for views answers `view: null`, and its
    // messages carry no view.
    script(&t, vec![text("سلام!")]);
    let plain = chat(&t, &t.owner, json!({"text": "سلام"})).await;
    assert_eq!(keys(&plain), keys(&proof));
    assert_eq!(plain["view"], Value::Null);
    let id = plain["conversation_id"].as_str().unwrap();
    let (_, history) = conversation(&t, &t.owner, id).await;
    for m in history["messages"].as_array().unwrap() {
        assert_eq!(keys(m), ["content", "role"], "{m}");
    }

    // In the data dashboard the stored tree is masked, as the text is.
    let (_, catalogue) = get(&t, &t.owner, "/v1/daftar/tables").await;
    let tables = catalogue["tables"].as_array().unwrap();
    let table = tables
        .iter()
        .find(|x| x["name"] == "agent_message")
        .unwrap();
    let columns = table["columns"].as_array().unwrap();
    for name in ["view", "content"] {
        let column = columns.iter().find(|c| c["name"] == name).unwrap();
        assert_eq!(column["mask"], "masked", "{name}");
    }
    let (status, rows) = get(&t, &t.owner, "/v1/daftar/tables/agent_message/rows").await;
    assert_eq!(status, StatusCode::OK);
    assert!(!rows.to_string().contains("stat-card"), "{rows}");
}

#[tokio::test]
async fn views_are_offered_only_when_the_caller_asks_and_never_with_a_page_context() {
    let t = setup().await;
    let page = json!({"slug": "home", "title": "خانه", "published": true,
                      "doc": {"sections": []}});
    let (status, page) = post(&t, &t.owner, "/v1/entities/page", json!({"data": page})).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    let context = json!({"type": "page", "id": page["id"]});
    let bodies = [
        (json!({"text": "سلام"}), false),
        (json!({"text": "سلام", "views": false}), false),
        (
            json!({"text": "سلام", "views": true, "context": context}),
            false,
        ),
        (json!({"text": "سلام", "views": true}), true),
    ];
    for (n, (body, drawing)) in bodies.into_iter().enumerate() {
        script(&t, vec![text("سلام!")]);
        let reply = chat(&t, &t.owner, body.clone()).await;
        assert_eq!(reply["view"], Value::Null);
        let requests = seen(&t.ai);
        assert_eq!(requests.len(), n + 1);
        let r = &requests[n];
        assert_eq!(offered(r, "view__show"), drawing, "{body}");
        assert_eq!(offered(r, "read__views"), drawing, "{body}");
        let system = &r.messages[0].content;
        assert_eq!(system.contains("view__show"), drawing, "{body}");
    }
    // `views` is a switch: any other value is refused before a model call.
    let (status, _) = post(
        &t,
        &t.owner,
        "/v1/agent/chat",
        json!({"text": "سلام", "views": "yes"}),
    )
    .await;
    assert!(status.is_client_error(), "{status}");
    assert_eq!(seen(&t.ai).len(), 4);
}

/// The `table` choices of `daftar.browse` in a catalogue the model read.
fn table_choices(catalogue: &Value) -> Value {
    let reads = catalogue["reads"].as_array().unwrap();
    let browse = reads.iter().find(|r| r["name"] == "daftar.browse").unwrap();
    browse["choices"]["table"].clone()
}

#[tokio::test]
async fn the_table_choices_are_the_person_s_readable_entity_tables() {
    let t = setup().await;
    script(&t, vec![tool("read__views", json!({})), text("دیدم.")]);
    chat(
        &t,
        &t.owner,
        json!({"text": "چه می‌توانی نشان بدهی؟", "views": true}),
    )
    .await;
    let catalogue = &tool_results(&t.ai)[0];

    // Exactly the entity tables `GET /v1/daftar/tables` gives this person,
    // each with the name a person knows it by.
    let (_, listed) = get(&t, &t.owner, "/v1/daftar/tables").await;
    let expected: Vec<Value> = listed["tables"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|x| !x["entity_type"].is_null())
        .map(|x| {
            let label = if x["label"].is_null() {
                &x["name"]
            } else {
                &x["label"]
            };
            json!({"value": x["name"], "label": label})
        })
        .collect();
    assert!(expected.len() >= 2, "{expected:?}");
    assert_eq!(table_choices(catalogue), json!(expected));
    let names: Vec<&str> = expected
        .iter()
        .map(|c| c["value"].as_str().unwrap())
        .collect();
    assert!(
        names.contains(&"site_post") && names.contains(&"site_page"),
        "{names:?}"
    );
    // A table that is not a record's is not a choice.
    assert!(
        !names.contains(&"agent_message") && !names.contains(&"users"),
        "{names:?}"
    );

    // The catalogue is the five offered views, described and nothing more.
    let types: Vec<&str> = catalogue["views"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["type"].as_str().unwrap())
        .collect();
    assert_eq!(
        types,
        [
            "data-table",
            "report-panel",
            "stat-card",
            "view-grid",
            "view-stack"
        ]
    );
    assert!(!catalogue.to_string().contains("fixtures"));
}

#[tokio::test]
async fn a_view_shows_a_person_only_what_the_read_s_route_allows() {
    let t = setup().await;
    // The owner has a conversation with a view of their own.
    let proof = proof();
    script(&t, vec![show(&proof["view"]), text("نما را گذاشتم.")]);
    let owners = chat(&t, &t.owner, json!({"text": "نوشته‌ها", "views": true})).await;
    assert_eq!(owners["view"], proof["view"]);

    // A person who may chat and nothing else is offered no table.
    let chatter = person(&t, "chatter", &["agent:chat"]).await;
    let before = seen(&t.ai).len();
    script(
        &t,
        vec![
            tool("read__views", json!({})),
            show(&proof["view"]),
            text("نمی‌توانم این فهرست را نشان بدهم."),
        ],
    );
    let reply = chat(
        &t,
        &chatter,
        json!({"text": "نوشته‌ها را نشان بده", "views": true}),
    )
    .await;
    assert_eq!(reply["view"], Value::Null);
    assert_eq!(reply["reply"], "نمی‌توانم این فهرست را نشان بدهم.");
    assert_eq!(seen(&t.ai).len(), before + 3);
    let results = tool_results(&t.ai);
    assert_eq!(table_choices(&results[0]), json!([]));
    // So a table bound to `site_post` is refused, and the model is told why.
    let errors = results[1]["errors"].as_object().unwrap();
    assert_eq!(errors.len(), 1, "{errors:?}");
    let (pointer, e) = errors.iter().next().unwrap();
    assert_eq!(pointer, "/view/children/2/bind/where/table");
    assert_eq!(e["code"], "bind.choice");

    // The read's own route refuses that person too: the view could not have
    // shown them the rows.
    let (status, body) = get(&t, &chatter, "/v1/daftar/tables/site_post/rows").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    let (status, _) = get(&t, &t.owner, "/v1/daftar/tables/site_post/rows").await;
    assert_eq!(status, StatusCode::OK);
    // A conversation and its view are its owner's alone.
    let id = owners["conversation_id"].as_str().unwrap();
    let (status, body) = conversation(&t, &chatter, id).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "agent.conversation_not_found");
    assert!(!body.to_string().contains("stat-card"), "{body}");
    let (status, _) = conversation(&t, &t.owner, id).await;
    assert_eq!(status, StatusCode::OK);
}

/// `entities.*` give a value as stored, a phone among them: the assistant is
/// not told of them, and an answer that names one is refused, in each of the
/// three blocks that draw rows.
#[tokio::test]
async fn the_assistant_is_never_given_a_record_as_stored() {
    let t = setup().await;
    let blocks = [
        ("data-table", "entities.list", "bind.source"),
        ("list-detail", "entities.list", "view.not_offered"),
        ("entity-form", "entities.row", "view.not_offered"),
    ];
    let mut script_ = vec![tool("read__views", json!({}))];
    for (type_, from, _) in blocks {
        let label = json!({"label": "نوشته‌ها"});
        let props = if type_ == "data-table" {
            label
        } else {
            json!({})
        };
        let node = json!({"id": "a", "type": type_, "props": props,
            "bind": {"from": from, "where": {"type": "post"}}});
        script_.push(show(&json!({ "children": [node] })));
    }
    script_.push(text("نشد."));
    script(&t, script_);
    let said = json!({"text": "نوشته‌ها را نشان بده", "views": true});
    let reply = chat(&t, &t.owner, said).await;
    assert!(reply["view"].is_null(), "{reply}");
    let results = tool_results(&t.ai);
    let catalogue = results[0].to_string();
    assert!(catalogue.contains("daftar.browse"), "{catalogue}");
    assert!(!catalogue.contains("entities."), "{catalogue}");
    for ((type_, _, why), result) in blocks.iter().zip(&results[1..]) {
        assert_ne!(result["shown"], true, "{type_}: {result}");
        assert!(result.to_string().contains(why), "{type_}: {result}");
    }
}

/// What a screen document alone may say on a table: the assistant is not told
/// of it, and an answer that says it is refused.
#[tokio::test]
async fn a_table_s_document_props_are_closed_to_the_assistant() {
    let t = setup().await;
    let closed = [
        ("columns", json!(["title"])),
        ("emptyTitle", json!("هیچ")),
        ("emptyText", json!("هیچ")),
        ("emptyIcon", json!("folder")),
        ("offText", json!("هیچ")),
        ("search", json!(true)),
        ("filter", json!("published")),
    ];
    let mut script_ = vec![tool("read__views", json!({}))];
    for (key, value) in &closed {
        let mut props = json!({"label": "نوشته‌ها"});
        props[*key] = value.clone();
        let node = json!({"id": "a", "type": "data-table", "props": props,
            "bind": {"from": "daftar.browse", "where": {"table": "site_post"}}});
        script_.push(show(&json!({ "children": [node] })));
    }
    script_.push(text("نشد."));
    script(&t, script_);
    let said = json!({"text": "نوشته‌ها را نشان بده", "views": true});
    let reply = chat(&t, &t.owner, said).await;
    assert!(reply["view"].is_null(), "{reply}");
    let results = tool_results(&t.ai);
    let views = results[0]["views"].as_array().expect("the catalogue");
    let table = views.iter().find(|v| v["type"] == "data-table").unwrap();
    for (key, _) in &closed {
        assert!(table["props"]["properties"].get(key).is_none(), "{key}");
    }
    assert!(table["props"]["properties"].get("label").is_some());
    // Only three answers are tried in one turn; each names its own prop.
    for ((key, _), result) in closed.iter().zip(&results[1..4]) {
        assert_ne!(result["shown"], true, "{key}: {result}");
        assert!(
            result.to_string().contains(&format!("props/{key}")),
            "{key}: {result}"
        );
    }
}

#[tokio::test]
async fn a_view_s_values_reach_neither_the_model_nor_the_reply() {
    let t = setup().await;
    let planted = format!("راز{}", std::process::id());
    let post_data = json!({"slug": "planted", "title": planted, "body": "متن", "published": true});
    let (status, made) = post(
        &t,
        &t.owner,
        "/v1/entities/post",
        json!({"data": post_data}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    // The person can read it, through the read's own route.
    let (_, rows) = get(&t, &t.owner, "/v1/daftar/tables/site_post/rows").await;
    assert!(rows.to_string().contains(&planted), "{rows}");

    // A view that repeats the public posts and lists the posts table.
    let view = json!({"children": [
        {"id": "each", "type": "view-stack", "props": {"gap": "s"},
         "bind": {"from": "site.posts", "limit": 3},
         "children": [{"id": "one", "type": "stat-card",
                       "props": {"label": "{{item.title}}", "value": "{{item.slug}}"}}]},
        {"id": "posts", "type": "data-table", "props": {"label": "نوشته‌ها"},
         "bind": {"from": "daftar.browse", "where": {"table": "site_post"}}}
    ]});
    script(
        &t,
        vec![
            tool("read__views", json!({})),
            show(&view),
            text("فهرست نوشته‌ها را گذاشتم."),
        ],
    );
    let reply = chat(
        &t,
        &t.owner,
        json!({"text": "نوشته‌ها را نشان بده", "views": true}),
    )
    .await;
    assert_eq!(
        reply["view"]["children"][0]["children"][0]["props"]["label"],
        "{{item.title}}"
    );
    assert_eq!(
        reply["view"]["children"][1]["bind"]["where"]["table"],
        "site_post"
    );

    // Nothing the model was sent holds the planted title: not the catalogue,
    // not a tool result.
    let requests = seen(&t.ai);
    assert_eq!(requests.len(), 3);
    let sent = serde_json::to_string(&requests).unwrap();
    assert!(!sent.contains(&planted));
    let results = tool_results(&t.ai);
    assert_eq!(results[1]["shown"], true);
    assert_eq!(keys(&results[1]), ["nodes", "outline", "shown"]);
    // Neither does the reply, nor the stored conversation.
    assert!(!reply.to_string().contains(&planted));
    let id = reply["conversation_id"].as_str().unwrap();
    let (_, history) = conversation(&t, &t.owner, id).await;
    assert!(!history.to_string().contains(&planted));
    let stored: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT content, view FROM agent_message WHERE conversation_id = ?")
            .bind(id)
            .fetch_all(&t.state.pool)
            .await
            .unwrap();
    assert!(stored.iter().any(|(_, v)| v.is_some()));
    for (content, view) in stored {
        assert!(!content.contains(&planted), "{content}");
        assert!(!view.unwrap_or_default().contains(&planted));
    }
}

#[tokio::test]
async fn a_turn_with_a_view_writes_nothing_but_the_conversation() {
    let t = setup().await;
    let proof = proof();
    // What a turn without a view writes: its messages, the metering of its
    // two model calls and one `agent.turn` event.
    let before = events(&t).await.len();
    script(&t, vec![tool("read__brain", json!({})), text("سلام!")]);
    chat(&t, &t.owner, json!({"text": "سلام", "views": true})).await;
    let without_a_view = events(&t).await.split_off(before);
    assert_eq!(without_a_view.last().unwrap(), "agent.turn");

    let rows = [
        "SELECT COUNT(*) FROM changeset",
        "SELECT COUNT(*) FROM proposal",
        "SELECT COUNT(*) FROM site_page",
        "SELECT COUNT(*) FROM site_post",
        "SELECT COUNT(*) FROM settings",
    ];
    let mut counts = vec![];
    for sql in rows {
        counts.push(count(&t, sql).await);
    }
    let messages = count(&t, "SELECT COUNT(*) FROM agent_message").await;
    let before = events(&t).await.len();
    script(&t, vec![show(&proof["view"]), text("نما را گذاشتم.")]);
    let reply = chat(&t, &t.owner, json!({"text": "بازدید", "views": true})).await;
    assert_eq!(reply["view"], proof["view"]);

    // A turn with a view writes the same events, and no other row.
    assert_eq!(events(&t).await.split_off(before), without_a_view);
    for (sql, was) in rows.into_iter().zip(counts) {
        assert_eq!(count(&t, sql).await, was, "{sql}");
    }
    // user, the call, its result, the reply.
    assert_eq!(
        count(&t, "SELECT COUNT(*) FROM agent_message").await,
        messages + 4
    );
    assert_eq!(reply["changeset_id"], Value::Null);
    assert_eq!(reply["proposal_ids"], json!([]));
    // The view tools are not commands: neither is listed anywhere a command is.
    for uri in ["/v1/commands", "/v1/agent/tools"] {
        let (status, listed) = get(&t, &t.owner, uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        let listed = listed.to_string();
        assert!(
            !listed.contains("view__show") && !listed.contains("view.show"),
            "{uri}"
        );
        assert!(!listed.contains("read__views"), "{uri}");
    }
}

#[tokio::test]
async fn a_bale_reply_is_text_only() {
    let _one = ONE.lock().await;
    let t = bot_common::setup().await;
    bot_common::fund(&t.state, 10_000_000).await;
    let (token, _) = bot_common::link(&t, "ext:42").await;
    let proof = proof();
    t.ai.script.lock().unwrap().extend([
        show(&proof["view"]),
        tool("read__views", json!({})),
        text("بازدید این ماه خوب بود."),
    ]);
    let body = json!({"text": "بازدید این ماه چطور بود؟", "turn_ref": "ext:1001"});
    let (status, answer) = bot_common::chat(&t, &token, body.clone()).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    // Text, and what a chat client had before: no view.
    assert_eq!(
        keys(&answer),
        [
            "changeset_id",
            "conversation_id",
            "proposal_ids",
            "reply",
            "review_url"
        ]
    );
    assert_eq!(answer["reply"], "بازدید این ماه خوب بود.");
    assert!(!answer.to_string().contains("stat-card"));

    // The model was offered no view tool and told nothing about views, and a
    // call of one was answered as a tool that does not exist.
    let requests = seen(&t.ai);
    assert_eq!(requests.len(), 3);
    for r in &requests {
        assert!(!offered(r, "view__show") && !offered(r, "read__views"));
        assert!(!r.messages[0].content.contains("view__show"));
    }
    assert_eq!(
        tool_results(&t.ai),
        [
            json!({"error": "unknown tool"}),
            json!({"error": "unknown tool"})
        ]
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM agent_message WHERE view IS NOT NULL")
            .fetch_one(&t.state.pool)
            .await
            .unwrap(),
        0
    );

    // The same message again: the stored text, still without a view.
    let (status, again) = bot_common::chat(&t, &token, body).await;
    assert_eq!(status, StatusCode::OK, "{again}");
    assert_eq!(again, answer);
    assert_eq!(seen(&t.ai).len(), 3);
    // A chat client cannot ask for views: the route takes no such key.
    let asking = json!({"text": "نما بده", "turn_ref": "ext:1002", "views": true});
    let (status, _) = bot_common::chat(&t, &token, asking).await;
    assert!(status.is_client_error(), "{status}");
    assert_eq!(seen(&t.ai).len(), 3);
}

/// One message may change a page and show a view: the change waits for the
/// owner and the view is under the reply.
#[tokio::test]
async fn one_message_can_change_a_page_and_show_a_view() {
    let t = setup().await;
    let proof = proof();
    let page = json!({"slug": "about", "title": "دربارهٔ ما", "published": true,
        "doc": {"sections": [{"blocks": [
            {"id": "t1", "type": "text", "props": {"markdown": "یک"}},
            {"id": "t2", "type": "text", "props": {"markdown": "دو"}}]}]}});
    let (status, page) = post(&t, &t.owner, "/v1/entities/page", json!({"data": page})).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    let id = page["id"].as_str().unwrap();
    script(
        &t,
        vec![
            tool("read__page", json!({ "id": id })),
            tool(
                "page__change",
                json!({"page_id": id, "ops": [{"op": "remove", "id": "t1"}]}),
            ),
            show(&proof["view"]),
            text("پیشنهاد دادم و نشان دادم."),
        ],
    );
    let body = json!({"text": "بند اول را بردار و بازدید را نشان بده", "views": true});
    let reply = chat(&t, &t.owner, body).await;
    assert!(reply["changeset_id"].is_string(), "{reply}");
    assert_eq!(reply["view"], proof["view"]);
}

/// The site's engine switch.
async fn switch(t: &T, on: bool) {
    sqlx::query(
        "INSERT OR REPLACE INTO engine_control (key, value, set_by, set_at)
         VALUES ('assistant', ?, 'test', '2026-12-23T00:00:00.000Z')",
    )
    .bind(i64::from(on))
    .execute(&t.state.pool)
    .await
    .unwrap();
}

/// A conversation begun on one engine is followed up on the other: the view
/// of the last reply is the one that changes.
#[tokio::test]
async fn a_follow_up_changes_the_view_after_the_engine_switch_is_flipped() {
    let t = setup().await;
    let proof = proof();
    let mut left: Vec<&str> = proof["view"]["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert!(left.len() >= 3, "the proof view has nodes to remove");

    switch(&t, false).await;
    script(&t, vec![show(&proof["view"]), text("نشان دادم.")]);
    let first = chat(&t, &t.owner, json!({"text": "نشان بده", "views": true})).await;
    let id = &first["conversation_id"];

    for on in [true, false] {
        switch(&t, on).await;
        let gone = left.pop().unwrap();
        let ops = json!({"on": "last", "ops": [{"op": "remove", "id": gone}]});
        script(&t, vec![tool("view__show", ops), text("برداشتم.")]);
        let body = json!({"text": "کمتر", "views": true, "conversation_id": id});
        let reply = chat(&t, &t.owner, body).await;
        let now: Vec<&str> = reply["view"]["children"]
            .as_array()
            .unwrap_or_else(|| panic!("switch {on}: {reply}"))
            .iter()
            .map(|c| c["id"].as_str().unwrap())
            .collect();
        assert_eq!(now, left, "switch {on}");
    }
}
