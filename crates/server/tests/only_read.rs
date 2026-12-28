//! The block style keys `span`, `span_rows` and `stay` are only read in this
//! release (`docs/architecture/STORED_SHAPES.md`): nothing adds or changes
//! one, so the release a site can go back to still reads all it holds. Data
//! that has one is drawn, kept when saved again and can lose it.
//!
//! Tried through the commands, the editor's API, a connected tool's schema, a
//! saved piece, a pack and the assistant (a scripted model). The switch is
//! `karb_core::site::node::WRITES_PLACE_KEYS`; turning it on fails this file.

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
    site::{SiteModule, all_blocks, node::refuse_unwritten},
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
async fn no_command_adds_one() {
    let t = setup().await;
    let made = run(&t, "page.create", json!({"data": page("a", Value::Null)}))
        .await
        .unwrap();
    let id = made["id"].as_str().unwrap().to_owned();
    for (key, value, ..) in KEYS {
        let style = json!({ key: value });
        let new = page("b", style.clone());
        refused(
            &format!("page.create {key}"),
            run(&t, "page.create", json!({"data": new})).await,
        );
        let edit = json!({"id": id, "version": 1, "data": page("a", style.clone())});
        refused(
            &format!("page.update {key}"),
            run(&t, "page.update", edit).await,
        );
        // The editor's save.
        let body = json!({"version": 1, "data": page("a", style.clone())});
        let (status, b) = call(&t, "PUT", &format!("/v1/entities/page/{id}"), Some(body)).await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "editor {key}: {b}"
        );
        assert!(b.to_string().contains("style.not_yet"), "editor {key}: {b}");
        for (what, op) in [
            ("style", json!({"op": "style", "id": "x", "style": style})),
            (
                "add",
                json!({"op": "add", "parent": "g", "after": null, "node": paragraph("z", style.clone())}),
            ),
        ] {
            let input = json!({"page_id": id, "version": 1, "ops": [op]});
            refused(
                &format!("page.change {what} {key}"),
                run(&t, "page.change", input).await,
            );
        }
        let add = json!({"page_id": id, "version": 1, "block": paragraph("z", style.clone())});
        refused(
            &format!("page.add_block {key}"),
            run(&t, "page.add_block", add).await,
        );
        let save = json!({"piece": piece("lib_a", style.clone()), "base_version": 0});
        refused(
            &format!("composition.save {key}"),
            run(&t, "composition.save", save).await,
        );
        let create = json!({"data": page("c", style)});
        refused(
            &format!("proposal dry run {key}"),
            t.state
                .commands
                .dry_run(&ctx(), "page.create", create)
                .await,
        );
    }
    assert_eq!(stored(&t, &id).await.1, 1);
    assert_eq!(count(&t, "site_page").await, 1);
    assert_eq!(count(&t, "site_composition").await, 0);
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
        refused(
            &format!("changing {key}"),
            run(&t, "page.change", input).await,
        );
        // Copied to another block: a new use.
        let input = json!({"page_id": id, "version": version, "ops": [
            {"op": "style", "id": "y", "style": { key: all[key] }}]});
        refused(
            &format!("copying {key}"),
            run(&t, "page.change", input).await,
        );
    }
    for (key, ..) in KEYS {
        let version = stored(&t, &id).await.1;
        let input = json!({"page_id": id, "version": version, "ops": [
            {"op": "style", "id": "x", "style": { key: null }}]});
        run(&t, "page.change", input).await.unwrap();
    }
    let data = stored(&t, &id).await.0;
    assert!(refuse_unwritten(&data, &[]).is_empty(), "{data}");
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
    refused("another piece", run(&t, "composition.save", save).await);
}

/// The kernel cuts the grid's description before its sentences on the place
/// keys. This is all it says today.
#[tokio::test]
async fn the_grid_says_exactly_this() {
    let _t = setup().await;
    let grid = all_blocks().into_iter().find(|b| b.type_ == "grid");
    assert_eq!(
        grid.expect("the grid").description,
        "A container: its blocks in equal columns (columns 1 to 6, may change by screen), or in two unequal columns from the tablet screen up (tracks start_wide or end_wide; not with columns). One column on phones unless columns says otherwise. flow (normal or reverse, may change by screen) puts its blocks in the reverse order on the screens named: one picture can stand above the words on a phone and beside them on a tablet."
    );
}

#[tokio::test]
async fn no_schema_and_no_editor_form_offers_one() {
    let t = setup().await;
    let (status, schema) = call(&t, "GET", "/v1/modules", None).await;
    assert_eq!(status, StatusCode::OK);
    let text = schema.to_string();
    assert!(text.contains("x-style-kept"), "no page schema served");
    assert!(
        !text.contains("\"place\":{"),
        "the editor is offered a place form"
    );
    let commands = t.state.commands.list().to_string();
    for (key, ..) in KEYS {
        assert!(
            !commands.contains(&format!("\"{key}\":{{")),
            "a command's input schema offers {key}"
        );
    }
}

