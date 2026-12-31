//! The block style keys of place (`span`, `span_rows`, `stay`): what a release
//! that only reads them must refuse, and what a release that writes them must
//! accept. `karb_core::site::node::WRITES_PLACE_KEYS` says which this one is;
//! every test has both arms and runs over every key of `PLACE_STYLE`, so a key
//! added there is tried at every door from its first day
//! (`docs/architecture/STORED_SHAPES.md`). Drawn, kept, moved and removed are
//! the same in both.
//!
//! Tried through the commands, the editor's API, the served schemas, a saved
//! piece, a pack, a restore and the assistant (a scripted model).

mod bot_common;

use axum::{Router, http::StatusCode};
use bot_common::{Call, send};
use karb_core::{
    auth::{Actor, create_user},
    capability::{AiResponse, CapabilityError, FakeAi, Role, ToolCall},
    clock::SystemClock,
    command::CommandError,
    config::Config,
    ctx::Ctx,
    ids::UuidV7,
    module::Capabilities,
    site::{
        SiteModule, all_blocks,
        node::{PLACE_STYLE, WRITES_PLACE_KEYS, refuse_place_writes},
    },
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Every test boots a site, which fills the process-wide registries.
static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const KEYS: [(&str, &str, &str, &str); 3] = [
    ("span", "2", "3", "grid-column:span 2"),
    ("span_rows", "2", "1", "grid-row:span 2"),
    ("stay", "on", "off", "position:sticky"),
];

struct T {
    app: Router,
    state: AppState,
    ai: Arc<FakeAi>,
    owner: String,
    _dir: tempfile::TempDir,
    _one: tokio::sync::MutexGuard<'static, ()>,
}

fn ctx() -> Ctx {
    let mut actor = Actor::system();
    actor.perms = vec!["page:write".into(), "settings:write".into()];
    Ctx {
        lang: None,
        actor,
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7),
        cause: None,
    }
}

async fn run(t: &T, command: &str, input: Value) -> Result<Value, CommandError> {
    t.state.commands.run(&ctx(), command, input).await
}

/// A site with the page builder on, a scripted model and a signed-in owner.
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
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let pw = format!("p{}-{nanos:x}", std::process::id());
    create_user(&state.pool, "owner", &pw, "admin")
        .await
        .unwrap();
    let body = json!({"username": "owner", "password": pw});
    let req = axum::http::Request::post("/v1/auth/login")
        .header(axum::http::header::CONTENT_TYPE, "application/json")
        .body(axum::body::Body::from(body.to_string()))
        .unwrap();
    let res = tower::ServiceExt::oneshot(app.clone(), req).await.unwrap();
    let cookie = res.headers()[axum::http::header::SET_COOKIE].to_str();
    let owner = cookie.unwrap().split(';').next().unwrap().to_owned();
    let t = T {
        app,
        state,
        ai,
        owner,
        _dir: dir,
        _one: one,
    };
    let on = json!({"group": "layout", "value": {"enabled": true}, "version": 0});
    run(&t, "settings.update", on).await.unwrap();
    t
}

async fn call(t: &T, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let call = Call {
        cookie: Some(&t.owner),
        body,
        ..Call::default()
    };
    send(&t.app, method, uri, call).await
}

/// The public page's HTML.
async fn visit(t: &T, path: &str) -> String {
    let req = axum::http::Request::get(path)
        .body(axum::body::Body::empty())
        .unwrap();
    let res = tower::ServiceExt::oneshot(t.app.clone(), req)
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{path}");
    let body = http_body_util::BodyExt::collect(res.into_body()).await;
    String::from_utf8(body.unwrap().to_bytes().to_vec()).unwrap()
}

fn paragraph(id: &str, style: Value) -> Value {
    let mut b = json!({"id": id, "type": "paragraph", "props": {"text": id}});
    if !style.is_null() {
        b["style"] = style;
    }
    b
}

/// A page holding a three-column grid with the blocks `x` and `y`.
fn page(slug: &str, x: Value) -> Value {
    json!({"slug": slug, "title": "t", "published": true, "doc": {"sections": [{"blocks": [
        {"id": "g", "type": "grid", "props": {}, "style": {"columns": "3"},
         "children": [paragraph("x", x), paragraph("y", Value::Null)]}]}]}})
}

