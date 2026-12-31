//! The MCP door (#459) through the real server: a key made by a person
//! lets an outside agent list tools, read what records let an agent read,
//! and file changes as proposals. Nothing is written before the owner
//! approves, and nothing outside what records opted in to is reachable.
#![cfg(all(feature = "mcp", feature = "shop"))]

/// What both doors for keys answer, to the byte. Run from here, so that the
/// legs that run this file run it.
#[path = "key_doors/same.rs"]
mod key_doors_same;

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config};
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
    admin: String,
    _dir: tempfile::TempDir,
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, Value) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// A dashboard call with a session cookie.
async fn call(t: &T, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::COOKIE, &t.admin);
    let req = match body {
        Some(b) => req
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    send(&t.app, req).await
}

/// One JSON-RPC message to the door with `key` as the bearer.
async fn mcp(t: &T, key: &str, body: Value) -> (StatusCode, Value) {
    let req = Request::post("/v1/mcp")
        .header(header::AUTHORIZATION, format!("Bearer {key}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    send(&t.app, req).await
}

async fn tool(t: &T, key: &str, name: &str, arguments: Value) -> Value {
    let (status, body) = mcp(
        t,
        key,
        json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call",
               "params": {"name": name, "arguments": arguments}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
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

async fn login(app: &Router, username: &str) -> String {
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": username, "password": test_password()}).to_string(),
                ))
                .unwrap(),
        )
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
        _dir: dir,
    }
}

