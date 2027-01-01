//! What the two doors for keys answer, to the byte: MCP (`/v1/mcp`) and the
//! engine by code (`/v1/api`). Recorded on the code as it stands, before that
//! code moves; the recorded files are not written again afterwards.
//!
//! Each block is one answer: its status, the names of its headers, the values
//! of `content-type`, `www-authenticate` and `retry-after`, and its body. After
//! the answers stands what the calls left behind: proposals and the causes on
//! events. Ids and hashes are numbered in the order they are first seen; seconds
//! to wait and the build's version are replaced by a word.
#![cfg(all(feature = "mcp", feature = "shop", feature = "appointments"))]

use axum::{
    Router,
    body::Body,
    http::{Request, header, request::Builder},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config, proposal::content_hash};
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};
use std::{fmt::Write as _, time::Duration};
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
    admin: String,
    out: String,
    _dir: tempfile::TempDir,
}

/// A password made once per run, so no literal secret sits in the tests.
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

async fn login(app: &Router, username: &str) -> String {
    let body = json!({"username": username, "password": test_password()});
    let req = Request::post("/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
    cookie.split(';').next().unwrap().to_owned()
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    create_user(&state.pool, "admin", &test_password(), "admin")
        .await
        .unwrap();
    let admin = login(&app, "admin").await;
    T {
        app,
        state,
        admin,
        out: String::new(),
        _dir: dir,
    }
}

/// A dashboard call, for setting a site up: the body as JSON.
async fn command(t: &T, cookie: &str, name: &str, input: Value) -> Value {
    let req = Request::post(format!("/v1/commands/{name}"))
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(input.to_string()))
        .unwrap();
    let res = t.app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    assert!(status.is_success(), "{name}: {status} {body}");
    body
}

/// A new key's id and secret.
async fn key_of(t: &T, cookie: &str, input: Value) -> (String, String) {
    let made = command(t, cookie, "mcp.key.create", input).await;
    let text = |field: &str| made[field].as_str().unwrap().to_owned();
    (text("id"), text("key"))
}

const GRANTS: [&str; 4] = [
    "shop_product.find",
    "shop_product.create",
    "shop_product.update",
    "appointment.find_slots",
];

/// A key for programs.
async fn program(t: &T) -> (String, String) {
    key_of(t, &t.admin, json!({"label": "program", "api": GRANTS})).await
}

/// A key for an assistant, held to one record type.
async fn assistant(t: &T) -> (String, String) {
    let input = json!({"label": "assistant", "types": ["shop_product"]});
    key_of(t, &t.admin, input).await
}

/// A published product and a hidden one: their category and ids.
async fn stocked(t: &T) -> (String, String, String) {
    let data = json!({"data": {"name": "نوشیدنی", "slug": "drinks", "position": 1,
        "attributes": [], "published": true}});
    let category = command(t, &t.admin, "shop_category.create", data).await;
    let category = category["id"].as_str().unwrap().to_owned();
    let mut ids = Vec::new();
    for (slug, published) in [("tea", true), ("secret", false)] {
        let mut data = product(&category, slug);
        data["data"]["published"] = published.into();
        let made = command(t, &t.admin, "shop_product.create", data).await;
        ids.push(made["id"].as_str().unwrap().to_owned());
    }
    (category, ids[0].clone(), ids[1].clone())
}

fn product(category: &str, slug: &str) -> Value {
    json!({"data": {"name": slug, "slug": slug, "code": slug.to_uppercase(),
        "category": category, "price_rial": 1000, "in_stock": true, "photos": [],
        "description": "توضیح", "attributes": [], "published": true}})
}

// --- what is recorded

fn hex(b: &[u8]) -> bool {
    b.iter().all(u8::is_ascii_hexdigit)
}

/// `8-4-4-4-12` hex digits at the start of `b`.
fn uuid(b: &[u8]) -> bool {
    b.len() >= 36
        && [8, 13, 18, 23].iter().all(|&i| b[i] == b'-')
        && [&b[0..8], &b[9..13], &b[14..18], &b[19..23], &b[24..36]]
            .iter()
            .all(|part| hex(part))
}

fn plain(text: &str) -> String {
    let version = format!("\"version\":\"{}\"", env!("KARB_VERSION"));
    text.replace(&version, "\"version\":\"<version>\"")
}

