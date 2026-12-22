//! The MCP door (#459) through the real server: a key made by a person
//! lets an outside agent list tools, read what records let an agent read,
//! and file changes as proposals. Nothing is written before the owner
//! approves, and nothing outside what records opted in to is reachable.
#![cfg(all(feature = "mcp", feature = "shop"))]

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
async fn initialize_answers_with_a_version_and_what_the_door_offers() {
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
    assert_eq!(
        body["result"]["capabilities"],
        json!({"tools": {}, "resources": {}})
    );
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
        json!({"jsonrpc": "2.0", "id": 4, "method": "prompts/list"}),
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

/// The owner's description of the business, saved the way the dashboard
/// saves it.
async fn describe_business(t: &T) {
    let (status, body) = call(
        t,
        "POST",
        "/v1/commands/settings.update",
        Some(json!({"group": "brain", "version": 0, "value": {
            "name": "دندان‌پزشکی نمونه", "industry": "دندان‌پزشکی",
            "area": "شیراز", "hours": "شنبه تا چهارشنبه ۹ تا ۱۷",
            "tone": "", "audience": "",
            "services": [{"name": "جرم‌گیری", "price": "۸۰۰ هزار تومان"}],
            "faqs": [{"q": "پارکینگ دارید؟", "a": "بله"}],
        }})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

#[tokio::test]
async fn the_business_description_is_a_resource() {
    let t = setup().await;
    describe_business(&t).await;
    let (_, key) = new_key(&t).await;
    let (_, body) = mcp(
        &t,
        &key,
        json!({"jsonrpc": "2.0", "id": 1, "method": "resources/list"}),
    )
    .await;
    let list = body["result"]["resources"].as_array().unwrap();
    assert_eq!(list.len(), 1, "{body}");
    assert_eq!(list[0]["uri"], "karb://business/profile");
    assert_eq!(list[0]["mimeType"], "application/json");
    assert!(list[0]["name"].is_string() && list[0]["description"].is_string());

    let (_, body) = mcp(
        &t,
        &key,
        json!({"jsonrpc": "2.0", "id": 2, "method": "resources/read",
               "params": {"uri": "karb://business/profile"}}),
    )
    .await;
    let contents = body["result"]["contents"].as_array().unwrap();
    assert_eq!(contents.len(), 1, "{body}");
    assert_eq!(contents[0]["uri"], "karb://business/profile");
    assert_eq!(contents[0]["mimeType"], "application/json");
    let profile: Value = serde_json::from_str(contents[0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(profile["name"], "دندان‌پزشکی نمونه");
    assert_eq!(profile["hours"], "شنبه تا چهارشنبه ۹ تا ۱۷");
    assert_eq!(profile["services"][0]["name"], "جرم‌گیری");
    assert_eq!(profile["faqs"][0]["a"], "بله");
    // Empty fields are left out, not sent as blanks.
    assert!(profile.get("tone").is_none() && profile.get("audience").is_none());
    // Only the description: nothing else of the site's settings comes along.
    let keys: Vec<&str> = profile
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        ["area", "faqs", "hours", "industry", "name", "services"]
    );
}

#[tokio::test]
async fn no_other_address_can_be_read_as_a_resource() {
    let t = setup().await;
    describe_business(&t).await;
    let (_, key) = new_key(&t).await;
    for uri in [
        json!("karb://business/other"),
        json!("karb://settings/sms"),
        json!("file:///etc/passwd"),
        json!(""),
        Value::Null,
        json!(7),
    ] {
        let (_, body) = mcp(
            &t,
            &key,
            json!({"jsonrpc": "2.0", "id": 1, "method": "resources/read",
                   "params": {"uri": uri}}),
        )
        .await;
        assert!(body.get("result").is_none(), "{uri}: {body}");
        let code = body["error"]["code"].as_i64().unwrap();
        assert!(code == -32002 || code == -32602, "{uri}: {body}");
    }
    let (_, body) = mcp(
        &t,
        &key,
        json!({"jsonrpc": "2.0", "id": 2, "method": "resources/templates/list"}),
    )
    .await;
    assert_eq!(body["result"]["resourceTemplates"], json!([]));
}

#[tokio::test]
async fn a_site_with_no_description_still_answers() {
    let t = setup().await;
    let (_, key) = new_key(&t).await;
    let (_, body) = mcp(
        &t,
        &key,
        json!({"jsonrpc": "2.0", "id": 1, "method": "resources/read",
               "params": {"uri": "karb://business/profile"}}),
    )
    .await;
    assert_eq!(body["result"]["contents"][0]["text"], "{}");
}

#[tokio::test]
async fn a_limited_key_and_a_revoked_key_at_the_resources() {
    let t = setup().await;
    describe_business(&t).await;
    // A key limited to some record types still reads the description: it is
    // the business's public face, not one of its records.
    let (status, made) = call(
        &t,
        "POST",
        "/v1/commands/mcp.key.create",
        Some(json!({"label": "محدود", "types": ["faq_item"]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let key = made["key"].as_str().unwrap().to_owned();
    let read = json!({"jsonrpc": "2.0", "id": 1, "method": "resources/read",
                      "params": {"uri": "karb://business/profile"}});
    let (_, body) = mcp(&t, &key, read.clone()).await;
    assert!(body["result"]["contents"][0]["text"].is_string(), "{body}");
    let (status, _) = call(
        &t,
        "POST",
        "/v1/commands/mcp.key.revoke",
        Some(json!({"id": made["id"]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = mcp(&t, &key, read).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

/// The module is on at a new site, and on is not open: with no key made,
/// every method is refused the same way and nothing is listed or read.
#[tokio::test]
async fn a_site_with_no_key_gives_nothing_away() {
    let t = setup().await;
    assert!(t.state.modules.is_enabled("mcp"));
    describe_business(&t).await;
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
        ("resources/list", Value::Null),
        ("resources/templates/list", Value::Null),
        ("resources/read", json!({"uri": "karb://business/profile"})),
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
            for word in ["result", "tools", "resources", "jsonrpc", "دندان"] {
                assert!(!text.contains(word), "{method} {bearer:?}: {text}");
            }
        }
    }
}