fn piece(t: &str, style: Value) -> Value {
    json!({"type": t, "version": 1, "label": "L", "hint": "h.", "description": "D.",
        "region": "page", "slots": [], "fixtures": [{"title": "a"}],
        "schema": {"type": "object", "additionalProperties": false, "x-order": ["title"],
                   "required": ["title"],
                   "properties": {"title": {"type": "string", "maxLength": 160, "x-label": "T"}}},
        "variants": [{"id": "card", "label": "C", "body":
            {"id": "box", "type": "box", "props": {}, "children": [
                {"id": "words", "type": "text", "props": {"markdown": "{{props.title}}"},
                 "style": style}]}}]})
}

/// The page as stored: `(data, version)`.
async fn stored(t: &T, id: &str) -> (Value, i64) {
    let (data, version): (String, i64) =
        sqlx::query_as("SELECT data, version FROM site_page WHERE id = ?")
            .bind(id)
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
    (serde_json::from_str(&data).unwrap(), version)
}

async fn count(t: &T, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
        .fetch_one(&t.state.pool)
        .await
        .unwrap()
}

/// A write that adds or changes a key: refused while they are only read,
/// accepted once they are written.
#[track_caller]
fn adds<T: std::fmt::Debug>(what: &str, out: Result<T, CommandError>) {
    if WRITES_PLACE_KEYS {
        assert!(out.is_ok(), "{what}: refused: {out:?}");
    } else {
        refused(what, out);
    }
}

#[test]
fn every_key_of_place_is_tried() {
    assert_eq!(KEYS.map(|k| k.0), PLACE_STYLE);
}

#[track_caller]
fn refused<T: std::fmt::Debug>(what: &str, out: Result<T, CommandError>) {
    match out {
        Err(CommandError::Invalid(e)) => assert!(
            e.codes.values().any(|c| c == "style.not_yet"),
            "{what}: refused for another reason: {:?}",
            e.codes
        ),
        other => panic!("{what}: an only-read style key was written: {other:?}"),
    }
}

#[tokio::test]
async fn each_command_that_could_add_one() {
    let t = setup().await;
    let made = run(&t, "page.create", json!({"data": page("a", Value::Null)}))
        .await
        .unwrap();
    let id = made["id"].as_str().unwrap().to_owned();
    for (key, value, ..) in KEYS {
        let style = json!({ key: value });
        // Each edit starts from the page without a key, so each one adds it.
        let plain = async || {
            let version = stored(&t, &id).await.1;
            if style_of_x(&stored(&t, &id).await.0).is_null() {
                return version;
            }
            let input = json!({"page_id": id, "version": version, "ops": [
                {"op": "style", "id": "x", "style": { key: null }}]});
            run(&t, "page.change", input).await.unwrap();
            stored(&t, &id).await.1
        };
        let new = page(&format!("made-{}", key.replace('_', "-")), style.clone());
        adds(
            &format!("page.create {key}"),
            run(&t, "page.create", json!({"data": new})).await,
        );
        let edit = json!({"id": id, "version": plain().await, "data": page("a", style.clone())});
        adds(
            &format!("page.update {key}"),
            run(&t, "page.update", edit).await,
        );
        // The editor's save.
        let body = json!({"version": plain().await, "data": page("a", style.clone())});
        let (status, b) = call(&t, "PUT", &format!("/v1/entities/page/{id}"), Some(body)).await;
        if WRITES_PLACE_KEYS {
            assert_eq!(status, StatusCode::OK, "editor {key}: {b}");
        } else {
            assert_eq!(
                status,
                StatusCode::UNPROCESSABLE_ENTITY,
                "editor {key}: {b}"
            );
            assert!(b.to_string().contains("style.not_yet"), "editor {key}: {b}");
        }
        let op = json!({"op": "style", "id": "x", "style": style});
        let input = json!({"page_id": id, "version": plain().await, "ops": [op]});
        adds(
            &format!("page.change style {key}"),
            run(&t, "page.change", input).await,
        );
        let op = json!({"op": "add", "parent": "g", "after": null,
            "node": paragraph(&format!("o-{}", key.replace('_', "-")), style.clone())});
        let input = json!({"page_id": id, "version": plain().await, "ops": [op]});
        adds(
            &format!("page.change add {key}"),
            run(&t, "page.change", input).await,
        );
        let add = json!({"page_id": id, "version": stored(&t, &id).await.1,
            "block": paragraph(&format!("b-{}", key.replace('_', "-")), style.clone())});
        adds(
            &format!("page.add_block {key}"),
            run(&t, "page.add_block", add).await,
        );
        let name = format!("lib_{}", key.replace('_', ""));
        let save = json!({"piece": piece(&name, style.clone()), "base_version": 0});
        adds(
            &format!("composition.save {key}"),
            run(&t, "composition.save", save).await,
        );
        let create = json!({"data": page("dry", style)});
        adds(
            &format!("proposal dry run {key}"),
            t.state
                .commands
                .dry_run(&ctx(), "page.create", create)
                .await,
        );
    }
    if !WRITES_PLACE_KEYS {
        assert_eq!(stored(&t, &id).await.1, 1);
        assert_eq!(count(&t, "site_page").await, 1);
        assert_eq!(count(&t, "site_composition").await, 0);
    }
}

