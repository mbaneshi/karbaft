//! Daftar backend (#85): masking safe by default, hidden columns never
//! leave the server, agents refused, the query box cannot write and is
//! audited without literals, edits through commands, export and reveal
//! audited, keyset paging, and the operator CLI backs up first.

use axum::{
    Router,
    body::Body,
    http::{Request, Response, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    config::Config,
    entity::Entity,
    module::{Capabilities, Module, ModuleBuilder},
};
use karb_server::app::{AppState, build_app_with};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tower::ServiceExt;

/// `secret` is not in `AUDIT_VALUES`: it must stay masked.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Note {
    title: String,
    secret: String,
    #[serde(default)]
    rank: Option<i64>,
}

impl Entity for Note {
    const TYPE: &'static str = "note";
    const LABEL: &'static str = "یادداشت";
    const LABEL_PLURAL: &'static str = "یادداشت‌ها";
    const TITLE_FIELD: &'static str = "title";
    const AUDIT_VALUES: &'static [&'static str] = &["title", "rank"];
}

/// The same kind of field, declared non-personal: visible.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Tag {
    label: String,
    color: String,
}

impl Entity for Tag {
    const TYPE: &'static str = "tag";
    const LABEL: &'static str = "برچسب";
    const LABEL_PLURAL: &'static str = "برچسب‌ها";
    const TITLE_FIELD: &'static str = "label";
    const AUDIT_VALUES: &'static [&'static str] = &["label", "color"];
}

struct Notes;

impl Module for Notes {
    fn manifest(&self) -> &'static str {
        r#"
id = "notes"
version = "0.1.0"
label = "یادداشت"
kernel = ">=0.1"
requires = []
provides = []
"#
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Note>();
        m.entity::<Tag>();
    }
}

async fn setup() -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let (app, state) = build_app_with(config, vec![Box::new(Notes)], Capabilities::default())
        .await
        .unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    (app, state, dir)
}

fn req(method: &str, uri: &str, cookie: Option<&str>, body: Option<Value>) -> Request<Body> {
    let mut b = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    match body {
        Some(v) => b
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string()))
            .unwrap(),
        None => b.body(Body::empty()).unwrap(),
    }
}