#[test]
fn a_pack_cannot_add_one_and_no_shipped_content_holds_one() {
    let dir = tempfile::tempdir().unwrap();
    for (key, value, ..) in KEYS {
        let pack = json!({"id": "p", "pages": [page("a", json!({ key: value }))]});
        std::fs::write(dir.path().join("pack.json"), pack.to_string()).unwrap();
        let e = karb_server::pack::load(dir.path().to_str().unwrap())
            .err()
            .unwrap_or_else(|| panic!("a pack with {key} loads"));
        assert!(format!("{e:#}").contains("only read"), "{e:#}");
    }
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
            let found = refuse_unwritten(&v, &[]);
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
    assert!(told.contains("Leave them exactly as they are"), "{told}");
    for (key, ..) in KEYS {
        assert!(
            !parameters.contains(&format!("\"{key}\":{{")),
            "the assistant's tool offers {key}"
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
        assert!(a.contains("style.not_yet"), "{a}");
    }
    assert_eq!(count(&t, "changeset").await, 0, "a change was queued");
    assert_eq!(stored(&t, &id).await.1, 1);
}

#[tokio::test]
async fn the_assistant_cannot_add_one() {
    the_assistant_tries(false).await;
}

#[tokio::test]
async fn the_assistant_cannot_add_one_in_a_durable_run() {
    the_assistant_tries(true).await;
}

/// The look (shadow, sequence, connector, text fill, the new hover steps and
/// the badge) is only read in this release too.
#[tokio::test]
async fn no_command_adds_the_look_and_a_stored_one_stays() {
    let t = setup().await;
    let made = run(&t, "page.create", json!({"data": page("a", Value::Null)}))
        .await
        .unwrap();
    let id = made["id"].as_str().unwrap().to_owned();
    let child = paragraph("in", Value::Null);
    let heading = json!({"id": "n", "type": "heading", "props": {"text": "t", "level": 2}});
    let cases = [
        ("shadow", "box", json!({"shadow": "soft"})),
        ("sequence", "stack", json!({"sequence": "calm"})),
        ("connector", "stack", json!({"connector": "line"})),
        (
            "text_fill",
            "heading",
            json!({"size": "xl", "text_fill": "blend-1"}),
        ),
        ("grow", "paragraph", json!({"hover": "grow"})),
        ("underline", "paragraph", json!({"hover": "underline"})),
        ("bar", "paragraph", json!({"hover": "bar"})),
    ];
    for (name, type_, style) in cases {
        let mut node = match type_ {
            "heading" => heading.clone(),
            "paragraph" => paragraph("n", Value::Null),
            t => json!({"id": "n", "type": t, "props": {}, "children": [child.clone()]}),
        };
        node["style"] = style;
        let data = json!({"slug": name.replace('_', "-"), "title": "t", "published": true,
                          "doc": {"sections": [{"blocks": [node]}]}});
        refused(name, run(&t, "page.create", json!({"data": data})).await);
    }
    let badge = json!({"id": "n", "type": "badge", "props": {"text": "new"}});
    let input = json!({"page_id": id, "version": 1, "block": badge});
    refused("a badge", run(&t, "page.add_block", input).await);
    // The steps that were there before are written as always.
    let ops = json!([{"op": "style", "id": "x", "style": {"hover": "lift"}}]);
    let input = json!({"page_id": id, "version": 1, "ops": ops});
    run(&t, "page.change", input).await.unwrap();

    // As a build that wrote them left the row.
    sqlx::query("UPDATE site_page SET data = json_set(data, '$.doc.sections[0].blocks[0].children[0].style', json('{\"hover\":\"grow\"}'), '$.doc.sections[0].blocks[0].children[1]', json(?)) WHERE id = ?")
        .bind(badge.to_string())
        .bind(&id)
        .execute(&t.state.pool)
        .await
        .unwrap();
    visit(&t, "/a").await;
    let (data, version) = stored(&t, &id).await;
    let body = json!({"data": data, "version": version});
    let (status, b) = call(&t, "PUT", &format!("/v1/entities/page/{id}"), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{b}");
    let version = stored(&t, &id).await.1;
    let ops = json!([{"op": "style", "id": "x", "style": {"hover": null}},
                     {"op": "remove", "id": "n"}]);
    let input = json!({"page_id": id, "version": version, "ops": ops});
    run(&t, "page.change", input).await.unwrap();

    let commands = t.state.commands.list().to_string();
    for key in ["shadow", "sequence", "connector", "text_fill"] {
        assert!(
            !commands.contains(&format!("\"{key}\":{{")),
            "a command's input schema offers {key}"
        );
    }
    assert!(
        !commands.contains("\"underline\""),
        "a new hover step is offered"
    );
}

fn form(id: &str, fields: Value) -> Value {
    let mut b = json!({"id": id, "type": "form", "variant": "compact",
                       "props": {"target": "lead", "submit_label": "send"}});
    if !fields.is_null() {
        b["props"]["fields"] = fields;
    }
    b
}

/// The list of fields of a form is only read in this release: no door adds,
/// changes or copies one, no schema offers it, and a stored one stays and can
/// be taken away.
#[tokio::test]
async fn no_command_adds_a_forms_fields_and_a_stored_list_stays() {
    let t = setup().await;
    let bar = json!([{"field": "name", "width": "share"}, {"field": "phone", "width": "share"},
                     {"field": "submit", "width": "share"}]);
    let stack = json!([{"field": "name"}, {"field": "phone"}]);
    let with = |slug: &str, fields: &Value| {
        json!({"slug": slug, "title": "t", "published": true, "doc": {"sections": [
            {"blocks": [form("ask", fields.clone()), form("other", Value::Null)]}]}})
    };
    let made = run(&t, "page.create", json!({"data": with("a", &Value::Null)}))
        .await
        .unwrap();
    let id = made["id"].as_str().unwrap().to_owned();
    let uri = format!("/v1/entities/page/{id}");
    let change = |version: i64, op: Value| json!({"page_id": id, "version": version, "ops": [op]});

    let new = json!({"data": with("b", &bar)});
    refused("page.create", run(&t, "page.create", new.clone()).await);
    refused(
        "a proposal",
        t.state.commands.dry_run(&ctx(), "page.create", new).await,
    );
    let set = |id: &str, v: &Value| json!({"op": "set", "id": id, "props": {"fields": v}});
    refused(
        "set",
        run(&t, "page.change", change(1, set("ask", &bar))).await,
    );
    let add = json!({"page_id": id, "version": 1, "block": form("new", bar.clone())});
    refused("page.add_block", run(&t, "page.add_block", add).await);
    let body = json!({"version": 1, "data": with("a", &bar)});
    let (status, b) = call(&t, "PUT", &uri, Some(body)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{b}");
    assert!(b.to_string().contains("style.not_yet"), "{b}");
    let pack = json!({"id": "p", "pages": [with("c", &bar)]});
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("pack.json"), pack.to_string()).unwrap();
    let e = karb_server::pack::load(dir.path().to_str().unwrap())
        .map(|_| ())
        .expect_err("a pack with a list of fields loads");
    assert!(format!("{e:#}").contains("only read"), "{e:#}");

    // As a build that wrote them left the row.
    sqlx::query("UPDATE site_page SET data = json_set(data, '$.doc.sections[0].blocks[0].props.fields', json(?)) WHERE id = ?")
        .bind(bar.to_string())
        .bind(&id)
        .execute(&t.state.pool)
        .await
        .unwrap();
    let list = |data: &Value| data["doc"]["sections"][0]["blocks"][0]["props"]["fields"].clone();
    assert!(visit(&t, "/a").await.contains("lead-fields"), "not drawn");
    let (data, version) = stored(&t, &id).await;
    let (status, b) = call(
        &t,
        "PUT",
        &uri,
        Some(json!({"data": data, "version": version})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{b}");
    // Its other props are edited, and the list stays.
    let version = stored(&t, &id).await.1;
    let op = json!({"op": "set", "id": "ask", "props": {"submit_label": "go"}});
    run(&t, "page.change", change(version, op)).await.unwrap();
    let (data, version) = stored(&t, &id).await;
    assert_eq!(list(&data), bar, "{data}");
    refused(
        "changed",
        run(&t, "page.change", change(version, set("ask", &stack))).await,
    );
    refused(
        "copied",
        run(&t, "page.change", change(version, set("other", &bar))).await,
    );
    run(&t, "page.change", change(version, set("ask", &Value::Null)))
        .await
        .unwrap();
    assert!(list(&stored(&t, &id).await.0).is_null());
    assert!(!visit(&t, "/a").await.contains("lead-fields"));

    // Nobody is offered it.
    let commands = t.state.commands.list().to_string();
    let (_, modules) = call(&t, "GET", "/v1/modules", None).await;
    let modules = modules.to_string();
    for (what, text) in [("a command", &commands), ("the editor", &modules)] {
        assert!(!text.contains("هم‌ردیف با کناری"), "{what} offers it");
    }
    assert!(modules.contains(r#""kept_props":["fields"]"#));
}