fn style_of_x(data: &Value) -> Value {
    data["doc"]["sections"][0]["blocks"][0]["children"]
        .as_array()
        .and_then(|c| c.iter().find(|b| b["id"] == "x"))
        .map_or(Value::Null, |b| b["style"].clone())
}

#[tokio::test]
async fn a_stored_one_is_drawn_kept_and_can_be_removed() {
    let t = setup().await;
    let made = run(&t, "page.create", json!({"data": page("a", Value::Null)}))
        .await
        .unwrap();
    let id = made["id"].as_str().unwrap().to_owned();
    // As a build that wrote them left the row.
    let all = json!({"span": "2", "span_rows": "2", "stay": "on"});
    sqlx::query("UPDATE site_page SET data = json_set(data, '$.doc.sections[0].blocks[0].children[0].style', json(?)) WHERE id = ?")
        .bind(all.to_string())
        .bind(&id)
        .execute(&t.state.pool)
        .await
        .unwrap();
    let html = visit(&t, "/a").await;
    for (key, .., mark) in KEYS {
        assert!(html.contains(mark), "{key} is not drawn");
    }
    let style =
        |data: &Value| data["doc"]["sections"][0]["blocks"][0]["children"][0]["style"].clone();

    // The editor's save of the page as it reads it.
    let uri = format!("/v1/entities/page/{id}");
    let (data, version) = stored(&t, &id).await;
    let body = json!({"data": data, "version": version});
    let (status, b) = call(&t, "PUT", &uri, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{b}");
    assert_eq!(style(&stored(&t, &id).await.0), all);

    // Another block is edited, the block that holds them is moved.
    for op in [
        json!({"op": "set", "id": "y", "props": {"text": "new"}}),
        json!({"op": "move", "id": "x", "parent": "g", "after": "y"}),
    ] {
        let version = stored(&t, &id).await.1;
        let input = json!({"page_id": id, "version": version, "ops": [op]});
        run(&t, "page.change", input).await.unwrap();
    }
    let (data, version) = stored(&t, &id).await;
    assert_eq!(
        data["doc"]["sections"][0]["blocks"][0]["children"][1]["style"],
        all
    );

    for (key, _, other, _) in KEYS {
        let input = json!({"page_id": id, "version": version, "ops": [
            {"op": "style", "id": "x", "style": { key: other }}]});
        let input = with_version(input, stored(&t, &id).await.1);
        adds(
            &format!("changing {key}"),
            run(&t, "page.change", input).await,
        );
        // Copied to another block: a new use.
        let version = stored(&t, &id).await.1;
        let input = json!({"page_id": id, "version": version, "ops": [
            {"op": "style", "id": "y", "style": { key: all[key] }}]});
        adds(
            &format!("copying {key}"),
            run(&t, "page.change", input).await,
        );
    }
    for block in ["x", "y"] {
        for (key, ..) in KEYS {
            let version = stored(&t, &id).await.1;
            let input = json!({"page_id": id, "version": version, "ops": [
                {"op": "style", "id": block, "style": { key: null }}]});
            run(&t, "page.change", input).await.unwrap();
        }
    }
    let data = stored(&t, &id).await.0;
    assert!(!data.to_string().contains("\"stay\""), "{data}");
    assert!(!data.to_string().contains("\"span"), "{data}");
}

fn with_version(mut input: Value, version: i64) -> Value {
    input["version"] = json!(version);
    input
}

/// An old version that holds the keys, put back after they were taken out.
#[tokio::test]
async fn a_restore_adds_them_again() {
    let t = setup().await;
    let made = run(&t, "page.create", json!({"data": page("a", Value::Null)}))
        .await
        .unwrap();
    let id = made["id"].as_str().unwrap().to_owned();
    let all = json!({"span": "2", "span_rows": "2", "stay": "on"});
    // Version 1 as a build that wrote them left it, in the row and in history.
    for (table, column, path) in [
        (
            "site_page",
            "data",
            "$.doc.sections[0].blocks[0].children[0].style",
        ),
        (
            "document_version",
            "body",
            "$.doc.sections[0].blocks[0].children[0].style",
        ),
    ] {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE {table} SET {column} = json_set({column}, '{path}', json(?))"
        )))
        .bind(all.to_string())
        .execute(&t.state.pool)
        .await
        .unwrap();
    }
    for (key, ..) in KEYS {
        let version = stored(&t, &id).await.1;
        let input = json!({"page_id": id, "version": version, "ops": [
            {"op": "style", "id": "x", "style": { key: null }}]});
        run(&t, "page.change", input).await.unwrap();
    }
    let head: i64 = sqlx::query_scalar("SELECT max(version) FROM document_version")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    let input = json!({"kind": "page", "id": id, "version": 1, "base": head});
    adds("document.revert", run(&t, "document.revert", input).await);
    if WRITES_PLACE_KEYS {
        assert_eq!(style_of_x(&stored(&t, &id).await.0), all);
    }
}