/// Each id and each hash becomes its number in the order of first appearance,
/// so that one record stays one record through the whole file.
fn numbered(text: &str) -> String {
    let b = text.as_bytes();
    let mut ids: Vec<&[u8]> = Vec::new();
    let mut hashes: Vec<&[u8]> = Vec::new();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let (word, seen, len) = if b.len() - i >= 64 && hex(&b[i..i + 64]) {
            ("hash", &mut hashes, 64)
        } else if uuid(&b[i..]) {
            ("id", &mut ids, 36)
        } else {
            out.push(b[i]);
            i += 1;
            continue;
        };
        let value = &b[i..i + len];
        let n = seen.iter().position(|v| *v == value).unwrap_or_else(|| {
            seen.push(value);
            seen.len() - 1
        });
        out.extend_from_slice(format!("<{word} {}>", n + 1).as_bytes());
        i += len;
    }
    String::from_utf8(out).unwrap()
}

/// One request's answer, as it is recorded, and its body as JSON.
async fn answer(app: Router, req: Request<Body>) -> (String, Value) {
    let res = app.oneshot(req).await.unwrap();
    let mut out = format!("{}\n", res.status().as_u16());
    let mut names: Vec<&str> = res.headers().keys().map(|k| k.as_str()).collect();
    names.sort_unstable();
    let _ = writeln!(out, "headers: {}", names.join(" "));
    for name in ["content-type", "www-authenticate", "retry-after"] {
        if let Some(value) = res.headers().get(name) {
            let value = value.to_str().unwrap();
            // How long is left of a minute is the clock's.
            let value = match (name, value.parse::<u64>()) {
                ("retry-after", Ok(seconds)) => {
                    assert!((1..=60).contains(&seconds), "retry-after: {seconds}");
                    "<seconds>"
                }
                _ => value,
            };
            let _ = writeln!(out, "{name}: {value}");
        }
    }
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8(bytes.to_vec()).unwrap();
    let json = serde_json::from_str(&text).unwrap_or(Value::Null);
    let _ = writeln!(out, "{}", plain(&text));
    (out, json)
}

async fn record(t: &mut T, name: &str, req: Request<Body>) -> Value {
    let (seen, json) = answer(t.app.clone(), req).await;
    let _ = write!(t.out, "== {name}\n{seen}\n");
    json
}

fn bearer(method: &str, uri: &str, key: &str) -> Builder {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {key}"))
}

fn json_body(req: Builder, body: impl Into<String>) -> Request<Body> {
    req.header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.into()))
        .unwrap()
}

fn empty(req: Builder) -> Request<Body> {
    req.body(Body::empty()).unwrap()
}

/// One JSON-RPC message to the MCP door.
fn rpc(key: &str, message: &Value) -> Request<Body> {
    json_body(bearer("POST", "/v1/mcp", key), message.to_string())
}

fn request(method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})
}

fn tool(name: &str, arguments: Value) -> Value {
    request("tools/call", json!({"name": name, "arguments": arguments}))
}

/// One command over plain HTTP.
fn run(key: &str, name: &str, input: &Value, repeat: Option<&str>) -> Request<Body> {
    let mut req = bearer("POST", &format!("/v1/api/commands/{name}"), key);
    if let Some(r) = repeat {
        req = req.header("Idempotency-Key", r);
    }
    json_body(req, input.to_string())
}

/// An event's command, kind of actor, record type, name and cause.
type Caused = (Option<String>, Option<String>, String, String, String);

/// What the calls left behind and no answer shows.
async fn stored(t: &mut T) {
    // By the key that filed, then as filed: two calls at one moment have no
    // fixed order between them.
    let proposals: Vec<(String, String, String, String)> = sqlx::query_as(
        "SELECT origin, key, summary, provenance FROM proposal ORDER BY \
         (SELECT rowid FROM mcp_key WHERE id = substr(proposal.key, 1, 36)), rowid",
    )
    .fetch_all(&t.state.pool)
    .await
    .unwrap();
    let _ = writeln!(t.out, "== stored: proposals");
    for (origin, key, summary, provenance) in proposals {
        let _ = writeln!(t.out, "{origin} | {key} | {summary} | {provenance}");
    }
    let events: Vec<Caused> = sqlx::query_as(
        "SELECT command, actor_kind, entity_type, event, cause FROM event_log \
         WHERE cause IS NOT NULL ORDER BY \
         (SELECT rowid FROM mcp_key WHERE id = substr(event_log.cause, 5)), seq",
    )
    .fetch_all(&t.state.pool)
    .await
    .unwrap();
    let _ = writeln!(t.out, "== stored: events with a cause");
    for (command, kind, entity, event, cause) in events {
        let command = command.unwrap_or_default();
        let kind = kind.unwrap_or_default();
        let _ = writeln!(t.out, "{command} | {kind} | {entity} | {event} | {cause}");
    }
}