async fn text_of(res: Response<Body>) -> String {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

async fn login(app: &Router, user: &str) -> String {
    let res = app
        .clone()
        .oneshot(req(
            "POST",
            "/v1/auth/login",
            None,
            Some(json!({"username": user, "password": "pw-123456"})),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

/// Status, parsed body (Null if not JSON) and raw text.
async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: &str,
    body: Option<Value>,
) -> (StatusCode, Value, String) {
    let res = app
        .clone()
        .oneshot(req(method, uri, Some(cookie), body))
        .await
        .unwrap();
    let status = res.status();
    let text = text_of(res).await;
    (
        status,
        serde_json::from_str(&text).unwrap_or(Value::Null),
        text,
    )
}

async fn create_note(app: &Router, c: &str, title: &str, secret: &str, rank: i64) -> String {
    let (s, out, _) = call(
        app,
        "POST",
        "/v1/commands/note.create",
        c,
        Some(json!({"data": {"title": title, "secret": secret, "rank": rank}})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{out}");
    out["id"].as_str().unwrap().to_owned()
}

fn column<'a>(catalogue: &'a Value, table: &str, col: &str) -> &'a Value {
    catalogue["tables"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == table)
        .unwrap_or_else(|| panic!("no table {table}"))["columns"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == col)
        .unwrap_or_else(|| panic!("no column {table}.{col}"))
}

fn table<'a>(catalogue: &'a Value, name: &str) -> &'a Value {
    catalogue["tables"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == name)
        .unwrap()
}

async fn last_event(state: &AppState) -> (String, Option<String>, String) {
    sqlx::query_as("SELECT event, after, actor_kind FROM event_log ORDER BY seq DESC LIMIT 1")
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

async fn agent_cookie(app: &Router, state: &AppState) -> String {
    create_user(&state.pool, "bot", "pw-123456", "admin")
        .await
        .unwrap();
    sqlx::query("UPDATE users SET kind = 'agent' WHERE username = 'bot'")
        .execute(&state.pool)
        .await
        .unwrap();
    login(app, "bot").await
}

#[tokio::test]
async fn masking_is_safe_by_default() {
    let (app, _state, _d) = setup().await;
    let c = login(&app, "admin").await;
    let id = create_note(&app, &c, "سلام", "09121234567", 1).await;

    let (s, cat, _) = call(&app, "GET", "/v1/daftar/tables", &c, None).await;
    assert_eq!(s, StatusCode::OK);
    // A field not declared non-personal is masked; a declared one is visible.
    assert_eq!(column(&cat, "notes_note", "data.secret")["mask"], "masked");
    assert_eq!(column(&cat, "notes_note", "data.title")["mask"], "visible");
    assert_eq!(column(&cat, "notes_tag", "data.color")["mask"], "visible");
    assert_eq!(table(&cat, "notes_note")["class"], "entity");
    assert_eq!(table(&cat, "notes_note")["entity_type"], "note");
    assert_eq!(table(&cat, "notes_note")["editable"], true);
    // Ruling 1's static rules.
    assert_eq!(column(&cat, "users", "username")["mask"], "masked");
    assert_eq!(column(&cat, "users", "password_hash")["mask"], "hidden");
    assert_eq!(column(&cat, "sessions", "token_hash")["mask"], "hidden");
    assert_eq!(column(&cat, "event_log", "after")["mask"], "masked");
    assert_eq!(column(&cat, "event_log", "before")["mask"], "masked");
    assert_eq!(column(&cat, "outbox", "body")["mask"], "masked");
    assert_eq!(column(&cat, "revisions", "value")["mask"], "masked");
    assert_eq!(column(&cat, "event_log", "event")["mask"], "visible");
    assert_eq!(table(&cat, "settings")["editable"], false);
    assert_eq!(table(&cat, "settings")["owner_screen"], "/settings");

    let (s, page, text) = call(&app, "GET", "/v1/daftar/tables/notes_note/rows", &c, None).await;
    assert_eq!(s, StatusCode::OK, "{page}");
    let row = &page["rows"][0];
    assert_eq!(row["key"], id.as_str());
    assert_eq!(row["version"], 1);
    assert_eq!(
        row["cells"]["data.title"],
        json!({"state": "value", "value": "سلام"})
    );
    assert_eq!(row["cells"]["data.secret"], json!({"state": "masked"}));
    assert!(!text.contains("09121234567"), "masked value leaked: {text}");

    let (_, one, text) = call(
        &app,
        "GET",
        &format!("/v1/daftar/tables/notes_note/rows/{id}"),
        &c,
        None,
    )
    .await;
    assert_eq!(one["cells"]["data.secret"], json!({"state": "masked"}));
    assert!(!text.contains("09121234567"));

    // A masked column cannot be probed by filter, sort or search.
    let filters = urlencode(&json!([{"column": "data.secret", "op": "eq", "value": "0912"}]));
    let (s, body, _) = call(
        &app,
        "GET",
        &format!("/v1/daftar/tables/notes_note/rows?filters={filters}"),
        &c,
        None,
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    let (s, _, _) = call(
        &app,
        "GET",
        "/v1/daftar/tables/notes_note/rows?sort=data.secret",
        &c,
        None,
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (_, page, _) = call(
        &app,
        "GET",
        "/v1/daftar/tables/notes_note/rows?q=0912123",
        &c,
        None,
    )
    .await;
    assert_eq!(page["rows"], json!([]));

    // The users table: username masked, password hash never even listed.
    let (_, users, text) = call(&app, "GET", "/v1/daftar/tables/users/rows", &c, None).await;
    assert_eq!(
        users["rows"][0]["cells"]["username"],
        json!({"state": "masked"})
    );
    assert!(
        !users["columns"]
            .as_array()
            .unwrap()
            .contains(&json!("password_hash"))
    );
    assert!(!text.contains("admin"));
}

fn urlencode(v: &Value) -> String {
    url::form_urlencoded::byte_serialize(v.to_string().as_bytes()).collect()
}

#[tokio::test]
async fn hidden_columns_never_leave_the_server() {
    let (app, state, _d) = setup().await;
    let c = login(&app, "admin").await;
    let hash: String = sqlx::query_scalar("SELECT password_hash FROM users")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    let token: String = sqlx::query_scalar("SELECT token_hash FROM sessions")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    let user_id: String = sqlx::query_scalar("SELECT id FROM users")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    let mut seen = String::new();

    let (s, _, t) = call(
        &app,
        "GET",
        "/v1/daftar/tables/users/rows?columns=id,password_hash",
        &c,
        None,
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    seen += &t;
    let f = urlencode(&json!([{"column": "password_hash", "op": "not_null"}]));
    let (s, _, t) = call(
        &app,
        "GET",
        &format!("/v1/daftar/tables/users/rows?filters={f}"),
        &c,
        None,
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    seen += &t;
    for path in [
        "/v1/daftar/tables/users/rows".to_owned(),
        format!("/v1/daftar/tables/users/rows/{user_id}"),
        format!("/v1/daftar/tables/users/rows/{user_id}/history"),
        "/v1/daftar/tables/sessions/rows".to_owned(),
        "/v1/daftar/tables".to_owned(),
    ] {
        let (s, _, t) = call(&app, "GET", &path, &c, None).await;
        assert_eq!(s, StatusCode::OK, "{path}: {t}");
        seen += &t;
    }
    let (s, _, t) = call(
        &app,
        "POST",
        "/v1/daftar/reveal",
        &c,
        Some(json!({"table": "users", "key": user_id, "column": "password_hash"})),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    seen += &t;
    let (s, _, t) = call(
        &app,
        "POST",
        "/v1/daftar/export",
        &c,
        Some(json!({"table": "users"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert!(
        t.contains("username") && !t.contains("password_hash"),
        "{t}"
    );
    seen += &t;
    let (s, _, t) = call(
        &app,
        "POST",
        "/v1/daftar/export",
        &c,
        Some(json!({"table": "sessions"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    seen += &t;
    // The query box reads hidden columns as NULL, however they are reached.
    for sql in [
        "SELECT * FROM users",
        "SELECT password_hash FROM users",
        "WITH t(a, b, c, d, e, f, g) AS (SELECT * FROM users) SELECT c FROM t",
        "SELECT * FROM (SELECT * FROM sessions)",
        "SELECT substr(token_hash, 1, 8) AS x FROM sessions",
        "SELECT count(*) FROM users WHERE password_hash LIKE '$argon2%'",
    ] {
        let (s, out, t) = call(
            &app,
            "POST",
            "/v1/daftar/query",
            &c,
            Some(json!({"sql": sql})),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{sql}: {t}");
        if sql.starts_with("SELECT count") {
            assert_eq!(out["rows"][0][0], 0, "a hidden column can be probed");
        }
        seen += &t;
    }
    let (_, out, _) = call(
        &app,
        "POST",
        "/v1/daftar/query",
        &c,
        Some(json!({"sql": "SELECT username, password_hash FROM users"})),
    )
    .await;
    assert_eq!(out["rows"][0], json!(["admin", null]));
    assert!(!seen.contains(&hash), "a password hash left the server");
    assert!(!seen.contains(&token), "a token hash left the server");
}

#[tokio::test]
async fn query_box_reads_chat_link_secrets_as_null() {
    use karb_core::{bot_link, clock::SystemClock};
    let (app, state, _d) = setup().await;
    let c = login(&app, "admin").await;
    let sub: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'admin'")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    let used = bot_link::issue_code(&state.pool, &SystemClock, &sub, "site")
        .await
        .unwrap();
    let token = bot_link::redeem(&state.pool, &SystemClock, &used.code, "ext-ref-secret")
        .await
        .unwrap()
        .token;
    let live = bot_link::issue_code(&state.pool, &SystemClock, &sub, "site")
        .await
        .unwrap();
    for (sql, cols) in [
        ("SELECT code_hash, user_id FROM chat_link_code", 2),
        ("SELECT token_hash, external_ref, id FROM chat_link", 3),
    ] {
        let (s, out, t) = call(
            &app,
            "POST",
            "/v1/daftar/query",
            &c,
            Some(json!({"sql": sql})),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{sql}: {t}");
        for row in out["rows"].as_array().unwrap() {
            assert_eq!(row.as_array().unwrap().len(), cols);
            for v in &row.as_array().unwrap()[..cols - 1] {
                assert_eq!(*v, Value::Null, "{sql}: {t}");
            }
        }
        assert!(!out["rows"].as_array().unwrap().is_empty(), "{sql}");
        for secret in [live.code.as_str(), token.as_str(), "ext-ref-secret"] {
            assert!(!t.contains(secret), "{sql}: {t}");
        }
    }
}

#[tokio::test]
async fn agents_are_refused_even_with_every_permission() {
    let (app, state, _d) = setup().await;
    let c = login(&app, "admin").await;
    let id = create_note(&app, &c, "t", "s", 1).await;
    let bot = agent_cookie(&app, &state).await;
    let before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM event_log")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    for (path, body) in [
        (
            "/v1/daftar/reveal",
            json!({"table": "notes_note", "key": id, "column": "data.secret"}),
        ),
        ("/v1/daftar/export", json!({"table": "notes_note"})),
        ("/v1/daftar/query", json!({"sql": "SELECT 1"})),
    ] {
        let (s, out, t) = call(&app, "POST", path, &bot, Some(body)).await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{path}");
        assert_eq!(out["code"], "data.forbidden");
        assert!(!t.contains("\"s\""));
    }
    let after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM event_log")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(before, after, "a refused call wrote an event");
    // Not listed to agents: they are no commands at all.
    let (_, cmds, _) = call(&app, "GET", "/v1/commands", &bot, None).await;
    assert!(
        cmds.as_array()
            .unwrap()
            .iter()
            .all(|c| !c["name"].as_str().unwrap().starts_with("data."))
    );
    // Browsing stays masked for an agent.
    let (s, page, _) = call(&app, "GET", "/v1/daftar/tables/notes_note/rows", &bot, None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(
        page["rows"][0]["cells"]["data.secret"],
        json!({"state": "masked"})
    );
}

#[tokio::test]
async fn a_person_without_the_permission_is_refused() {
    let (app, state, _d) = setup().await;
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES ('r-viewer', 'viewer', '[\"note:read\"]')",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    create_user(&state.pool, "viewer", "pw-123456", "viewer")
        .await
        .unwrap();
    let v = login(&app, "viewer").await;
    let (s, _, _) = call(
        &app,
        "POST",
        "/v1/daftar/query",
        &v,
        Some(json!({"sql": "SELECT 1"})),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    // No `tag:read`: the tag table is not listed and not browsable.
    let (_, cat, _) = call(&app, "GET", "/v1/daftar/tables", &v, None).await;
    assert!(
        cat["tables"]
            .as_array()
            .unwrap()
            .iter()
            .all(|t| t["name"] != "notes_tag")
    );
    assert_eq!(table(&cat, "notes_note")["editable"], false);
    let (s, _, _) = call(&app, "GET", "/v1/daftar/tables/notes_tag/rows", &v, None).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn the_query_box_cannot_write() {
    let (app, state, _d) = setup().await;
    let c = login(&app, "admin").await;
    let dump = |pool: sqlx::SqlitePool| async move {
        let roles: Vec<(String, String)> = sqlx::query_as("SELECT id, name FROM roles ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
        let users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(&pool)
            .await
            .unwrap();
        (roles, users)
    };
    let before = dump(state.pool.clone()).await;
    for sql in [
        "INSERT INTO roles (id, name, perms) VALUES ('x', 'x', '[]')",
        "UPDATE roles SET name = 'x'",
        "DELETE FROM users",
        "ATTACH DATABASE 'other.db' AS other",
        "PRAGMA query_only = OFF",
        "PRAGMA user_version = 7",
        "SELECT 1; DELETE FROM users",
        "SELECT 1; SELECT 2",
        "DROP TABLE users",
        "CREATE TABLE t (x)",
        "VACUUM INTO 'copy.db'",
    ] {
        let (s, out, _) = call(
            &app,
            "POST",
            "/v1/daftar/query",
            &c,
            Some(json!({"sql": sql})),
        )
        .await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{sql}");
        assert_eq!(out["code"], "data.query_rejected", "{sql}");
    }
    // Shapes that pass the text check are stopped by the connection.
    for sql in [
        "WITH x AS (SELECT 1) INSERT INTO roles (id, name, perms) VALUES ('y', 'y', '[]')",
        "WITH x AS (SELECT 1) DELETE FROM users",
        "SELECT load_extension('evil')",
        "EXPLAIN DELETE FROM users",
    ] {
        let (s, out, _) = call(
            &app,
            "POST",
            "/v1/daftar/query",
            &c,
            Some(json!({"sql": sql})),
        )
        .await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{sql}: {out}");
        assert_eq!(out["code"], "data.query_failed", "{sql}");
    }
    assert_eq!(
        before,
        dump(state.pool.clone()).await,
        "the query box wrote"
    );

    // Reading works, including the catalogue's table-valued pragmas.
    let (s, out, _) = call(
        &app,
        "POST",
        "/v1/daftar/query",
        &c,
        Some(json!({"sql": "SELECT name FROM pragma_table_info('roles') ORDER BY cid"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{out}");
    assert_eq!(out["columns"], json!(["name"]));
    assert_eq!(out["rows"][0], json!(["id"]));
    let (s, out, _) = call(
        &app,
        "POST",
        "/v1/daftar/query",
        &c,
        Some(json!({"sql": "SELECT name FROM roles WHERE 0"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(out["columns"], json!(["name"]));
    assert_eq!(out["rows"], json!([]));
}

#[tokio::test]
async fn the_query_box_caps_rows_and_times_out() {
    let (app, _state, _d) = setup().await;
    let c = login(&app, "admin").await;
    let (s, out, _) = call(
        &app,
        "POST",
        "/v1/daftar/query",
        &c,
        Some(json!({"sql":
            "WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM n WHERE x < 5000) SELECT x FROM n"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(out["rows"].as_array().unwrap().len(), 1000);
    assert_eq!(out["truncated"], true);

    let started = std::time::Instant::now();
    let (s, out, _) = call(
        &app,
        "POST",
        "/v1/daftar/query",
        &c,
        Some(json!({"sql":
            "WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM n) SELECT count(*) FROM n"})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{out}");
    assert_eq!(out["code"], "data.query_timeout");
    assert!(started.elapsed() < std::time::Duration::from_secs(4));
}

#[tokio::test]
async fn query_events_hold_no_literals() {
    let (app, state, _d) = setup().await;
    let c = login(&app, "admin").await;
    let sql = "SELECT id FROM roles WHERE name = 'admin' AND 42 = 42 -- 09121234567";
    let (s, out, _) = call(
        &app,
        "POST",
        "/v1/daftar/query",
        &c,
        Some(json!({"sql": sql})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let seq = out["event_seq"].as_i64().unwrap();
    let (event, after, kind): (String, String, String) =
        sqlx::query_as("SELECT event, after, actor_kind FROM event_log WHERE seq = ?")
            .bind(seq)
            .fetch_one(&state.pool)
            .await
            .unwrap();
    assert_eq!(event, "data.queried");
    assert_eq!(kind, "human");
    let after: Value = serde_json::from_str(&after).unwrap();
    assert_eq!(
        after["sql"],
        "SELECT id FROM roles WHERE name = ? AND ? = ?"
    );
    assert_eq!(after["sha256"].as_str().unwrap().len(), 64);
    let text = after["sql"].to_string();
    for leaked in ["admin", "42", "0912", "00000000-0000-7000"] {
        assert!(!text.contains(leaked), "{leaked} in {text}");
    }
    let ok = karb_core::eventlog::verify(&state.pool).await.unwrap();
    assert_eq!(ok.first_bad_seq, None);
}

#[tokio::test]
async fn edits_go_through_the_commands() {
    let (app, state, _d) = setup().await;
    let c = login(&app, "admin").await;
    let id = create_note(&app, &c, "old", "s", 1).await;
    let (_, row, _) = call(
        &app,
        "GET",
        &format!("/v1/daftar/tables/notes_note/rows/{id}"),
        &c,
        None,
    )
    .await;
    let version = row["version"].as_i64().unwrap();
    let (s, out, _) = call(
        &app,
        "POST",
        "/v1/commands/note.update",
        &c,
        Some(json!({"id": id, "version": version,
                    "data": {"title": "new", "secret": "s2", "rank": 2}})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{out}");
    let (event, _, _) = last_event(&state).await;
    assert_eq!(event, "note.updated");
    let (_, row, _) = call(
        &app,
        "GET",
        &format!("/v1/daftar/tables/notes_note/rows/{id}"),
        &c,
        None,
    )
    .await;
    assert_eq!(row["version"], 2);
    assert_eq!(row["cells"]["data.title"]["value"], "new");

    // History: newest first, from the log, linked to events, still masked.
    let (s, h, text) = call(
        &app,
        "GET",
        &format!("/v1/daftar/tables/notes_note/rows/{id}/history"),
        &c,
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let items = h["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["event"], "updated");
    assert_eq!(items[0]["version"], 2);
    assert_eq!(items[1]["event"], "created");
    assert!(items[0]["event_seq"].as_i64().unwrap() > items[1]["event_seq"].as_i64().unwrap());
    assert_eq!(items[0]["cells"]["data.title"]["value"], "new");
    assert_eq!(items[1]["cells"]["data.title"]["value"], "old");
    assert_eq!(items[0]["cells"]["data.secret"], json!({"state": "masked"}));
    assert!(!text.contains("s2"));

    // Daftar has no write routes of its own.
    for method in ["POST", "PUT", "PATCH", "DELETE"] {
        let (s, _, _) = call(
            &app,
            method,
            &format!("/v1/daftar/tables/notes_note/rows/{id}"),
            &c,
            Some(json!({"cells": {"data.title": "raw"}})),
        )
        .await;
        assert_eq!(s, StatusCode::METHOD_NOT_ALLOWED, "{method}");
    }
}

#[tokio::test]
async fn settings_history_comes_from_revisions_and_stays_masked() {
    let (app, state, _d) = setup().await;
    let c = login(&app, "admin").await;
    for (version, name) in [(0, "کارگاه"), (1, "کارگاه دو")] {
        let (s, out, _) = call(
            &app,
            "POST",
            "/v1/commands/settings.update",
            &c,
            Some(json!({"group": "site", "version": version, "value": {
                "name": name, "tagline": "", "primary_color": "#16235A", "show_tagline": true
            }})),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{out}");
    }
    let revisions: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM revisions")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    let (_, h, text) = call(
        &app,
        "GET",
        "/v1/daftar/tables/settings/rows/site/history",
        &c,
        None,
    )
    .await;
    let items = h["items"].as_array().unwrap();
    assert!(revisions >= 2);
    assert_eq!(items.len() as i64, revisions);
    for i in items {
        assert_eq!(i["cells"]["value"], json!({"state": "masked"}));
        assert!(i["event_seq"].is_i64());
    }
    assert!(!text.contains("کارگاه"));
}

#[tokio::test]
async fn reveal_and_export_are_audited() {
    let (app, state, _d) = setup().await;
    let c = login(&app, "admin").await;
    let id = create_note(&app, &c, "a", "09121234567", 1).await;
    create_note(&app, &c, "b, \"quoted\"", "=cmd()", 2).await;

    let (s, out, _) = call(
        &app,
        "POST",
        "/v1/daftar/reveal",
        &c,
        Some(json!({"table": "notes_note", "key": id, "column": "data.secret"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{out}");
    assert_eq!(out["value"], "09121234567");
    let (event, after, _) = last_event(&state).await;
    assert_eq!(event, "data.revealed");
    let after: Value = serde_json::from_str(&after.unwrap()).unwrap();
    assert_eq!(
        after,
        json!({"table": "notes_note", "key": id, "column": "data.secret"})
    );

    let f = json!([{"column": "data.rank", "op": "gte", "value": 1}]);
    let res = app
        .clone()
        .oneshot(req(
            "POST",
            "/v1/daftar/export",
            Some(&c),
            Some(json!({"table": "notes_note", "filters": f,
                        "columns": ["id", "data.title", "data.secret"]})),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert!(
        res.headers()[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("text/csv")
    );
    let csv = text_of(res).await;
    let lines: Vec<&str> = csv.trim_start_matches('\u{feff}').split("\r\n").collect();
    assert_eq!(lines[0], "id,data.title,data.secret");
    assert!(
        csv.contains("09121234567"),
        "masked columns are unmasked in export"
    );
    assert!(csv.contains("\"b, \"\"quoted\"\"\""));
    assert!(csv.contains("'=cmd()"));
    let (event, after, _) = last_event(&state).await;
    assert_eq!(event, "data.exported");
    let after = after.unwrap();
    assert!(!after.contains("0912") && !after.contains("cmd"));
    let after: Value = serde_json::from_str(&after).unwrap();
    assert_eq!(after["rows"], 2);
    assert_eq!(after["table"], "notes_note");
    assert_eq!(
        after["filters"],
        json!([{"column": "data.rank", "op": "gte"}])
    );

    // Revealing a visible cell needs no event; a hidden one is refused.
    let (s, _, _) = call(
        &app,
        "POST",
        "/v1/daftar/reveal",
        &c,
        Some(json!({"table": "notes_note", "key": "nope", "column": "data.secret"})),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn keyset_paging_sort_filter_and_search() {
    let (app, _state, _d) = setup().await;
    let c = login(&app, "admin").await;
    for (t, r) in [("e", 5), ("a", 1), ("d", 4), ("b", 2), ("c", 3)] {
        create_note(&app, &c, t, "x", r).await;
    }
    // Five rows, two per page, by title descending.
    let mut titles = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let mut uri =
            "/v1/daftar/tables/notes_note/rows?limit=2&sort=data.title&desc=true".to_owned();
        if let Some(a) = &after {
            uri.push_str(&format!("&after={a}"));
        }
        let (s, page, _) = call(&app, "GET", &uri, &c, None).await;
        assert_eq!(s, StatusCode::OK, "{page}");
        for r in page["rows"].as_array().unwrap() {
            titles.push(
                r["cells"]["data.title"]["value"]
                    .as_str()
                    .unwrap()
                    .to_owned(),
            );
        }
        match page["next"].as_str() {
            Some(n) => after = Some(n.to_owned()),
            None => break,
        }
    }
    assert_eq!(titles, ["e", "d", "c", "b", "a"]);

    let f = urlencode(&json!([{"column": "data.rank", "op": "lt", "value": 3}]));
    let (_, page, _) = call(
        &app,
        "GET",
        &format!("/v1/daftar/tables/notes_note/rows?filters={f}&sort=data.rank&columns=data.rank"),
        &c,
        None,
    )
    .await;
    assert_eq!(page["columns"], json!(["data.rank"]));
    let ranks: Vec<i64> = page["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["cells"]["data.rank"]["value"].as_i64().unwrap())
        .collect();
    assert_eq!(ranks, [1, 2]);
    let bad = urlencode(&json!([{"column": "data.rank", "op": "lt", "value": "three"}]));
    let (s, _, _) = call(
        &app,
        "GET",
        &format!("/v1/daftar/tables/notes_note/rows?filters={bad}"),
        &c,
        None,
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    let (_, page, _) = call(
        &app,
        "GET",
        "/v1/daftar/tables/notes_note/rows?q=d",
        &c,
        None,
    )
    .await;
    assert_eq!(page["rows"].as_array().unwrap().len(), 1);

    // Composite keys (a WITHOUT ROWID table) and unknown tables.
    let (s, _, _) = call(
        &app,
        "GET",
        "/v1/daftar/tables/pageview_daily/rows",
        &c,
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (s, out, _) = call(&app, "GET", "/v1/daftar/tables/nope/rows", &c, None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(out["code"], "data.table_not_found");
}

#[tokio::test]
async fn unknown_tables_are_read_only_and_masked() {
    let (app, state, _d) = setup().await;
    let c = login(&app, "admin").await;
    sqlx::query("CREATE TABLE mystery (id INTEGER PRIMARY KEY, note TEXT)")
        .execute(&state.pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO mystery (note) VALUES ('private')")
        .execute(&state.pool)
        .await
        .unwrap();
    let (_, cat, _) = call(&app, "GET", "/v1/daftar/tables", &c, None).await;
    let t = table(&cat, "mystery");
    assert_eq!(t["class"], "personal");
    assert_eq!(t["editable"], false);
    assert!(
        t["columns"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["mask"] == "masked")
    );
    let (_, page, text) = call(&app, "GET", "/v1/daftar/tables/mystery/rows", &c, None).await;
    // The key is masked too, so rows are keyed by rowid.
    assert_eq!(page["rows"][0]["key"], "1");
    assert!(!text.contains("private"));
}

// ------------------------------------------------------------------ CLI

fn write_config(dir: &std::path::Path) -> std::path::PathBuf {
    let data = dir.join("data");
    let path = dir.join("site.toml");
    std::fs::write(
        &path,
        format!(
            "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n",
            data
        ),
    )
    .unwrap();
    path
}

#[tokio::test]
async fn cli_put_backs_up_first_and_records_the_event() {
    use assert_cmd::Command;
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path());
    let backups = dir.path().join("backups");
    Command::cargo_bin("karb")
        .unwrap()
        .args(["migrate", "--config"])
        .arg(&cfg)
        .assert()
        .success();
    let role_id = "00000000-0000-7000-8000-000000000001";
    let out = Command::cargo_bin("karb")
        .unwrap()
        .args(["data", "put", "--config"])
        .arg(&cfg)
        .args(["--table", "roles", "--key", role_id, "--set", "name=owner"])
        .arg("--backup-dir")
        .arg(&backups)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let backup = std::path::PathBuf::from(String::from_utf8(out).unwrap().trim());
    assert!(backup.starts_with(&backups) && backup.exists());

    let read = |file: std::path::PathBuf| async move {
        let pool = sqlx::SqlitePool::connect_with(
            sqlx::sqlite::SqliteConnectOptions::new()
                .filename(file)
                .read_only(true),
        )
        .await
        .unwrap();
        let name: String = sqlx::query_scalar("SELECT name FROM roles WHERE id = ?")
            .bind(role_id)
            .fetch_one(&pool)
            .await
            .unwrap();
        let last: (String, String) =
            sqlx::query_as("SELECT event, after FROM event_log ORDER BY seq DESC LIMIT 1")
                .fetch_one(&pool)
                .await
                .unwrap_or_default();
        let by: Option<String> =
            sqlx::query_scalar("SELECT actor FROM event_log ORDER BY seq DESC LIMIT 1")
                .fetch_optional(&pool)
                .await
                .unwrap()
                .flatten();
        (name, last, by)
    };
    // The backup holds the state before the write.
    let (old, ..) = read(backup).await;
    assert_eq!(old, "admin");
    let (new, (event, after), by) = read(dir.path().join("data").join("karb.db")).await;
    assert_eq!(by.as_deref(), Some("operator:cli"));
    assert_eq!(new, "owner");
    assert_eq!(event, "data.put");
    assert!(
        after.contains("\"name\"") && !after.contains("owner"),
        "{after}"
    );

    // A hidden column cannot be set, and nothing is written.
    Command::cargo_bin("karb")
        .unwrap()
        .args(["data", "put", "--config"])
        .arg(&cfg)
        .args(["--table", "users", "--key", "1", "--set", "password_hash=x"])
        .arg("--backup-dir")
        .arg(dir.path().join("backups2"))
        .assert()
        .failure();
}

#[tokio::test]
async fn the_price_list_needs_the_wallet_read_permission() {
    let (app, state, _d) = setup().await;
    let admin = login(&app, "admin").await;
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES ('r-pages', 'pages', '[\"page:read\"]')",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    let word = format!(
        "w{:x}",
        std::hash::BuildHasher::hash_one(&std::collections::hash_map::RandomState::new(), 0)
    );
    create_user(&state.pool, "pages", &word, "pages")
        .await
        .unwrap();
    let res = app
        .clone()
        .oneshot(req(
            "POST",
            "/v1/auth/login",
            None,
            Some(json!({"username": "pages", "password": word})),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let pages = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();

    for name in ["wallet_price_list", "ledger_entry"] {
        let rows = format!("/v1/daftar/tables/{name}/rows");
        let (s, _, _) = call(&app, "GET", &rows, &admin, None).await;
        assert_eq!(s, StatusCode::OK, "{name}");
        let (s, _, _) = call(&app, "GET", &rows, &pages, None).await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{name}");
        let (_, cat, _) = call(&app, "GET", "/v1/daftar/tables", &pages, None).await;
        assert!(
            cat["tables"]
                .as_array()
                .unwrap()
                .iter()
                .all(|t| t["name"] != name),
            "{name}"
        );
    }
}

/// The box answers only from what it shows.
#[tokio::test]
async fn the_box_answers_only_from_what_it_shows() {
    let (app, state, d) = setup().await;
    let c = login(&app, "admin").await;
    for s in [
        "INSERT INTO notify_link_codes (code, expires_at) VALUES ('123456', '2030-01-01')",
        "CREATE TABLE shut_rows (name TEXT)",
        "INSERT INTO shut_rows VALUES ('123456')",
        "CREATE TABLE shut_keyed (name TEXT PRIMARY KEY) WITHOUT ROWID",
        "INSERT INTO shut_keyed VALUES ('123456')",
        "CREATE VIEW open_codes AS SELECT code FROM notify_link_codes",
        "ANALYZE",
    ] {
        sqlx::query(s).execute(&state.pool).await.unwrap();
    }
    let token = c.split_once('=').unwrap().1;
    let actor = karb_core::auth::session_user(&state.pool, token)
        .await
        .unwrap()
        .unwrap();
    let ctx = karb_core::ctx::Ctx {
        lang: None,
        actor,
        clock: std::sync::Arc::new(karb_core::clock::SystemClock),
        ids: std::sync::Arc::new(karb_core::ids::UuidV7),
        cause: None,
    };
    let given = "WITH g(code, name) AS (VALUES('123456','123456'),('000000','000000')) ";
    let shut = ["shut_".to_owned()];
    let asks = [
        "SELECT g.code FROM g JOIN notify_link_codes USING(code)",
        "SELECT * FROM g NATURAL JOIN notify_link_codes",
        "SELECT g.code FROM g JOIN open_codes USING(code)",
        "SELECT g.name FROM g JOIN shut_rows USING(name)",
        "SELECT * FROM g NATURAL JOIN shut_rows",
        "SELECT g.name FROM g JOIN shut_keyed USING(name)",
        "SELECT g.code FROM g JOIN notify_link_codes \u{feff}USING(code)",
        "SELECT g.code, $a(') FROM g JOIN notify_link_codes USING(code) --'",
        "SELECT g.code FROM g, sqlite_stat4 WHERE instr(sample, CAST(g.code AS BLOB))",
        "SELECT CAST(sample AS TEXT) FROM sqlite_stat4",
        "select g.code from g join notify_link_codes using(code)",
        "select * from g natural join notify_link_codes",
        "SELECT g.code FROM g JOIN notify_link_codes U/**/SING(code)",
        "SELECT * FROM g NAT/**/URAL JOIN notify_link_codes",
        "SELECT * FROM g NATURAL/**/JOIN notify_link_codes",
        "SELECT g.code FROM g JOIN notify_link_codes/**/USING/**/(code)",
    ];
    for ask in asks {
        let q = format!("{given}{ask}");
        let out = karb_daftar::query::run(&state.pool, d.path(), &ctx, &q, &shut).await;
        if let Ok(r) = out {
            let all = json!(r.rows).to_string();
            assert!(!all.contains("123456"), "{ask}: {all}");
        }
    }
    let long = "WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i+1 FROM n WHERE i<999999), \
                g(code) AS (SELECT printf('%06d',i) FROM n) \
                SELECT g.code FROM g JOIN notify_link_codes USING(code)";
    let body = Some(json!({ "sql": long }));
    let (_, _, t) = call(&app, "POST", "/v1/daftar/query", &c, body).await;
    assert!(!t.contains("123456"), "{t}");
    let body = Some(json!({ "sql": "select 1 from users a join users b using(id)" }));
    let (s, out, t) = call(&app, "POST", "/v1/daftar/query", &c, body).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{t}");
    assert_eq!(out["code"], "data.query_join", "{t}");
    // The same words in a text or a quoted name are only text.
    let plain = "SELECT 'natural using $ ?' AS \"using\", 1 AS [natural], 2 AS `using`";
    let (s, _, t) = call(
        &app,
        "POST",
        "/v1/daftar/query",
        &c,
        Some(json!({ "sql": plain })),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{t}");
}

/// A message body is NULL in the query box, and masked as before elsewhere.
#[tokio::test]
async fn a_message_body_outside_the_query_box() {
    let (app, state, _d) = setup().await;
    let c = login(&app, "admin").await;
    sqlx::query(
        "INSERT INTO outbox (id, channel, recipient, body, status, attempts, next_at, created_at)
         VALUES ('m1', 'sms', '09121234567', 'the words', 'pending', 0,
                 '2030-01-01T00:00:00Z', '2030-01-01T00:00:00Z')",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    for sql in [
        "SELECT body FROM outbox",
        "SELECT * FROM outbox",
        "SELECT id FROM outbox WHERE body LIKE 'the%'",
    ] {
        let body = Some(json!({ "sql": sql }));
        let (s, out, t) = call(&app, "POST", "/v1/daftar/query", &c, body).await;
        assert_eq!(s, StatusCode::OK, "{sql}: {t}");
        assert!(!t.contains("the words"), "{sql}: {t}");
        if sql.contains("WHERE") {
            assert_eq!(out["rows"], json!([]), "{t}");
        }
    }
    let (s, _, t) = call(&app, "GET", "/v1/daftar/tables/outbox/rows", &c, None).await;
    assert_eq!(s, StatusCode::OK, "{t}");
    assert!(!t.contains("the words"), "{t}");
    let body = Some(json!({"table": "outbox", "key": "m1", "column": "body"}));
    let (s, _, t) = call(&app, "POST", "/v1/daftar/reveal", &c, body).await;
    assert_eq!(s, StatusCode::OK, "{t}");
    assert!(t.contains("the words"), "{t}");
    let body = Some(json!({ "table": "outbox" }));
    let (s, _, t) = call(&app, "POST", "/v1/daftar/export", &c, body).await;
    assert_eq!(s, StatusCode::OK, "{t}");
    assert!(t.contains("body"), "{t}");
}

/// Status, content type and text of one call, its headers as given.
async fn answered(app: &Router, request: Request<Body>) -> (u16, String, String) {
    let res = app.clone().oneshot(request).await.unwrap();
    let status = res.status().as_u16();
    let kind = res.headers()[header::CONTENT_TYPE].to_str().unwrap();
    let kind = kind.to_owned();
    (status, kind, text_of(res).await)
}

/// The three calls that send a body.
const POSTS: [&str; 3] = ["/v1/daftar/reveal", "/v1/daftar/export", "/v1/daftar/query"];

fn post(uri: &str, cookie: &str, kind: Option<&str>, body: &str) -> Request<Body> {
    let mut b = Request::post(uri).header(header::COOKIE, cookie);
    if let Some(kind) = kind {
        b = b.header(header::CONTENT_TYPE, kind);
    }
    b.body(Body::from(body.to_owned())).unwrap()
}

/// A body that cannot be read, and who is asked first about it.
#[tokio::test]
async fn a_bad_body_is_answered_by_its_fault() {
    let (app, state, _d) = setup().await;
    let admin = login(&app, "admin").await;
    sqlx::query("INSERT INTO roles (id, name, perms) VALUES ('r-none', 'nobody', '[]')")
        .execute(&state.pool)
        .await
        .unwrap();
    create_user(&state.pool, "nobody", "pw-123456", "nobody")
        .await
        .unwrap();
    let nobody = login(&app, "nobody").await;
    let json_kind = Some("application/json");
    for uri in POSTS {
        let cases = [
            (None, "{}", 415, "request.media_type", "application/json"),
            (
                json_kind,
                "{",
                422,
                "validation.failed",
                "EOF while parsing",
            ),
            (json_kind, "{}", 422, "validation.failed", "missing field"),
        ];
        for (kind, body, status, code, detail) in cases {
            let got = answered(&app, post(uri, &admin, kind, body)).await;
            assert_eq!(got.0, status, "{uri} {body}: {}", got.2);
            assert_eq!(got.1, "application/problem+json", "{uri} {body}");
            assert!(got.2.contains(code), "{uri}: {}", got.2);
            assert!(got.2.contains(detail), "{uri}: {}", got.2);
        }
        // What was sent never comes back.
        for body in [
            r#""sent-word""#,
            r#"{"table":["sent-word"],"sql":["sent-word"]}"#,
        ] {
            let got = answered(&app, post(uri, &admin, json_kind, body)).await;
            assert_eq!(got.0, 422, "{uri} {body}: {}", got.2);
            assert!(!got.2.contains("sent-word"), "{uri}: {}", got.2);
        }
        // The right is asked before the body is read.
        let got = answered(&app, post(uri, &nobody, json_kind, "{")).await;
        assert_eq!(got.0, 403, "{uri}: {}", got.2);
        assert!(got.2.contains("auth.forbidden"), "{uri}: {}", got.2);
        let got = answered(&app, post(uri, "", json_kind, "{")).await;
        assert_eq!(got.0, 401, "{uri}: {}", got.2);
    }
}

/// What the rows' query says that it cannot. A key sent twice is refused by
/// the server, as on every address under `/v1/`.
#[tokio::test]
async fn a_bad_query_of_rows_is_answered_without_its_value() {
    let (app, _state, _d) = setup().await;
    let c = login(&app, "admin").await;
    create_note(&app, &c, "a", "s", 1).await;
    let rows = |q: &str| {
        let uri = format!("/v1/daftar/tables/notes_note/rows?{q}");
        req("GET", &uri, Some(&c), None)
    };
    let bad = [
        ("limit=abc", 400, "limit: invalid digit found in string"),
        (
            "desc=yes",
            400,
            "desc: provided string was not `true` or `false`",
        ),
        ("q=a&q=b", 422, "/q"),
        ("limit=1&limit=2", 422, "/limit"),
    ];
    for (q, status, why) in bad {
        let got = answered(&app, rows(q)).await;
        assert_eq!(got.0, status, "{q}: {}", got.2);
        assert_eq!(got.1, "application/problem+json", "{q}");
        assert!(got.2.contains(why), "{q}: {}", got.2);
        assert!(
            !got.2.contains("abc") && !got.2.contains("yes"),
            "{}",
            got.2
        );
    }
    // The right to the table is asked before the query is read.
    let uri = "/v1/daftar/tables/nothing/rows?limit=abc";
    let got = answered(&app, req("GET", uri, Some(&c), None)).await;
    assert_eq!(got.0, 404, "{}", got.2);
    // A key the query does not have is let be.
    assert_eq!(answered(&app, rows("nope=1")).await.0, 200);
}

/// The headers of the file.
#[tokio::test]
async fn the_export_is_a_file_nobody_keeps() {
    let (app, _state, _d) = setup().await;
    let c = login(&app, "admin").await;
    create_note(&app, &c, "a", "s", 1).await;
    let body = json!({"table": "notes_note"});
    let request = req("POST", "/v1/daftar/export", Some(&c), Some(body));
    let res = app.clone().oneshot(request).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let of = |name| res.headers()[name].to_str().unwrap().to_owned();
    assert_eq!(of(header::CONTENT_TYPE), "text/csv; charset=utf-8");
    let disposition = "attachment; filename=\"notes_note.csv\"; filename*=UTF-8''notes_note.csv";
    assert_eq!(of(header::CONTENT_DISPOSITION), disposition);
    assert_eq!(of(header::X_CONTENT_TYPE_OPTIONS), "nosniff");
    assert_eq!(of(header::CACHE_CONTROL), "no-store");
}

/// Another site's page may send none of the three, signed in or not.
#[tokio::test]
async fn another_sites_page_may_not_post() {
    let (app, _state, _d) = setup().await;
    let c = login(&app, "admin").await;
    for uri in POSTS {
        for (name, value) in [
            ("sec-fetch-site", "cross-site"),
            ("sec-fetch-site", "same-site"),
            ("origin", "https://other.example"),
        ] {
            let mut request = post(uri, &c, Some("application/json"), "{}");
            let headers = request.headers_mut();
            headers.insert(name, value.parse().unwrap());
            let got = answered(&app, request).await;
            assert_eq!(got.0, 403, "{uri} {value}: {}", got.2);
            assert!(got.2.contains("request.cross_origin"), "{}", got.2);
        }
    }
}

/// An agent is refused before its body is read, whatever it holds.
#[tokio::test]
async fn an_agent_with_every_right_and_a_bad_body_is_refused() {
    let (app, state, _d) = setup().await;
    let agent = agent_cookie(&app, &state).await;
    for uri in POSTS {
        let request = post(uri, &agent, Some("application/json"), "{");
        let got = answered(&app, request).await;
        assert_eq!(got.0, 403, "{uri}: {}", got.2);
        assert!(got.2.contains("data.forbidden"), "{uri}: {}", got.2);
    }
}

/// A refusal of the data page's own has the type the contract says.
#[tokio::test]
async fn a_refusal_of_its_own_says_its_type() {
    let (app, _state, _d) = setup().await;
    let admin = login(&app, "admin").await;
    let uri = "/v1/daftar/tables/nothing/rows";
    let got = answered(&app, req("GET", uri, Some(&admin), None)).await;
    assert_eq!(got.0, 404, "{}", got.2);
    let kind = "\"type\":\"/errors/data.table_not_found\"";
    assert!(got.2.contains(kind), "{}", got.2);
}