#[tokio::test]
async fn a_new_version_of_a_saved_piece_carries_what_the_piece_has() {
    let t = setup().await;
    let save = json!({"piece": piece("lib_a", Value::Null), "base_version": 0});
    run(&t, "composition.save", save).await.unwrap();
    sqlx::query("UPDATE site_composition SET data = json_set(data, '$.variants[0].body.children[0].style', json('{\"stay\":\"on\"}'))")
        .execute(&t.state.pool)
        .await
        .unwrap();
    let mut next = piece("lib_a", json!({"stay": "on"}));
    next["label"] = json!("again");
    let save = json!({"piece": next, "base_version": 1});
    run(&t, "composition.save", save).await.unwrap();
    // Another piece does not get it from this one.
    let save = json!({"piece": piece("lib_b", json!({"stay": "on"})), "base_version": 0});
    adds("another piece", run(&t, "composition.save", save).await);
}

/// While they are only read, the kernel cuts the grid's description before its
/// sentences on the place keys.
#[tokio::test]
async fn the_grid_says_exactly_this() {
    let _t = setup().await;
    let grid = all_blocks().into_iter().find(|b| b.type_ == "grid");
    let said = grid.expect("the grid").description;
    if WRITES_PLACE_KEYS {
        assert!(said.contains("may take span (1, 2, 3, 4, full)"), "{said}");
        return;
    }
    assert_eq!(
        said,
        "A container: its blocks in equal columns (columns 1 to 6, may change by screen), or in two unequal columns from the tablet screen up (tracks start_wide or end_wide; not with columns). One column on phones unless columns says otherwise. flow (normal or reverse, may change by screen) puts its blocks in the reverse order on the screens named: one picture can stand above the words on a phone and beside them on a tablet."
    );
}

#[tokio::test]
async fn the_schemas_and_the_editor_form_offer_them_only_when_written() {
    let t = setup().await;
    let (status, schema) = call(&t, "GET", "/v1/modules", None).await;
    assert_eq!(status, StatusCode::OK);
    let text = schema.to_string();
    assert!(text.contains("x-style-kept"), "no page schema served");
    assert_eq!(
        text.contains("\"place\":{"),
        WRITES_PLACE_KEYS,
        "the place form"
    );
    let commands = t.state.commands.list().to_string();
    for (key, ..) in KEYS {
        assert_eq!(
            commands.contains(&format!("\"{key}\":{{")),
            WRITES_PLACE_KEYS,
            "a command's input schema and {key}"
        );
    }
}