/// Compares with the recorded file; `RECORD_KEY_DOORS=1` writes it.
fn same(name: &str, out: &str) {
    let path = format!(
        "{}/tests/golden/key_doors_{name}.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    assert!(!out.contains("karb_mcp_"), "a key in what is recorded");
    let out = &numbered(out)[..];
    if std::env::var_os("RECORD_KEY_DOORS").is_some() {
        std::fs::write(&path, out).unwrap();
        return;
    }
    let held = std::fs::read_to_string(&path).unwrap();
    for (seen, want) in out.split("\n== ").zip(held.split("\n== ")) {
        assert_eq!(seen, want);
    }
    assert_eq!(out, held.as_str());
}

// --- the cases

/// Every route of the two doors, asked with `key` or with none.
async fn each_route(t: &mut T, what: &str, key: Option<&str>) {
    let auth = key.map(|k| (header::AUTHORIZATION, format!("Bearer {k}")));
    each_route_as(t, what, auth).await;
}

async fn each_route_as(t: &mut T, what: &str, who: Option<(header::HeaderName, String)>) {
    let ping = request("ping", json!({})).to_string();
    for (method, uri, body) in [
        ("POST", "/v1/mcp", Some(ping.as_str())),
        ("GET", "/v1/api/openapi.json", None),
        ("POST", "/v1/api/commands/shop_product.find", Some("{}")),
        ("GET", "/v1/api/proposals/none", None),
    ] {
        let mut req = Request::builder().method(method).uri(uri);
        if let Some((name, value)) = &who {
            req = req.header(name, value);
        }
        let req = match body {
            Some(b) => json_body(req, b),
            None => empty(req),
        };
        record(t, &format!("{what}: {method} {uri}"), req).await;
    }
}

#[tokio::test]
async fn who_is_refused_at_the_doors() {
    let mut t = setup().await;
    let (id, key) = program(&t).await;
    each_route(&mut t, "no key", None).await;
    each_route(&mut t, "a wrong key", Some("made-up")).await;
    let req = Request::post("/v1/mcp").header(header::AUTHORIZATION, "Basic made-up");
    record(&mut t, "another scheme", json_body(req, "{}")).await;
    let req = json_body(bearer("POST", "/v1/mcp", "made-up"), "not json");
    record(&mut t, "a wrong key and a bad body", req).await;
    for (uri, body) in [
        ("/v1/mcp", "{}"),
        ("/v1/api/commands/shop_product.find", "{}"),
    ] {
        let req = bearer("POST", uri, &key).header(header::ORIGIN, "https://other.example");
        let req = json_body(req.header(header::HOST, "here.example"), body);
        record(&mut t, &format!("from another origin: {uri}"), req).await;
    }
    let req = empty(bearer("GET", "/v1/mcp", &key));
    record(&mut t, "mcp asked by GET", req).await;
    let req = empty(bearer("GET", "/v1/api/commands/shop_product.find", &key));
    record(&mut t, "a command asked by GET", req).await;
    let off = json!({"module": "mcp", "enabled": false});
    command(&t, &t.admin, "modules.set_enabled", off).await;
    each_route(&mut t, "module off", Some(&key)).await;
    each_route(&mut t, "module off, no key", None).await;
    let on = json!({"module": "mcp", "enabled": true});
    command(&t, &t.admin, "modules.set_enabled", on).await;
    command(&t, &t.admin, "mcp.key.revoke", json!({ "id": id })).await;
    each_route(&mut t, "revoked", Some(&key)).await;
    let cookie = (header::COOKIE, t.admin.clone());
    each_route_as(&mut t, "an owner's session, no key", Some(cookie)).await;
    let (id, key) = program(&t).await;
    sqlx::query("UPDATE mcp_key SET expires_at = '2000-01-01T00:00:00.000Z' WHERE id = ?")
        .bind(&id)
        .execute(&t.state.pool)
        .await
        .unwrap();
    each_route(&mut t, "out of date", Some(&key)).await;
    let (_, key) = program(&t).await;
    sqlx::query("UPDATE users SET active = 0 WHERE username = 'admin'")
        .execute(&t.state.pool)
        .await
        .unwrap();
    each_route(&mut t, "its person deactivated", Some(&key)).await;
    same("refused", &t.out);
}

#[tokio::test]
async fn what_the_mcp_door_answers() {
    let mut t = setup().await;
    let (category, tea, secret) = stocked(&t).await;
    let (_, key) = assistant(&t).await;
    let large = format!("{{\"a\":\"{}\"}}", "a".repeat(3 * 1024 * 1024));
    let req = bearer("POST", "/v1/mcp", &key).header(header::CONTENT_TYPE, "text/plain");
    let req = req.body(Body::from("{}")).unwrap();
    record(&mut t, "a wrong media type", req).await;
    for (name, body) in [
        ("not JSON", "{".to_owned()),
        ("a batch", "[]".to_owned()),
        ("too large", large),
        ("no message", "{}".to_owned()),
    ] {
        let req = json_body(bearer("POST", "/v1/mcp", &key), body);
        record(&mut t, name, req).await;
    }
    let mut new = product(&category, "coffee");
    let mut update = json!({"id": tea, "version": 1, "data": {"price_rial": 2000}});
    for (name, message) in [
        (
            "a notification",
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        ),
        (
            "initialize",
            request("initialize", json!({"protocolVersion": "2025-03-26"})),
        ),
        (
            "initialize, unknown version",
            request("initialize", json!({"protocolVersion": "1"})),
        ),
        ("ping", request("ping", json!({}))),
        ("tools", request("tools/list", json!({}))),
        ("unknown method", request("resources/list", json!({}))),
        ("a read", tool("shop_product__find", json!({}))),
        (
            "asking for more than published",
            tool("shop_product__find", json!({"rows": "all"})),
        ),
        (
            "a hidden row",
            tool("shop_product__read", json!({"id": secret})),
        ),
        ("an unknown tool", tool("settings__update", json!({}))),
        ("no tool name", request("tools/call", json!({}))),
        (
            "arguments not an object",
            tool("shop_product__find", json!([1])),
        ),
        ("a change waits", tool("shop_product__create", new.clone())),
        (
            "the same change again",
            tool("shop_product__create", new.clone()),
        ),
        (
            "some fields of a row",
            tool("shop_product__update", update.clone()),
        ),
        (
            "a refused change",
            tool("shop_product__create", json!({"data": {}})),
        ),
    ] {
        record(&mut t, name, rpc(&key, &message)).await;
    }
    // A record type that another key is offered, called by this one.
    let input = json!({"label": "unlimited"});
    let (_, unlimited) = key_of(&t, &t.admin, input).await;
    let list = request("tools/list", json!({}));
    let (seen, _) = answer(t.app.clone(), rpc(&unlimited, &list)).await;
    assert!(seen.contains("\"faq_item__create\""), "{seen}");
    let message = tool("faq_item__create", json!({"data": {}}));
    record(&mut t, "a type the key is not given", rpc(&key, &message)).await;
    update["id"] = secret.clone().into();
    let message = tool("shop_product__update", update);
    record(&mut t, "a change of a hidden row", rpc(&key, &message)).await;
    let all = json!({"label": "all", "types": ["shop_product"], "unpublished": true});
    let (_, seer) = key_of(&t, &t.admin, all).await;
    record(
        &mut t,
        "tools, unpublished too",
        rpc(&seer, &request("tools/list", json!({}))),
    )
    .await;
    new["data"]["slug"] = "cocoa".into();
    record(
        &mut t,
        "a change by the other key",
        rpc(&seer, &tool("shop_product__create", new)),
    )
    .await;
    stored(&mut t).await;
    same("mcp", &t.out);
}

#[tokio::test]
async fn what_a_program_is_answered() {
    let mut t = setup().await;
    let (category, tea, secret) = stocked(&t).await;
    let (_, key) = program(&t).await;
    let doc = empty(bearer("GET", "/v1/api/openapi.json", &key));
    record(&mut t, "the description", doc).await;
    let all = json!({"label": "all", "api": GRANTS, "unpublished": true});
    let (_, seer) = key_of(&t, &t.admin, all).await;
    let doc = empty(bearer("GET", "/v1/api/openapi.json", &seer));
    record(&mut t, "the description, unpublished too", doc).await;

    for name in ["none.such", "settings.update", "faq_item.create"] {
        record(&mut t, name, run(&key, name, &json!({}), None)).await;
    }
    let find = "/v1/api/commands/shop_product.find";
    let large = format!("{{\"a\":\"{}\"}}", "a".repeat(3 * 1024 * 1024));
    let req = bearer("POST", find, &key).header(header::CONTENT_TYPE, "text/plain");
    record(
        &mut t,
        "a wrong media type",
        req.body(Body::from("{}")).unwrap(),
    )
    .await;
    for (name, body) in [
        ("not JSON", "{".to_owned()),
        ("not an object", "[]".to_owned()),
        ("too large", large),
    ] {
        record(&mut t, name, json_body(bearer("POST", find, &key), body)).await;
    }
    let req = json_body(bearer("POST", "/v1/api/commands/none.such", &key), "{");
    record(&mut t, "unknown name and bad body", req).await;

    record(
        &mut t,
        "a read",
        run(&key, "shop_product.find", &json!({}), None),
    )
    .await;
    let more = json!({"rows": "all"});
    record(
        &mut t,
        "more than published",
        run(&key, "shop_product.find", &more, None),
    )
    .await;
    let slots = json!({"service": "none", "provider": "any"});
    record(
        &mut t,
        "free times of nothing",
        run(&key, "appointment.find_slots", &slots, None),
    )
    .await;

    let coffee = product(&category, "coffee");
    let first = record(
        &mut t,
        "a change waits",
        run(&key, "shop_product.create", &coffee, Some("a")),
    )
    .await;
    record(
        &mut t,
        "repeated",
        run(&key, "shop_product.create", &coffee, Some("a")),
    )
    .await;
    let cocoa = product(&category, "cocoa");
    record(
        &mut t,
        "reused",
        run(&key, "shop_product.create", &cocoa, Some("a")),
    )
    .await;
    let long = "k".repeat(201);
    record(
        &mut t,
        "too long a repeat key",
        run(&key, "shop_product.create", &cocoa, Some(&long)),
    )
    .await;
    record(
        &mut t,
        "same words, no repeat key",
        run(&key, "shop_product.create", &coffee, None),
    )
    .await;
    let bad = json!({"data": {}});
    for name in ["refused", "refused again"] {
        record(
            &mut t,
            name,
            run(&key, "shop_product.create", &bad, Some("b")),
        )
        .await;
    }
    let part = json!({"id": tea, "version": 1, "data": {"price_rial": 2000}});
    record(
        &mut t,
        "some fields of a row",
        run(&key, "shop_product.update", &part, None),
    )
    .await;
    let stale = json!({"id": tea, "version": 9, "data": {"price_rial": 2000}});
    record(
        &mut t,
        "an old version",
        run(&key, "shop_product.update", &stale, None),
    )
    .await;
    let hidden = json!({"id": secret, "version": 1, "data": {"price_rial": 2000}});
    record(
        &mut t,
        "a hidden row",
        run(&key, "shop_product.update", &hidden, None),
    )
    .await;

    // A call that claimed its repeat key and has not answered, and one that
    // never will.
    let (key_id, waiting) = program(&t).await;
    for (repeat, ago, name) in [("c", 1, "in progress"), ("d", 120, "taken over")] {
        let at = chrono::Utc::now() - chrono::Duration::seconds(ago);
        sqlx::query(
            "INSERT INTO mcp_api_idempotency (key_id, idempotency_key, request_hash, created_at) \
             VALUES (?, ?, ?, ?)",
        )
        .bind(&key_id)
        .bind(repeat)
        .bind(content_hash("shop_product.create", &cocoa))
        .bind(at.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
        .execute(&t.state.pool)
        .await
        .unwrap();
        record(
            &mut t,
            name,
            run(&waiting, "shop_product.create", &cocoa, Some(repeat)),
        )
        .await;
    }

    // Where a call stands.
    let at = first["status_url"].as_str().unwrap().to_owned();
    let id = first["proposal_id"].as_str().unwrap().to_owned();
    record(&mut t, "state: waiting", empty(bearer("GET", &at, &key))).await;
    record(
        &mut t,
        "state: another key's",
        empty(bearer("GET", &at, &seer)),
    )
    .await;
    let none = "/v1/api/proposals/none";
    record(&mut t, "state: unknown", empty(bearer("GET", none, &key))).await;
    command(
        &t,
        &t.admin,
        "proposal.decide",
        json!({"id": id, "approve": true}),
    )
    .await;
    record(&mut t, "state: accepted", empty(bearer("GET", &at, &key))).await;
    record(
        &mut t,
        "repeated after it was accepted",
        run(&key, "shop_product.create", &coffee, Some("a")),
    )
    .await;
    for (slug, decide, name) in [
        ("one", Some(false), "state: refused"),
        ("two", None, "state: expired"),
    ] {
        let input = product(&category, slug);
        let (_, made) = answer(
            t.app.clone(),
            run(&key, "shop_product.create", &input, None),
        )
        .await;
        let id = made["proposal_id"].as_str().unwrap().to_owned();
        match decide {
            Some(approve) => {
                let input = json!({"id": id, "approve": approve});
                command(&t, &t.admin, "proposal.decide", input).await;
            }
            None => {
                sqlx::query(
                    "UPDATE proposal SET expires_at = '2000-01-01T00:00:00.000Z' WHERE id = ?",
                )
                .bind(&id)
                .execute(&t.state.pool)
                .await
                .unwrap();
            }
        }
        let at = made["status_url"].as_str().unwrap();
        record(&mut t, name, empty(bearer("GET", at, &key))).await;
    }
    stored(&mut t).await;
    same("programs", &t.out);
}

#[tokio::test]
async fn how_many_changes_may_wait() {
    let mut t = setup().await;
    let (category, _, _) = stocked(&t).await;
    let mut keys = Vec::new();
    for _ in 0..3 {
        keys.push(program(&t).await.1);
    }
    // Two keys of one person at the same moment, the same words and the same
    // repeat key: two changes.
    let tea = product(&category, "both");
    let (a, b) = tokio::join!(
        answer(
            t.app.clone(),
            run(&keys[0], "shop_product.create", &tea, Some("x"))
        ),
        answer(
            t.app.clone(),
            run(&keys[1], "shop_product.create", &tea, Some("x"))
        ),
    );
    let _ = write!(
        t.out,
        "== one of two at once\n{}\n== the other\n{}\n",
        a.0, b.0
    );
    assert_ne!(a.1["proposal_id"], b.1["proposal_id"]);
    // Ten of one key, then ten of another: then the door is full.
    for (k, key) in keys.iter().take(2).enumerate() {
        for n in 1..10 {
            let input = product(&category, &format!("p{k}-{n}"));
            let (seen, _) =
                answer(t.app.clone(), run(key, "shop_product.create", &input, None)).await;
            assert!(seen.starts_with("202"), "{seen}");
        }
        let input = product(&category, &format!("over{k}"));
        let req = run(key, "shop_product.create", &input, Some("over"));
        record(&mut t, "one key's share is full", req).await;
    }
    let input = product(&category, "third");
    record(
        &mut t,
        "the door is full",
        run(&keys[2], "shop_product.create", &input, None),
    )
    .await;
    record(
        &mut t,
        "one that waits already",
        run(&keys[0], "shop_product.create", &tea, None),
    )
    .await;
    // The MCP door counts its own.
    let (_, key) = assistant(&t).await;
    record(
        &mut t,
        "mcp still has room",
        rpc(&key, &tool("shop_product__create", input)),
    )
    .await;
    for n in 1..21 {
        let input = product(&category, &format!("m{n}"));
        let message = tool("shop_product__create", input);
        if n < 20 {
            answer(t.app.clone(), rpc(&key, &message)).await;
        } else {
            record(&mut t, "mcp is full", rpc(&key, &message)).await;
        }
    }
    stored(&mut t).await;
    same("waiting", &t.out);
}

/// The caller goes away while its change is being filed: the work goes on,
/// and both rows are there afterwards.
#[tokio::test]
async fn a_caller_that_hangs_up() {
    let mut t = setup().await;
    let (category, _, _) = stocked(&t).await;
    let (_, key) = program(&t).await;
    // The key's first use writes when it was used; after it, nothing before
    // the filing needs to write.
    let first = run(&key, "shop_product.find", &json!({}), None);
    answer(t.app.clone(), first).await;
    let mut held = t.state.pool.acquire().await.unwrap();
    sqlx::query("BEGIN IMMEDIATE")
        .execute(&mut *held)
        .await
        .unwrap();
    let coffee = product(&category, "coffee");
    let send = run(&key, "shop_product.create", &coffee, Some("h"));
    let call = t.app.clone().oneshot(send);
    let gone = tokio::time::timeout(Duration::from_millis(500), call).await;
    assert!(gone.is_err(), "answered while nothing could be written");
    sqlx::query("ROLLBACK").execute(&mut *held).await.unwrap();
    drop(held);
    let done = "SELECT COUNT(*) FROM mcp_api_idempotency i \
                JOIN mcp_api_request r ON r.proposal_id = i.proposal_id";
    let mut rows: i64 = 0;
    for _ in 0..100 {
        rows = sqlx::query_scalar(done)
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
        if rows == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(rows, 1, "the work stopped with its caller");
    let again = run(&key, "shop_product.create", &coffee, Some("h"));
    record(&mut t, "asked again", again).await;
    stored(&mut t).await;
    same("hang_up", &t.out);
}

/// Which of the two is answered first is not fixed, so this holds what every
/// order must give instead of recording it: one change waits, and neither
/// call is told of a second one.
#[tokio::test]
async fn one_key_twice_at_the_same_moment() {
    let t = setup().await;
    let (category, _, _) = stocked(&t).await;
    let (_, key) = program(&t).await;
    for (slug, repeat) in [("named", Some("x")), ("plain", None)] {
        let input = product(&category, slug);
        let send = || run(&key, "shop_product.create", &input, repeat);
        let (a, b) = tokio::join!(answer(t.app.clone(), send()), answer(t.app.clone(), send()),);
        let mut ids = Vec::new();
        for (seen, body) in [a, b] {
            if seen.starts_with("202") {
                ids.push(body["proposal_id"].as_str().unwrap().to_owned());
            } else {
                // Only a call that names its repeat can be told to wait.
                assert!(repeat.is_some() && seen.starts_with("409"), "{seen}");
                assert_eq!(body["code"], "api.in_progress");
            }
        }
        ids.dedup();
        assert_eq!(ids.len(), 1, "{slug}");
    }
    let waiting: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM proposal WHERE status = 'pending'")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(waiting, 2);
}

#[tokio::test]
async fn a_person_who_loses_a_right_between_two_calls() {
    let mut t = setup().await;
    let (category, _, _) = stocked(&t).await;
    let all = json!(["mcp:manage", "shop_product:read", "shop_product:write"]);
    sqlx::query("INSERT INTO roles (id, name, perms) VALUES ('r-maker', 'maker', ?)")
        .bind(all.to_string())
        .execute(&t.state.pool)
        .await
        .unwrap();
    create_user(&t.state.pool, "maker", &test_password(), "maker")
        .await
        .unwrap();
    let maker = login(&t.app, "maker").await;
    let api = json!({"label": "program", "api": ["shop_product.find", "shop_product.create"]});
    let (_, program) = key_of(&t, &maker, api).await;
    let input = json!({"label": "assistant", "types": ["shop_product"]});
    let (_, assistant) = key_of(&t, &maker, input).await;
    let list = request("tools/list", json!({}));
    let create = |slug: &str| product(&category, slug);
    record(&mut t, "tools before", rpc(&assistant, &list)).await;
    let made = record(
        &mut t,
        "a change before",
        run(&program, "shop_product.create", &create("one"), Some("a")),
    )
    .await;
    sqlx::query("UPDATE roles SET perms = ? WHERE id = 'r-maker'")
        .bind(json!(["mcp:manage", "shop_product:read"]).to_string())
        .execute(&t.state.pool)
        .await
        .unwrap();
    record(&mut t, "tools after", rpc(&assistant, &list)).await;
    let message = tool("shop_product__create", create("two"));
    record(
        &mut t,
        "a change after, by the assistant",
        rpc(&assistant, &message),
    )
    .await;
    record(
        &mut t,
        "a change after, by the program",
        run(&program, "shop_product.create", &create("three"), None),
    )
    .await;
    record(
        &mut t,
        "the earlier one repeated",
        run(&program, "shop_product.create", &create("one"), Some("a")),
    )
    .await;
    let at = made["status_url"].as_str().unwrap().to_owned();
    record(
        &mut t,
        "the earlier one's state",
        empty(bearer("GET", &at, &program)),
    )
    .await;
    let doc = empty(bearer("GET", "/v1/api/openapi.json", &program));
    record(&mut t, "the description after", doc).await;
    record(
        &mut t,
        "a read after",
        run(&program, "shop_product.find", &json!({}), None),
    )
    .await;
    stored(&mut t).await;
    same("lost_right", &t.out);
}

#[tokio::test]
async fn one_minute_of_one_key_at_both_doors() {
    let mut t = setup().await;
    let (_, key) = program(&t).await;
    // Real calls, the cheapest there is: 120 in a minute.
    for _ in 0..120 {
        let req = empty(bearer("GET", "/v1/api/proposals/none", &key));
        let (seen, _) = answer(t.app.clone(), req).await;
        assert!(seen.starts_with("404"), "{seen}");
    }
    each_route(&mut t, "over the limit", Some(&key)).await;
    let notice = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
    let name = "a notification, answered before the count";
    record(&mut t, name, rpc(&key, &notice)).await;
    let req = json_body(bearer("POST", "/v1/mcp", &key), "{");
    record(&mut t, "not JSON, answered before the count", req).await;
    same("limit", &t.out);
}

/// The two routes of the keys screen, signed-in people only. What they list
/// grows with the site's record types, so only who is let in is recorded.
#[tokio::test]
async fn who_the_keys_screen_answers() {
    let mut t = setup().await;
    sqlx::query("INSERT INTO roles (id, name, perms) VALUES ('r-reader', 'reader', ?)")
        .bind(json!(["shop_product:read"]).to_string())
        .execute(&t.state.pool)
        .await
        .unwrap();
    create_user(&t.state.pool, "reader", &test_password(), "reader")
        .await
        .unwrap();
    let reader = login(&t.app, "reader").await;
    let admin = t.admin.clone();
    let routes = ["/v1/mcp/types", "/v1/api/names"];
    for on in [true, false] {
        if !on {
            let off = json!({"module": "mcp", "enabled": false});
            command(&t, &admin, "modules.set_enabled", off).await;
        }
        for uri in routes {
            let req = empty(Request::get(uri));
            record(&mut t, &format!("on={on} no session: {uri}"), req).await;
            let req = empty(Request::get(uri).header(header::COOKIE, &reader));
            record(&mut t, &format!("on={on} without the right: {uri}"), req).await;
            let req = empty(Request::get(uri).header(header::COOKIE, &admin));
            if on {
                let (seen, _) = answer(t.app.clone(), req).await;
                let head: Vec<&str> = seen.lines().take(3).collect();
                let _ = write!(t.out, "== an owner: {uri}\n{}\n\n", head.join("\n"));
            } else {
                record(&mut t, &format!("off, an owner: {uri}"), req).await;
            }
        }
    }
    // A key is not made to read what it never could.
    command(
        &t,
        &admin,
        "modules.set_enabled",
        json!({"module": "mcp", "enabled": true}),
    )
    .await;
    let (_, key) = program(&t).await;
    for uri in routes {
        let req = empty(bearer("GET", uri, &key));
        record(&mut t, &format!("a key, no session: {uri}"), req).await;
    }
    let input = json!({"label": "x", "api": ["lead.find"]});
    let req = Request::post("/v1/commands/mcp.key.create").header(header::COOKIE, &admin);
    record(
        &mut t,
        "a key that could never read",
        json_body(req, input.to_string()),
    )
    .await;
    same("screen", &t.out);
}