async fn new_key(t: &T) -> (String, String) {
    let (status, body) = call(
        t,
        "POST",
        "/v1/commands/mcp.key.create",
        Some(json!({"label": "desktop assistant"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    (
        body["id"].as_str().unwrap().to_owned(),
        body["key"].as_str().unwrap().to_owned(),
    )
}

fn product(category: &str, name: &str, slug: &str) -> Value {
    json!({"data": {"name": name, "slug": slug, "code": slug.to_uppercase(),
        "category": category, "price_rial": 1000, "in_stock": true, "photos": [],
        "description": "توضیح", "attributes": [], "published": true}})
}

/// A category and one product in it; returns `(category, product)`.
async fn a_product(t: &T, name: &str) -> (String, String) {
    let (status, body) = call(
        t,
        "POST",
        "/v1/commands/shop_category.create",
        Some(
            json!({"data": {"name": "نوشیدنی", "slug": "drinks", "position": 1,
            "attributes": [], "published": true}}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let category = body["id"].as_str().unwrap().to_owned();
    let (status, body) = call(
        t,
        "POST",
        "/v1/commands/shop_product.create",
        Some(product(&category, name, "tea")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    (category, body["id"].as_str().unwrap().to_owned())
}

async fn products(t: &T) -> usize {
    let (status, body) = call(t, "GET", "/v1/entities/shop_product", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["items"].as_array().map_or(0, Vec::len)
}

#[tokio::test]
async fn no_key_a_wrong_key_and_a_session_cookie_are_all_refused() {
    let t = setup().await;
    let list = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"});
    for key in ["", "karb_mcp_nope", "nope"] {
        let (status, _) = mcp(&t, key, list.clone()).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{key:?}");
    }
    // A signed-in person's cookie is not a key.
    let (status, _) = call(&t, "POST", "/v1/mcp", Some(list)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn initialize_answers_with_a_version_and_tools_only() {
    let t = setup().await;
    let (_, key) = new_key(&t).await;
    let (status, body) = mcp(
        &t,
        &key,
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize",
               "params": {"protocolVersion": "2025-03-26", "capabilities": {},
                          "clientInfo": {"name": "test", "version": "0"}}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["id"], 1);
    assert_eq!(body["result"]["protocolVersion"], "2025-03-26");
    assert_eq!(body["result"]["capabilities"], json!({"tools": {}}));
    assert_eq!(body["result"]["serverInfo"]["name"], "karb");
    // An unknown version gets the newest one this door speaks.
    let (_, body) = mcp(
        &t,
        &key,
        json!({"jsonrpc": "2.0", "id": 2, "method": "initialize",
               "params": {"protocolVersion": "1999-01-01"}}),
    )
    .await;
    assert_eq!(body["result"]["protocolVersion"], "2025-06-18");
    // A notification gets no body.
    let (status, body) = mcp(
        &t,
        &key,
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(body, Value::Null);
    let (_, body) = mcp(
        &t,
        &key,
        json!({"jsonrpc": "2.0", "id": 3, "method": "ping"}),
    )
    .await;
    assert_eq!(body["result"], json!({}));
    let (_, body) = mcp(
        &t,
        &key,
        json!({"jsonrpc": "2.0", "id": 4, "method": "resources/list"}),
    )
    .await;
    assert_eq!(body["error"]["code"], -32601);
    let req = Request::post("/v1/mcp")
        .header(header::AUTHORIZATION, format!("Bearer {key}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("not json"))
        .unwrap();
    let (_, body) = send(&t.app, req).await;
    assert_eq!(body["error"]["code"], -32700);
}

#[tokio::test]
async fn the_tool_list_holds_only_what_records_opted_in_to() {
    let t = setup().await;
    let (_, key) = new_key(&t).await;
    let (status, body) = mcp(
        &t,
        &key,
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let tools = body["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    for expected in [
        "shop_product__read",
        "shop_product__find",
        "shop_product__create",
        "shop_product__update",
        "faq_item__create",
    ] {
        assert!(names.contains(&expected), "{expected} in {names:?}");
    }
    for name in &names {
        let verb = name.rsplit("__").next().unwrap();
        assert!(
            ["read", "find", "create", "update"].contains(&verb),
            "{name} is offered"
        );
        assert!(!name.starts_with("mcp"), "{name}");
    }
    for tool in tools {
        assert!(tool["description"].is_string());
        assert_eq!(tool["inputSchema"]["type"], "object", "{}", tool["name"]);
    }
}

#[tokio::test]
async fn a_read_runs_and_a_change_waits_for_the_owner() {
    let t = setup().await;
    let (key_id, key) = new_key(&t).await;
    let (category, id) = a_product(&t, "چای").await;

    let body = tool(&t, &key, "shop_product__read", json!({"id": id})).await;
    assert_eq!(body["result"]["isError"], false, "{body}");
    assert!(
        body["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("چای")
    );

    // A change: nothing is written, a proposal waits in the inbox.
    let input = product(&category, "قهوه", "coffee");
    let body = tool(&t, &key, "shop_product__create", input.clone()).await;
    assert_eq!(body["result"]["isError"], false, "{body}");
    assert_eq!(body["result"]["structuredContent"]["status"], "proposed");
    let proposal = body["result"]["structuredContent"]["proposal_id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(products(&t).await, 1);

    // The same request again files nothing new.
    let again = tool(&t, &key, "shop_product__create", input).await;
    assert_eq!(
        again["result"]["structuredContent"]["proposal_id"],
        proposal.as_str()
    );

    let (status, inbox) = call(&t, "GET", "/v1/inbox", None).await;
    assert_eq!(status, StatusCode::OK);
    let text = inbox.to_string();
    assert!(text.contains(&proposal), "{text}");
    assert!(
        text.contains("desktop assistant"),
        "the inbox says which key asked"
    );

    // The owner approves: now it is written, and the event names the key.
    let (status, body) = call(
        &t,
        "POST",
        "/v1/commands/proposal.decide",
        Some(json!({"id": proposal, "approve": true})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(products(&t).await, 2);
    // The log says which key the change came through.
    let causes: Vec<Option<String>> =
        sqlx::query_scalar("SELECT cause FROM event_log WHERE cause LIKE 'mcp:%'")
            .fetch_all(&t.state.pool)
            .await
            .unwrap();
    assert!(
        causes.contains(&Some(format!("mcp:{key_id}"))),
        "{causes:?}"
    );
}

#[tokio::test]
async fn nothing_outside_the_list_can_be_called() {
    let t = setup().await;
    let (key_id, key) = new_key(&t).await;
    let (_, id) = a_product(&t, "چای").await;
    for (name, arguments) in [
        ("mcp__key__create", json!({"label": "another"})),
        ("mcp__key__revoke", json!({"id": key_id})),
        ("shop_product__delete", json!({"id": id})),
        (
            "modules__set_enabled",
            json!({"module": "mcp", "enabled": false}),
        ),
        ("no_such__tool", json!({})),
    ] {
        let body = tool(&t, &key, name, arguments).await;
        assert_eq!(body["error"]["code"], -32602, "{name}: {body}");
    }
    let body = tool(&t, &key, "shop_product__read", json!([1])).await;
    assert_eq!(body["error"]["code"], -32602);
    assert_eq!(products(&t).await, 1);
    // A command that runs and fails is a tool result the model can read.
    let body = tool(&t, &key, "shop_product__read", json!({"id": "no-such-id"})).await;
    assert_eq!(body["result"]["isError"], true, "{body}");
}

#[tokio::test]
async fn a_revoked_key_and_a_switched_off_module_close_the_door() {
    let t = setup().await;
    let (key_id, key) = new_key(&t).await;
    let (_, other) = new_key(&t).await;
    let list = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"});
    let (status, body) = call(
        &t,
        "POST",
        "/v1/commands/mcp.key.revoke",
        Some(json!({"id": key_id})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, _) = mcp(&t, &key, list.clone()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = mcp(&t, &other, list.clone()).await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = call(
        &t,
        "POST",
        "/v1/commands/modules.set_enabled",
        Some(json!({"module": "mcp", "enabled": false})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, _) = mcp(&t, &other, list).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_key_holds_no_more_than_its_person() {
    let t = setup().await;
    // A person who may read products and nothing else.
    sqlx::query("INSERT INTO roles (id, name, perms) VALUES ('r-reader', 'reader', ?)")
        .bind(json!(["shop_product:read"]).to_string())
        .execute(&t.state.pool)
        .await
        .unwrap();
    create_user(&t.state.pool, "reader", &test_password(), "reader")
        .await
        .unwrap();
    let (_, key) = new_key(&t).await;
    let (category, id) = a_product(&t, "چای").await;
    // Hand the key to the reader: its tools follow the reader's permissions.
    sqlx::query("UPDATE mcp_key SET user_id = (SELECT id FROM users WHERE username = 'reader')")
        .execute(&t.state.pool)
        .await
        .unwrap();
    let (_, body) = mcp(
        &t,
        &key,
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}),
    )
    .await;
    let mut names: Vec<String> = body["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["shop_product__find", "shop_product__read"]);
    let body = tool(&t, &key, "shop_product__read", json!({"id": id})).await;
    assert_eq!(body["result"]["isError"], false, "{body}");
    let body = tool(
        &t,
        &key,
        "shop_product__create",
        product(&category, "قهوه", "coffee"),
    )
    .await;
    assert_eq!(body["error"]["code"], -32602, "{body}");
    let (_, inbox) = call(&t, "GET", "/v1/inbox", None).await;
    assert!(!inbox.to_string().contains("coffee"));
}

#[tokio::test]
async fn a_limited_key_reaches_only_its_record_types() {
    let t = setup().await;
    let (status, body) = call(
        &t,
        "POST",
        "/v1/commands/mcp.key.create",
        Some(json!({"label": "faq only", "types": ["faq_item"]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let key = body["key"].as_str().unwrap().to_owned();
    let (_, id) = a_product(&t, "چای").await;

    let (_, body) = mcp(
        &t,
        &key,
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}),
    )
    .await;
    let mut names: Vec<&str> = body["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    assert_eq!(names, ["faq_item__create", "faq_item__update"]);
    // Outside the limit a tool does not exist for this key.
    let body = tool(&t, &key, "shop_product__read", json!({"id": id})).await;
    assert_eq!(body["error"]["code"], -32602, "{body}");
}

#[tokio::test]
async fn the_keys_screen_learns_which_record_types_a_key_can_reach() {
    let t = setup().await;
    let (status, body) = call(&t, "GET", "/v1/mcp/types", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let items = body["items"].as_array().unwrap();
    let of = |type_: &str| {
        items
            .iter()
            .find(|i| i["type"] == type_)
            .unwrap_or_else(|| panic!("{type_} in {items:?}"))
    };
    assert_eq!(of("shop_product")["read"], true);
    assert_eq!(of("shop_product")["propose"], true);
    assert_eq!(of("faq_item")["read"], false);
    assert_eq!(of("faq_item")["propose"], true);
    assert!(
        of("faq_item")["label"]
            .as_str()
            .is_some_and(|l| !l.is_empty())
    );
    // A key is not a session: it can not ask.
    let (_, key) = new_key(&t).await;
    let req = Request::get("/v1/mcp/types")
        .header(header::AUTHORIZATION, format!("Bearer {key}"))
        .body(Body::empty())
        .unwrap();
    let (status, _) = send(&t.app, req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_key_opens_the_door_and_nothing_else() {
    let t = setup().await;
    let (_, key) = new_key(&t).await;
    // The chat route takes a chat link token, and the rest take a session.
    for (method, uri, body) in [
        (
            "POST",
            "/v1/bot/chat",
            Some(json!({"text": "سلام", "turn_ref": "r1"})),
        ),
        ("GET", "/v1/commands", None),
        ("POST", "/v1/commands/mcp.key.list", Some(json!({}))),
        (
            "POST",
            "/v1/commands/mcp.key.create",
            Some(json!({"label": "x"})),
        ),
        ("GET", "/v1/inbox", None),
        ("GET", "/v1/auth/me", None),
    ] {
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::AUTHORIZATION, format!("Bearer {key}"))
            .header(header::CONTENT_TYPE, "application/json");
        let req = match body {
            Some(b) => req.body(Body::from(b.to_string())),
            None => req.body(Body::empty()),
        }
        .unwrap();
        let (status, _) = send(&t.app, req).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri}");
    }
}

/// The module is on at a new site, and on is not open: with no key made,
/// every method is refused the same way and nothing is listed or read.
#[tokio::test]
async fn a_site_with_no_key_gives_nothing_away() {
    let t = setup().await;
    assert!(t.state.modules.is_enabled("mcp"));
    let none: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM mcp_key")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(none, 0);
    let methods = [
        ("initialize", json!({"protocolVersion": "2025-06-18"})),
        ("ping", Value::Null),
        ("tools/list", Value::Null),
        (
            "tools/call",
            json!({"name": "product__find", "arguments": {}}),
        ),
        ("no/such/method", Value::Null),
    ];
    let bearers = [
        None,
        Some("Bearer "),
        Some("Bearer karb_mcp_AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"),
        Some("Basic YWRtaW46YWRtaW4="),
    ];
    for (method, params) in &methods {
        for bearer in bearers {
            let mut req = Request::post("/v1/mcp").header(header::CONTENT_TYPE, "application/json");
            if let Some(b) = bearer {
                req = req.header(header::AUTHORIZATION, b);
            }
            let body = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
            let res = t
                .app
                .clone()
                .oneshot(req.body(Body::from(body.to_string())).unwrap())
                .await
                .unwrap();
            assert_eq!(
                res.status(),
                StatusCode::UNAUTHORIZED,
                "{method} {bearer:?}"
            );
            let bytes = res.into_body().collect().await.unwrap().to_bytes();
            let text = String::from_utf8_lossy(&bytes);
            for word in ["result", "tools", "jsonrpc"] {
                assert!(!text.contains(word), "{method} {bearer:?}: {text}");
            }
        }
    }
}

/// The names `shop_product__find` answers this key with.
async fn found(t: &T, key: &str) -> Vec<String> {
    let body = tool(t, key, "shop_product__find", json!({})).await;
    assert_eq!(body["result"]["isError"], false, "{body}");
    body["result"]["structuredContent"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["data"]["name"].as_str().unwrap().to_owned())
        .collect()
}

/// A published product `چای` and an unpublished one `قهوه`.
async fn one_of_each(t: &T) -> String {
    let (category, _) = a_product(t, "چای").await;
    let mut hidden = product(&category, "قهوه", "coffee");
    hidden["data"]["published"] = json!(false);
    let (status, body) = call(t, "POST", "/v1/commands/shop_product.create", Some(hidden)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["id"].as_str().unwrap().to_owned()
}

/// As on the shop's own pages: a published product is public only while its
/// category is published.
#[tokio::test]
async fn hiding_a_category_hides_its_products_from_a_key() {
    let t = setup().await;
    let (_, key) = new_key(&t).await;
    let (category, product) = a_product(&t, "چای").await;
    assert_eq!(found(&t, &key).await, ["چای"]);

    let hide = r#"UPDATE shop_shop_category
                  SET data = json_set(data, '$.published', json('false')) WHERE id = ?"#;
    let done = sqlx::query(hide)
        .bind(&category)
        .execute(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(done.rows_affected(), 1);

    assert!(found(&t, &key).await.is_empty());
    let body = tool(&t, &key, "shop_product__read", json!({"id": product})).await;
    assert_eq!(body["result"]["isError"], true, "{body}");
}

/// A key made with no choice about unpublished records, as every key made
/// before the choice existed.
#[tokio::test]
async fn a_key_sees_published_records_only_unless_its_maker_chose_more() {
    let t = setup().await;
    let (_, key) = new_key(&t).await;
    let hidden = one_of_each(&t).await;

    assert_eq!(found(&t, &key).await, ["چای"]);
    let body = tool(&t, &key, "shop_product__read", json!({"id": hidden})).await;
    assert_eq!(body["result"]["isError"], true, "{body}");
    // Asking for everything is refused, not quietly narrowed.
    let body = tool(&t, &key, "shop_product__find", json!({"rows": "all"})).await;
    assert_eq!(body["error"]["code"], -32602, "{body}");

    let (status, body) = call(
        &t,
        "POST",
        "/v1/commands/mcp.key.create",
        Some(json!({"label": "mine", "unpublished": true})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let open = body["key"].as_str().unwrap().to_owned();
    let mut names = found(&t, &open).await;
    names.sort();
    assert_eq!(names, ["قهوه", "چای"]);
    let (status, body) = call(&t, "POST", "/v1/commands/mcp.key.list", Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let choices: Vec<(&str, bool)> = body["keys"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| {
            (
                k["label"].as_str().unwrap(),
                k["unpublished"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(choices, [("mine", true), ("desktop assistant", false)]);
}

/// A record type that says nothing about visitors has nothing for such a key.
#[cfg(feature = "leads")]
#[tokio::test]
async fn a_key_gets_no_read_of_a_type_with_no_rule() {
    let t = setup().await;
    let (_, key) = new_key(&t).await;
    let (_, body) = mcp(
        &t,
        &key,
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}),
    )
    .await;
    let names: Vec<&str> = body["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"shop_product__find"), "{names:?}");
    assert!(!names.contains(&"lead__find"), "{names:?}");
    let body = tool(&t, &key, "lead__find", json!({})).await;
    assert_eq!(body["error"]["code"], -32602, "{body}");
}

#[tokio::test]
async fn an_update_sends_only_what_changes() {
    let t = setup().await;
    let (_, key) = new_key(&t).await;
    let (_, id) = a_product(&t, "چای").await;
    let change = json!({"id": id, "version": 1, "data": {"price_rial": 2000}});
    let body = tool(&t, &key, "shop_product__update", change).await;
    assert_eq!(body["result"]["isError"], false, "{body}");
    assert_eq!(
        body["result"]["structuredContent"]["kept"],
        json!(["attributes", "photos", "slug"])
    );
    let hidden = json!({"id": id, "version": 1, "data": {"slug": "x"}});
    let body = tool(&t, &key, "shop_product__update", hidden).await;
    assert_eq!(body["result"]["isError"], true, "{body}");
    assert!(body.to_string().contains("/data/slug"), "{body}");
}

/// A key already given out is still accepted: a fixed text in, its stored form
/// written out, the door's ordinary answer. All made up.
#[tokio::test]
async fn a_key_stored_today_is_accepted() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let owner = create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO mcp_key (id, user_id, label, token_hash, created_at, expires_at) VALUES
         ('k1', ?, 'old', 'b954c6b66a09fdd0c7fa5a18a22c6ebbe3196b3e6fb02cebdc2ef62b1c688d6e',
          '2026-01-01T00:00:00.000Z', '2999-01-01T00:00:00.000Z')",
    )
    .bind(&owner.sub)
    .execute(&state.pool)
    .await
    .unwrap();

    let list = Request::post("/v1/mcp")
        .header(header::AUTHORIZATION, "Bearer karb_mcp_made-up-key")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}).to_string(),
        ))
        .unwrap();
    let answer = app.oneshot(list).await.unwrap();
    assert_eq!(answer.status(), StatusCode::OK);
}

/// The mark a record type carries for the delivery check is the server's own:
/// neither door says it, over HTTP or to an agent.
#[tokio::test]
async fn no_note_of_ours_leaves_by_the_api_or_by_mcp() {
    let t = setup().await;
    let grants = json!(["shop_product.create", "shop_product.update"]);
    let made = json!({"label": "accounting", "api": grants});
    let (status, body) = call(&t, "POST", "/v1/commands/mcp.key.create", Some(made)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let bearer = format!("Bearer {}", body["key"].as_str().unwrap());
    let req = Request::get("/v1/api/openapi.json")
        .header(header::AUTHORIZATION, bearer)
        .body(Body::empty())
        .unwrap();
    let (status, doc) = send(&t.app, req).await;
    assert_eq!(status, StatusCode::OK, "{doc}");
    let (_, key) = new_key(&t).await;
    let list = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"});
    let (status, tools) = mcp(&t, &key, list).await;
    assert_eq!(status, StatusCode::OK, "{tools}");
    for said in [doc.to_string(), tools.to_string()] {
        assert!(said.contains("shop_product"), "{said}");
        assert!(!said.contains("x-sample-text"), "{said}");
    }
}

/// The door itself holds its caller to what it offers, whether or not the
/// caller asked first.
#[tokio::test]
async fn the_door_files_only_what_it_offers() {
    use karb_core::{
        agent_door::{Ask, Refused},
        auth::{Actor, ActorKind},
        ctx::Ctx,
        proposal::{Provenance, Submitted, Why},
    };
    let t = setup().await;
    let (category, _) = a_product(&t, "چای").await;
    let ctx = Ctx {
        lang: None,
        actor: Actor {
            sub: "owner".into(),
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind: ActorKind::Agent,
        },
        clock: t.state.clock.clone(),
        ids: t.state.ids.clone(),
        cause: None,
    };
    let limited = ["shop_category".to_owned()];
    let door = t.state.agent_door();
    let ask = async |command: &str, input: Value, types, published_only| {
        let why = Why {
            origin: "mcp",
            key: "k",
            summary: "s",
            provenance: Provenance::Untrusted,
        };
        let ask = Ask {
            command,
            input: &input,
            why,
            types,
            also: &[],
            published_only,
            share: None,
        };
        door.submit(&ctx, ask).await
    };
    for (command, types) in [
        ("settings.update", None),
        ("shop_product.find", Some(&limited[..])),
    ] {
        let said = ask(command, json!({}), types, false).await;
        assert!(matches!(said, Err(Refused::NotOffered)), "{command}");
    }
    // Anyone else would change at once what an agent only proposes.
    for kind in [ActorKind::Human, ActorKind::System, ActorKind::Visitor] {
        let mut not_an_agent = ctx.clone();
        not_an_agent.actor.kind = kind;
        let why = Why {
            origin: "mcp",
            key: "k",
            summary: "s",
            provenance: Provenance::Untrusted,
        };
        let ask = Ask {
            command: "shop_product.find",
            input: &json!({}),
            why,
            types: None,
            also: &[],
            published_only: true,
            share: None,
        };
        let said = door.submit(&not_an_agent, ask).await;
        assert!(matches!(said, Err(Refused::NotOffered)), "{kind:?}");
    }
    let said = ask("shop_product.find", json!({"rows": "all"}), None, true).await;
    assert!(matches!(said, Err(Refused::OthersAsked)));
    // Nothing said about rows: the door says it, and the draft stays unseen.
    let found = async |published_only| match ask(
        "shop_product.find",
        json!({}),
        None,
        published_only,
    )
    .await
    {
        Ok(Submitted::Ran(value)) => value["items"].as_array().unwrap().len(),
        _ => panic!("a read runs"),
    };
    assert_eq!((found(true).await, found(false).await), (1, 1));
    let mut draft = product(&category, "قهوه", "coffee");
    draft["data"]["published"] = false.into();
    let (status, body) = call(&t, "POST", "/v1/commands/shop_product.create", Some(draft)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!((found(true).await, found(false).await), (1, 2));
}

/// A key's last use is kept in its own table, beside the column that held it
/// before and is no longer written.
#[tokio::test]
async fn a_keys_last_use_is_noted_once_an_hour_and_the_old_time_still_shows() {
    let t = setup().await;
    let (id, token) = new_key(&t).await;
    let listed = async || {
        let uri = "/v1/commands/mcp.key.list";
        let (status, body) = call(&t, "POST", uri, Some(json!({}))).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        body["keys"][0]["last_used_at"].clone()
    };
    let noted = async || -> Option<String> {
        sqlx::query_scalar("SELECT at FROM mcp_key_used WHERE key_id = ?")
            .bind(&id)
            .fetch_optional(&t.state.pool)
            .await
            .unwrap()
    };
    let column = async || -> Option<String> {
        sqlx::query_scalar("SELECT last_used_at FROM mcp_key WHERE id = ?")
            .bind(&id)
            .fetch_one(&t.state.pool)
            .await
            .unwrap()
    };
    let before = "2020-01-01T00:00:00.000Z";
    sqlx::query("UPDATE mcp_key SET last_used_at = ? WHERE id = ?")
        .bind(before)
        .bind(&id)
        .execute(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(listed().await, before, "a key without a row");
    let mut doors = t.state.modules.addresses().into_iter();
    let (_, door) = doors.find(|(_, a)| a.path == "/v1/mcp").expect("the door");
    let now = t.state.clock.now();
    let used = async |after: i64| {
        let at = now + chrono::Duration::minutes(after);
        door.key(at, &token).await.unwrap().is_some()
    };
    assert!(used(0).await);
    let first = noted().await.expect("noted");
    assert!(used(10).await);
    assert_eq!(noted().await.as_ref(), Some(&first), "within the hour");
    assert!(used(61).await);
    let second = noted().await.expect("noted");
    assert!(second > first);
    assert_eq!(listed().await, second.as_str());
    assert_eq!(column().await.as_deref(), Some(before), "not written again");
    // A key that no longer works notes nothing, and keeps what it noted.
    let revoke = Some(json!({"id": id}));
    let (status, body) = call(&t, "POST", "/v1/commands/mcp.key.revoke", revoke).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(!used(200).await);
    assert_eq!(noted().await, Some(second));
}