#[test]
fn a_pack_and_the_shipped_content() {
    let dir = tempfile::tempdir().unwrap();
    // A whole shipped pack, with one more page that holds a key.
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/one-page");
    let mut todo = vec![shipped.clone()];
    while let Some(from) = todo.pop() {
        let to = dir.path().join(from.strip_prefix(&shipped).unwrap());
        if from.is_dir() {
            std::fs::create_dir_all(&to).unwrap();
            todo.extend(std::fs::read_dir(&from).unwrap().map(|e| e.unwrap().path()));
        } else {
            std::fs::copy(&from, &to).unwrap();
        }
    }
    let whole: Value =
        serde_json::from_str(&std::fs::read_to_string(shipped.join("pack.json")).unwrap()).unwrap();
    for (key, value, ..) in KEYS {
        let mut pack = whole.clone();
        let more = page("made", json!({ key: value }));
        pack["pages"].as_array_mut().unwrap().push(more);
        std::fs::write(dir.path().join("pack.json"), pack.to_string()).unwrap();
        let out = karb_server::pack::load(dir.path().to_str().unwrap());
        if WRITES_PLACE_KEYS {
            assert!(out.is_ok(), "a pack with {key}: {:#}", out.err().unwrap());
        } else {
            let e = out
                .err()
                .unwrap_or_else(|| panic!("a pack with {key} loads"));
            assert!(format!("{e:#}").contains("only read"), "{e:#}");
        }
    }
    // Shipped content may hold them once they are written.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut todo: Vec<PathBuf> = ["packs", "showcases", "sites", "countries", "themes"]
        .iter()
        .map(|d| root.join(d))
        .collect();
    let mut read = 0;
    while let Some(p) = todo.pop() {
        if p.is_dir() {
            todo.extend(std::fs::read_dir(&p).unwrap().map(|e| e.unwrap().path()));
        } else if p.extension().is_some_and(|x| x == "json")
            && let Ok(v) = serde_json::from_str::<Value>(&std::fs::read_to_string(&p).unwrap())
        {
            read += 1;
            let found = refuse_place_writes(&v, &[]);
            // Nothing is found once writing is on: the gate is open.
            assert!(found.is_empty(), "{}: {found:?}", p.display());
        }
    }
    assert!(read > 10, "only {read} files read");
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

/// The assistant asks to add each key; `engine`: with the site's switch for
/// the durable run on.
async fn the_assistant_tries(engine: bool) {
    let t = setup().await;
    if engine {
        sqlx::query(
            "INSERT INTO engine_control (key, value, set_by, set_at)
             VALUES ('assistant', 1, 'test', '2026-12-22T00:00:00.000Z')",
        )
        .execute(&t.state.pool)
        .await
        .unwrap();
    }
    let made = run(&t, "page.create", json!({"data": page("a", Value::Null)}))
        .await
        .unwrap();
    let id = made["id"].as_str().unwrap().to_owned();
    let mut script = vec![];
    for (key, value, ..) in KEYS {
        let ops = json!([{"op": "style", "id": "x", "style": { key: value }}]);
        script.push(tool("page__change", json!({"page_id": id, "ops": ops})));
    }
    script.push(Ok(AiResponse {
        content: "done".into(),
        tool_calls: vec![],
        usage: None,
    }));
    t.ai.script.lock().unwrap().extend(script);
    let body = json!({"text": "make the first block wider and keep it in view"});
    let (status, reply) = call(&t, "POST", "/v1/agent/chat", Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{reply}");

    let seen = t.ai.seen.lock().unwrap().clone();
    let offered = seen[0].tools.iter().find(|x| x.name == "page__change");
    let parameters = offered
        .expect("page.change is offered")
        .parameters
        .to_string();
    let told = &seen[0].messages[0].content;
    assert_eq!(
        told.contains("Leave them exactly as they are"),
        !WRITES_PLACE_KEYS,
        "{told}"
    );
    for (key, ..) in KEYS {
        assert_eq!(
            parameters.contains(&format!("\"{key}\":{{")),
            WRITES_PLACE_KEYS,
            "the assistant's tool and {key}"
        );
    }
    let answers: Vec<&String> = seen
        .last()
        .unwrap()
        .messages
        .iter()
        .filter(|m| m.role == Role::Tool)
        .map(|m| &m.content)
        .collect();
    assert_eq!(answers.len(), 3, "{answers:?}");
    for a in answers {
        assert_eq!(a.contains("style.not_yet"), !WRITES_PLACE_KEYS, "{a}");
    }
    let queued: Vec<String> = sqlx::query_scalar("SELECT id FROM changeset")
        .fetch_all(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(!queued.is_empty(), WRITES_PLACE_KEYS, "what was queued");
    assert_eq!(stored(&t, &id).await.1, 1);
    // What waits can be approved, and the page then holds the key.
    if let Some(changeset) = queued.first() {
        let uri = format!("/v1/changesets/{changeset}/approve");
        let (status, b) = call(&t, "POST", &uri, None).await;
        assert_eq!(status, StatusCode::OK, "{b}");
        assert!(!style_of_x(&stored(&t, &id).await.0).is_null());
    }
}

#[tokio::test]
async fn the_assistant_and_a_place_key() {
    the_assistant_tries(false).await;
}

#[tokio::test]
async fn the_assistant_and_a_place_key_in_a_durable_run() {
    the_assistant_tries(true).await;
}
