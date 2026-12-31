//! The engine by code: a key's plain HTTP calls. A key does only what was
//! chosen when it was made, a change waits for the owner, and a repeat with
//! the same `Idempotency-Key` is not a second call.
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

const GRANTS: [&str; 2] = ["shop_product.find", "shop_product.create"];

async fn make(t: &T, input: Value) -> (StatusCode, Value) {
    call(t, "POST", "/v1/commands/mcp.key.create", Some(input)).await
}

async fn key(t: &T, grants: &[&str]) -> (String, String) {
    let (status, body) = make(t, json!({"label": "accounting", "api": grants})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    (
        body["id"].as_str().unwrap().to_owned(),
        body["key"].as_str().unwrap().to_owned(),
    )
}

/// One call with `key` as the bearer.
async fn keyed(
    t: &T,
    key: &str,
    method: &str,
    uri: &str,
    body: Option<Value>,
    repeat: Option<&str>,
) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {key}"));
    if let Some(r) = repeat {
        req = req.header("Idempotency-Key", r);
    }
    let req = match body {
        Some(b) => req
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    send(&t.app, req).await
}

async fn command(t: &T, key: &str, name: &str, input: Value) -> (StatusCode, Value) {
    let uri = format!("/v1/api/commands/{name}");
    keyed(t, key, "POST", &uri, Some(input), None).await
}

async fn category(t: &T) -> String {
    let data = json!({"data": {"name": "نوشیدنی", "slug": "drinks", "position": 1,
        "attributes": [], "published": true}});
    let (status, body) = call(t, "POST", "/v1/commands/shop_category.create", Some(data)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["id"].as_str().unwrap().to_owned()
}

fn product(category: &str, slug: &str) -> Value {
    json!({"data": {"name": slug, "slug": slug, "code": slug.to_uppercase(),
        "category": category, "price_rial": 1000, "in_stock": true, "photos": [],
        "description": "توضیح", "attributes": [], "published": true}})
}

async fn products(t: &T) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM shop_shop_product")
        .fetch_one(&t.state.pool)
        .await
        .unwrap()
}

async fn waiting(t: &T) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM proposal WHERE status = 'pending'")
        .fetch_one(&t.state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_key_for_a_program_is_made_only_with_something_to_do() {
    let t = setup().await;
    for input in [
        json!({"label": "x", "api": []}),
        json!({"label": "x", "api": ["shop_product.find"], "types": ["shop_product"]}),
        json!({"label": "x", "api": ["everything"]}),
    ] {
        let (status, body) = make(&t, input).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    }
}

#[tokio::test]
async fn a_key_calls_only_what_was_chosen_for_it() {
    let t = setup().await;
    // Named or not, a command outside the reviewed list stays out.
    let (_, plain) = key(&t, &["shop_product.find", "settings.update"]).await;
    let (status, body) = command(&t, &plain, "shop_product.find", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    for name in [
        "shop_product.create",
        "settings.update",
        "mcp.key.create",
        "none.such",
    ] {
        let (status, body) = command(&t, &plain, name, json!({})).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{name}: {body}");
        assert_eq!(body["code"], "api.not_granted");
    }
    // The same key offers an assistant nothing.
    let list = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"});
    let (status, body) = keyed(&t, &plain, "POST", "/v1/mcp", Some(list), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["result"]["tools"], json!([]));
    // An assistant key calls nothing over plain HTTP.
    let (_, body) = make(&t, json!({"label": "desktop"})).await;
    let assistant = body["key"].as_str().unwrap().to_owned();
    let (status, _) = command(&t, &assistant, "shop_product.find", json!({})).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_change_waits_and_the_key_that_asked_reads_its_state() {
    let t = setup().await;
    let category = category(&t).await;
    let (_, mine) = key(&t, &GRANTS).await;
    let (_, other) = key(&t, &GRANTS).await;
    let (status, body) = command(&t, &mine, "shop_product.create", product(&category, "tea")).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    assert_eq!(products(&t).await, 0);
    let at = body["status_url"].as_str().unwrap().to_owned();
    let id = body["proposal_id"].as_str().unwrap().to_owned();
    let (status, body) = keyed(&t, &mine, "GET", &at, None, None).await;
    assert_eq!(
        (status, body["status"].as_str()),
        (StatusCode::OK, Some("waiting"))
    );
    let (status, _) = keyed(&t, &other, "GET", &at, None, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let decide = json!({"id": id, "approve": true});
    let (status, body) = call(&t, "POST", "/v1/commands/proposal.decide", Some(decide)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (_, body) = keyed(&t, &mine, "GET", &at, None, None).await;
    assert_eq!(body["status"], "accepted", "{body}");
    assert!(body["result_id"].is_string(), "{body}");
    // The id only: nothing of the record itself.
    assert_eq!(body.as_object().unwrap().len(), 4, "{body}");
    assert_eq!(products(&t).await, 1);
}

#[tokio::test]
async fn a_repeat_with_the_same_key_header_is_the_same_call() {
    let t = setup().await;
    let category = category(&t).await;
    let (_, k) = key(&t, &GRANTS).await;
    let uri = "/v1/api/commands/shop_product.create";
    let tea = product(&category, "tea");
    let first = keyed(&t, &k, "POST", uri, Some(tea.clone()), Some("order-1")).await;
    let again = keyed(&t, &k, "POST", uri, Some(tea), Some("order-1")).await;
    assert_eq!(first.0, StatusCode::ACCEPTED, "{}", first.1);
    assert_eq!(first, again);
    assert_eq!(waiting(&t).await, 1);
    let coffee = Some(product(&category, "coffee"));
    let (status, body) = keyed(&t, &k, "POST", uri, coffee, Some("order-1")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["code"], "api.idempotency_reused");
}

#[tokio::test]
async fn refusals_come_as_problems_and_a_revoked_or_switched_off_key_stops() {
    let t = setup().await;
    let (id, k) = key(&t, &GRANTS).await;
    let (status, body) = command(&t, &k, "shop_product.create", json!({"data": {}})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(
        body["code"].is_string() && body["errors"].is_object(),
        "{body}"
    );
    let (status, _) = command(&t, "karb_mcp_wrong", "shop_product.find", json!({})).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let off = json!({"module": "mcp", "enabled": false});
    let (status, body) = call(&t, "POST", "/v1/commands/modules.set_enabled", Some(off)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = command(&t, &k, "shop_product.find", json!({})).await;
    assert_eq!(
        (status, body["code"].as_str()),
        (StatusCode::NOT_FOUND, Some("module.disabled"))
    );
    let on = json!({"module": "mcp", "enabled": true});
    call(&t, "POST", "/v1/commands/modules.set_enabled", Some(on)).await;

    let revoke = json!({ "id": id });
    call(&t, "POST", "/v1/commands/mcp.key.revoke", Some(revoke)).await;
    let (status, _) = command(&t, &k, "shop_product.find", json!({})).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_key_is_held_to_its_minute() {
    let t = setup().await;
    let (id, k) = key(&t, &GRANTS).await;
    // 120 calls: 118 are only counted, as the door counts them. Made one by
    // one they take seconds, and on a busy machine more than their minute.
    for n in 0..120 {
        if (1..119).contains(&n) {
            let mut doors = t.state.modules.addresses().into_iter();
            let (_, door) = doors.find(|(_, a)| a.path == "/v1/mcp").expect("the door");
            let asks = [("mcp-calls", id.as_str())];
            assert!(door.limits().take(&asks, t.state.clock.now()).is_ok());
            continue;
        }
        let (status, _) = command(&t, &k, "shop_product.find", json!({})).await;
        assert_eq!(status, StatusCode::OK);
    }
    let req = Request::post("/v1/api/commands/shop_product.find")
        .header(header::AUTHORIZATION, format!("Bearer {k}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{}"))
        .unwrap();
    let res = t.app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(res.headers().contains_key(header::RETRY_AFTER));
}

#[tokio::test]
async fn the_description_holds_what_the_key_may_call_and_nothing_else() {
    let t = setup().await;
    let (_, k) = key(&t, &GRANTS).await;
    let (status, doc) = keyed(&t, &k, "GET", "/v1/api/openapi.json", None, None).await;
    assert_eq!(status, StatusCode::OK, "{doc}");
    assert_eq!(doc["openapi"], "3.1.0");
    assert_eq!(doc["info"]["version"], karb_server::api::keyed::API_VERSION);
    let mut paths: Vec<&String> = doc["paths"].as_object().unwrap().keys().collect();
    paths.sort();
    assert_eq!(
        paths,
        [
            "/v1/api/commands/shop_product.create",
            "/v1/api/commands/shop_product.find",
            "/v1/api/proposals/{id}",
        ]
    );
    // Every reference leads somewhere in the same document.
    fn refs(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::Object(m) => {
                if let Some(r) = m.get("$ref").and_then(Value::as_str) {
                    out.push(r.to_owned());
                }
                m.values().for_each(|v| refs(v, out));
            }
            Value::Array(a) => a.iter().for_each(|v| refs(v, out)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    refs(&doc, &mut found);
    for r in found {
        let pointer = r.strip_prefix('#').unwrap();
        assert!(doc.pointer(pointer).is_some(), "{r}");
    }
    // The keys screen's list is for people, not keys.
    let (status, _) = keyed(&t, &k, "GET", "/v1/api/names", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, body) = call(&t, "GET", "/v1/api/names", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(
        body["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["name"] == "shop_product.find")
    );
}

async fn rows(t: &T) -> Vec<(String, Option<String>)> {
    sqlx::query_as("SELECT idempotency_key, proposal_id FROM mcp_api_idempotency")
        .fetch_all(&t.state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn only_a_change_is_remembered_and_only_by_its_proposals_id() {
    let t = setup().await;
    let category = category(&t).await;
    let (_, k) = key(&t, &GRANTS).await;
    let find = "/v1/api/commands/shop_product.find";
    let (status, _) = keyed(&t, &k, "POST", find, Some(json!({})), Some("r")).await;
    assert_eq!(status, StatusCode::OK);
    let create = "/v1/api/commands/shop_product.create";
    let bad = Some(json!({"data": {}}));
    let (status, _) = keyed(&t, &k, "POST", create, bad, Some("bad")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(rows(&t).await.is_empty());
    let tea = Some(product(&category, "tea"));
    let (_, body) = keyed(&t, &k, "POST", create, tea, Some("good")).await;
    let id = body["proposal_id"].as_str().unwrap().to_owned();
    assert_eq!(rows(&t).await, [("good".to_owned(), Some(id))]);
}

/// Claims are compared and swept as text, so each keeps the one form every
/// table has: UTC to the millisecond, with a `Z`.
#[tokio::test]
async fn a_claims_time_is_stored_as_every_table_stores_one() {
    let t = setup().await;
    let category = category(&t).await;
    let (_, k) = key(&t, &GRANTS).await;
    let uri = "/v1/api/commands/shop_product.create";
    let tea = Some(product(&category, "tea"));
    let (status, body) = keyed(&t, &k, "POST", uri, tea, Some("order-1")).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    let at: String = sqlx::query_scalar("SELECT created_at FROM mcp_api_idempotency")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    let read = chrono::DateTime::parse_from_rfc3339(&at).unwrap();
    assert_eq!(at, karb_core::clock::to_db(read.to_utc()));
}

#[tokio::test]
async fn a_call_that_never_answered_holds_its_key_for_a_minute_only() {
    let t = setup().await;
    let category = category(&t).await;
    let (id, k) = key(&t, &GRANTS).await;
    let tea = product(&category, "tea");
    let hash = karb_core::proposal::content_hash("shop_product.create", &tea);
    let claimed = |at: String| {
        sqlx::query(
            "INSERT OR REPLACE INTO mcp_api_idempotency \
             (key_id, idempotency_key, request_hash, created_at) VALUES (?, 'x', ?, ?)",
        )
        .bind(id.clone())
        .bind(hash.clone())
        .bind(at)
        .execute(&t.state.pool)
    };
    let now = t.state.clock.now();
    let uri = "/v1/api/commands/shop_product.create";
    claimed(karb_core::clock::to_db(now)).await.unwrap();
    let (status, body) = keyed(&t, &k, "POST", uri, Some(tea.clone()), Some("x")).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    claimed(karb_core::clock::to_db(now - chrono::Duration::minutes(2)))
        .await
        .unwrap();
    let (status, body) = keyed(&t, &k, "POST", uri, Some(tea), Some("x")).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
}

#[tokio::test]
async fn an_ended_key_reads_no_state() {
    let t = setup().await;
    let category = category(&t).await;
    let mut ended = Vec::new();
    for how in ["revoked", "expired"] {
        let (id, k) = key(&t, &GRANTS).await;
        let tea = product(&category, how);
        let (status, body) = command(&t, &k, "shop_product.create", tea).await;
        assert_eq!(status, StatusCode::ACCEPTED, "{body}");
        let at = body["status_url"].as_str().unwrap().to_owned();
        if how == "revoked" {
            call(
                &t,
                "POST",
                "/v1/commands/mcp.key.revoke",
                Some(json!({ "id": id })),
            )
            .await;
        } else {
            sqlx::query("UPDATE mcp_key SET expires_at = '2000-01-01T00:00:00.000Z' WHERE id = ?")
                .bind(&id)
                .execute(&t.state.pool)
                .await
                .unwrap();
        }
        ended.push((k, at));
    }
    for (k, at) in ended {
        let (status, _) = keyed(&t, &k, "GET", &at, None, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn old_idempotency_keys_are_forgotten_by_time() {
    let t = setup().await;
    for (name, at) in [
        ("old", "2000-01-01T00:00:00.000Z"),
        ("new", "2999-01-01T00:00:00.000Z"),
    ] {
        sqlx::query(
            "INSERT INTO mcp_api_idempotency (key_id, idempotency_key, request_hash, created_at) \
             VALUES ('k', ?, '', ?)",
        )
        .bind(name)
        .bind(at)
        .execute(&t.state.pool)
        .await
        .unwrap();
    }
    let ctx = karb_core::ctx::Ctx {
        lang: None,
        actor: karb_core::auth::Actor::job(&["mcp:system"]),
        clock: t.state.clock.clone(),
        ids: t.state.ids.clone(),
        cause: None,
    };
    let out = t
        .state
        .commands
        .run(&ctx, "mcp.api.sweep", json!({}))
        .await
        .unwrap();
    assert_eq!(out["removed"], 1);
    assert_eq!(rows(&t).await, [("new".to_owned(), None)]);
}

#[tokio::test]
async fn one_key_never_fills_the_queue() {
    let t = setup().await;
    let category = category(&t).await;
    let (_, k) = key(&t, &GRANTS).await;
    let (_, other) = key(&t, &GRANTS).await;
    let name = "shop_product.create";
    for i in 0..10 {
        let (status, body) = command(&t, &k, name, product(&category, &format!("p{i}"))).await;
        assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    }
    let (status, body) = command(&t, &k, name, product(&category, "p10")).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
    assert_eq!(body["code"], "api.too_many_waiting");
    // A read is no part of what waits.
    let find = json!({"limit": 1});
    let (status, body) = command(&t, &k, "shop_product.find", find).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // The same change as one that waits is not another one.
    let (status, _) = command(&t, &k, name, product(&category, "p0")).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let (status, body) = command(&t, &other, name, product(&category, "q")).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
}

#[tokio::test]
async fn free_times_answer_a_key_as_they_answer_a_visitor() {
    let t = setup().await;
    let add = async |ty: &str, data: Value| {
        let ctx = karb_core::ctx::Ctx {
            lang: None,
            actor: karb_core::auth::Actor::job(&[
                "location:write",
                "service:write",
                "provider:write",
                "availability_rule:write",
                "provider_service:write",
            ]),
            clock: t.state.clock.clone(),
            ids: t.state.ids.clone(),
            cause: None,
        };
        let out = t
            .state
            .commands
            .run(&ctx, &format!("{ty}.create"), json!({ "data": data }))
            .await
            .unwrap();
        out["id"].as_str().unwrap().to_owned()
    };
    let location = add(
        "location",
        json!({"name": "کلینیک", "timezone": "Asia/Tehran"}),
    )
    .await;
    let service = add(
        "service",
        json!({"name": "ویزیت", "duration_min": 30, "location": location}),
    )
    .await;
    let provider = add(
        "provider",
        json!({"name": "دکتر نمونه", "location": location}),
    )
    .await;
    for day in ["sat", "sun", "mon", "tue", "wed", "thu", "fri"] {
        add(
            "availability_rule",
            json!({"provider": provider, "weekday": day, "start": "09:00", "end": "12:00"}),
        )
        .await;
    }
    add(
        "provider_service",
        json!({"provider": provider, "service": service}),
    )
    .await;
    let (_, k) = key(&t, &["appointment.find_slots"]).await;
    // Asking for the staff's view changes nothing for a key.
    let ask = json!({"service": service, "provider": "any", "staff": true});
    let (status, body) = command(&t, &k, "appointment.find_slots", ask).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(!body["days"].as_array().unwrap().is_empty(), "{body}");
    let ctx = karb_core::ctx::Ctx {
        lang: None,
        actor: karb_core::auth::Actor::visitor(vec!["appointment:visit".to_owned()]),
        clock: t.state.clock.clone(),
        ids: t.state.ids.clone(),
        cause: None,
    };
    let ask = json!({"service": service, "provider": "any"});
    let public = t
        .state
        .commands
        .run(&ctx, "appointment.find_slots", ask)
        .await
        .unwrap();
    assert_eq!(body, public);
}

const CHANGER: [&str; 2] = ["shop_product.create", "shop_product.update"];

/// A product in the shop, made by the owner: its id.
async fn stocked(t: &T) -> String {
    let category = category(t).await;
    let mut data = product(&category, "tea");
    data["data"]["attributes"] = json!([]);
    let (status, body) = call(t, "POST", "/v1/commands/shop_product.create", Some(data)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["id"].as_str().unwrap().to_owned()
}

async fn stored(t: &T, id: &str) -> Value {
    let def = t.state.modules.entity("shop_product").unwrap();
    t.state.entities.get(&def, id).await.unwrap().unwrap()
}

#[tokio::test]
async fn a_program_changes_one_price_and_never_sees_the_rest() {
    let t = setup().await;
    let id = stocked(&t).await;
    let before = stored(&t, &id).await;
    let (_, k) = key(&t, &CHANGER).await;
    let change = json!({"id": id, "version": 1, "data": {"price_rial": 2000}});
    let (status, body) = command(&t, &k, "shop_product.update", change).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    assert_eq!(body["kept"], json!(["attributes", "photos", "slug"]));
    assert!(!body.to_string().contains("tea"), "{body}");

    // The owner's inbox: only the price differs.
    let (_, inbox) = call(&t, "GET", "/v1/inbox", None).await;
    let preview = &inbox["items"][0]["detail"]["preview"];
    let (old, new) = (&preview["before"], &preview["after"]);
    let differs: Vec<&String> = new
        .as_object()
        .unwrap()
        .keys()
        .filter(|k| old[k.as_str()] != new[k.as_str()])
        .collect();
    assert_eq!(differs, ["price_rial"], "{preview}");

    let proposal = body["proposal_id"].as_str().unwrap();
    let approve = json!({"id": proposal, "approve": true});
    let (status, out) = call(&t, "POST", "/v1/commands/proposal.decide", Some(approve)).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    let after = stored(&t, &id).await;
    assert_eq!(after["data"]["price_rial"], 2000);
    for field in ["slug", "photos", "attributes", "name", "description"] {
        assert_eq!(after["data"][field], before["data"][field], "{field}");
    }
}

#[tokio::test]
async fn an_update_names_what_it_may_not_send_and_minds_the_version() {
    let t = setup().await;
    let id = stocked(&t).await;
    let (_, k) = key(&t, &CHANGER).await;
    let hidden = json!({"id": id, "version": 1, "data": {"slug": "coffee"}});
    let (status, body) = command(&t, &k, "shop_product.update", hidden).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(body["errors"]["/data/slug"].is_string(), "{body}");
    let stale = json!({"id": id, "version": 7, "data": {"price_rial": 2000}});
    let (status, body) = command(&t, &k, "shop_product.update", stale).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");

    // What is stored and no longer valid is not quoted back.
    let table = t
        .state
        .modules
        .entity("shop_product")
        .unwrap()
        .table
        .clone();
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE {table} SET data = json_set(data, '$.slug', 'Secret Slug!') WHERE id = ?"
    )))
    .bind(&id)
    .execute(&t.state.pool)
    .await
    .unwrap();
    let change = json!({"id": id, "version": 1, "data": {"price_rial": 2000}});
    let (status, body) = command(&t, &k, "shop_product.update", change).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(!body.to_string().contains("Secret"), "{body}");

    let (_, spec) = keyed(&t, &k, "GET", "/v1/api/openapi.json", None, None).await;
    let data = &spec["paths"]["/v1/api/commands/shop_product.update"]["post"]["requestBody"]["content"]
        ["application/json"]["schema"]["properties"]["data"];
    assert!(data["required"].is_null(), "{data}");
    assert!(data["properties"]["price_rial"].is_object(), "{data}");
    assert!(data["properties"]["slug"].is_null(), "{data}");
}

#[tokio::test]
async fn a_record_with_nothing_marked_is_changed_field_by_field() {
    let t = setup().await;
    let item = json!({"data": {"question": "ساعت کار؟", "answer": "۹ تا ۱۷",
        "position": 1, "published": true}});
    let (status, body) = call(&t, "POST", "/v1/commands/faq_item.create", Some(item)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (_, k) = key(&t, &["faq_item.update"]).await;
    let change = json!({"id": body["id"], "version": 1, "data": {"answer": "۹ تا ۱۸"}});
    let (status, out) = command(&t, &k, "faq_item.update", change).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{out}");
}

/// Both doors hold one rule: a key reads published records only, unless its
/// maker chose otherwise.
#[tokio::test]
async fn a_key_reads_published_records_unless_its_maker_chose_more() {
    let t = setup().await;
    let category = category(&t).await;
    let mut draft = product(&category, "draft");
    draft["data"]["published"] = json!(false);
    for data in [product(&category, "open"), draft] {
        let (status, body) = call(&t, "POST", "/v1/commands/shop_product.create", Some(data)).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    let grants = ["shop_product.find"];
    let (_, plain) = key(&t, &grants).await;
    let (status, body) = make(
        &t,
        json!({"label": "all", "api": grants, "unpublished": true}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let all = body["key"].as_str().unwrap().to_owned();
    for (k, sees_draft) in [(&plain, false), (&all, true)] {
        let (status, body) = command(&t, k, "shop_product.find", json!({})).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(body.to_string().contains("open"), "{body}");
        assert_eq!(body.to_string().contains("draft"), sees_draft, "{body}");
        let (status, doc) = keyed(&t, k, "GET", "/v1/api/openapi.json", None, None).await;
        assert_eq!(status, StatusCode::OK);
        let schema = &doc["paths"]["/v1/api/commands/shop_product.find"]["post"]["requestBody"]["content"]
            ["application/json"]["schema"];
        assert_eq!(
            schema["properties"].get("rows").is_some(),
            sees_draft,
            "{schema}"
        );
    }
    let (status, body) = command(&t, &plain, "shop_product.find", json!({"rows": "all"})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert_eq!(body["code"], "api.published_only");
}

/// One maker, one key for each door (a key is for one door only) made with the
/// same choice, and the same hidden product: the two doors answer the same.
#[tokio::test]
async fn both_doors_answer_the_same_about_a_hidden_product() {
    let t = setup().await;
    let category = category(&t).await;
    let mut ids = vec![];
    for (slug, published) in [("open", true), ("hidden", false)] {
        let mut data = product(&category, slug);
        data["data"]["published"] = json!(published);
        let (status, body) = call(&t, "POST", "/v1/commands/shop_product.create", Some(data)).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        ids.push(body["id"].as_str().unwrap().to_owned());
    }
    let grants = ["shop_product.find", "shop_product.read"];
    for unpublished in [false, true] {
        let mut keys = vec![];
        for mut input in [
            json!({"label": "program", "api": grants}),
            json!({"label": "desktop"}),
        ] {
            input["unpublished"] = json!(unpublished);
            let (status, body) = make(&t, input).await;
            assert_eq!(status, StatusCode::OK, "{body}");
            keys.push(body["key"].as_str().unwrap().to_owned());
        }
        let calls = [
            ("find", json!({})),
            ("read", json!({"id": ids[0]})),
            ("read", json!({"id": ids[1]})),
        ];
        for (i, (verb, input)) in calls.into_iter().enumerate() {
            let http = command(&t, &keys[0], &format!("shop_product.{verb}"), input.clone()).await;
            let params = json!({"name": format!("shop_product__{verb}"), "arguments": input});
            let rpc = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": params});
            let (status, mcp) = keyed(&t, &keys[1], "POST", "/v1/mcp", Some(rpc), None).await;
            assert_eq!(status, StatusCode::OK, "{mcp}");
            let refused = i == 2 && !unpublished;
            assert_eq!(mcp["result"]["isError"], refused, "{mcp}");
            if refused {
                assert_eq!(http.0, StatusCode::NOT_FOUND, "{}", http.1);
                let code = http.1["code"].as_str().unwrap();
                assert!(mcp["result"].to_string().contains(code), "{code}: {mcp}");
                assert!(!format!("{}{mcp}", http.1).contains("HIDDEN"), "{mcp}");
            } else {
                assert_eq!(http.0, StatusCode::OK, "{}", http.1);
                assert_eq!(mcp["result"]["structuredContent"], http.1);
                let shown = http.1.to_string().contains("HIDDEN");
                assert_eq!(shown, unpublished && i != 1, "{}", http.1);
            }
        }
    }
}

/// A change names only rows the key may see: for a key that reads published
/// records only, a hidden row answers as a missing one, at both doors.
#[tokio::test]
async fn a_change_names_only_rows_the_key_may_see() {
    let t = setup().await;
    let open = category(&t).await;
    let closed = json!({"data": {"name": "پنهان", "slug": "closed", "position": 2,
        "attributes": [], "published": false}});
    let (status, body) = call(
        &t,
        "POST",
        "/v1/commands/shop_category.create",
        Some(closed),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let closed = body["id"].as_str().unwrap().to_owned();
    // A product hidden by its own flag, one hidden through its category.
    let mut own = product(&open, "own");
    own["data"]["published"] = json!(false);
    let mut hidden = vec![];
    for data in [own, product(&closed, "parent"), product(&open, "shown")] {
        let (status, body) = call(&t, "POST", "/v1/commands/shop_product.create", Some(data)).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        hidden.push(body["id"].as_str().unwrap().to_owned());
    }
    let shown = hidden.pop().unwrap();
    let grants = ["shop_product.create", "shop_product.update"];
    let mut keys = vec![];
    for input in [
        json!({"label": "program", "api": grants}),
        json!({"label": "desktop"}),
    ] {
        let (status, body) = make(&t, input).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        keys.push(body["key"].as_str().unwrap().to_owned());
    }
    let missing = "11111111-2222-3333-4444-555555555555";
    let update =
        |id: &str, version: i64| json!({"id": id, "version": version, "data": {"price_rial": 5}});
    let in_category = |category: &str| product(category, "new");
    let answers = async |verb: &str, input: Value| {
        let http = command(&t, &keys[0], &format!("shop_product.{verb}"), input.clone()).await;
        let params = json!({"name": format!("shop_product__{verb}"), "arguments": input});
        let rpc = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": params});
        let (status, mcp) = keyed(&t, &keys[1], "POST", "/v1/mcp", Some(rpc), None).await;
        assert_eq!(status, StatusCode::OK, "{mcp}");
        (http, mcp)
    };
    for version in [1, 9] {
        let none = answers("update", update(missing, version)).await;
        assert_eq!(none.0.0, StatusCode::NOT_FOUND, "{:?}", none.0);
        assert_eq!(none.1["result"]["isError"], true, "{}", none.1);
        for id in &hidden {
            assert_eq!(answers("update", update(id, version)).await, none);
        }
    }
    // A hidden category is named no better than a missing one.
    let none = answers("create", in_category(missing)).await;
    let same = answers("create", in_category(&closed)).await;
    let text = |a: &((StatusCode, Value), Value), id: &str| {
        format!("{}{}{}", a.0.0, a.0.1, a.1).replace(id, "ID")
    };
    assert_eq!(text(&same, &closed), text(&none, missing));
    assert_ne!(none.0.0, StatusCode::ACCEPTED, "{:?}", none.0);
    assert_eq!(waiting(&t).await, 0);
    // A published row is changed as before.
    let ((status, body), mcp) = answers("update", update(&shown, 1)).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    assert_eq!(mcp["result"]["isError"], false, "{mcp}");
}

#[tokio::test]
async fn a_key_is_not_made_to_read_what_it_never_could() {
    let t = setup().await;
    let mut input = json!({"label": "x", "api": ["lead.find"]});
    let (status, body) = make(&t, input.clone()).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error_codes"]["/api"], "mcp.api_unpublished", "{body}");
    input["unpublished"] = json!(true);
    let (status, body) = make(&t, input).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

const CREATE: &str = "/v1/api/commands/shop_product.create";

/// The claims kept, and whose proposals the keys may ask after.
async fn kept(t: &T) -> (i64, i64) {
    let sql = "SELECT (SELECT COUNT(*) FROM mcp_api_idempotency), \
               (SELECT COUNT(*) FROM mcp_api_request)";
    sqlx::query_as(sql).fetch_one(&t.state.pool).await.unwrap()
}

#[tokio::test]
async fn the_same_call_sent_at_once_files_one_change() {
    let t = setup().await;
    let category = category(&t).await;
    let (_, k) = key(&t, &GRANTS).await;
    let tea = Some(product(&category, "tea"));
    let call = || keyed(&t, &k, "POST", CREATE, tea.clone(), Some("order-1"));
    let (a, b, c, d) = tokio::join!(call(), call(), call(), call());
    let mut ids = std::collections::BTreeSet::new();
    for (status, body) in [a, b, c, d] {
        if status == StatusCode::ACCEPTED {
            ids.insert(body["proposal_id"].as_str().unwrap().to_owned());
        } else {
            assert_eq!(status, StatusCode::CONFLICT, "{body}");
            assert_eq!(body["code"], "api.in_progress");
        }
    }
    assert_eq!(ids.len(), 1);
    assert_eq!(waiting(&t).await, 1);
    assert_eq!(kept(&t).await, (1, 1));
}

#[tokio::test]
async fn an_idempotency_key_is_one_access_keys_own() {
    let t = setup().await;
    let category = category(&t).await;
    let (_, first) = key(&t, &GRANTS).await;
    let (_, second) = key(&t, &GRANTS).await;
    let tea = Some(product(&category, "tea"));
    let a = keyed(&t, &first, "POST", CREATE, tea.clone(), Some("order-1")).await;
    let b = keyed(&t, &second, "POST", CREATE, tea, Some("order-1")).await;
    assert_eq!(a.0, StatusCode::ACCEPTED, "{}", a.1);
    assert_eq!(b.0, StatusCode::ACCEPTED, "{}", b.1);
    assert_ne!(a.1["proposal_id"], b.1["proposal_id"]);
    assert_eq!(kept(&t).await, (2, 2));
}

/// The program stops after the change was filed and before the claim was
/// finished: the claim is left without the proposal's id.
#[tokio::test]
async fn a_stop_between_claim_and_settle_files_nothing_twice() {
    let t = setup().await;
    let category = category(&t).await;
    let (_, k) = key(&t, &GRANTS).await;
    let tea = product(&category, "tea");
    let send = || keyed(&t, &k, "POST", CREATE, Some(tea.clone()), Some("order-1"));
    let first = send().await;
    assert_eq!(first.0, StatusCode::ACCEPTED, "{}", first.1);
    for sql in [
        "UPDATE mcp_api_idempotency SET proposal_id = NULL",
        "DELETE FROM mcp_api_request",
    ] {
        sqlx::query(sql).execute(&t.state.pool).await.unwrap();
    }
    // Inside the minute the first call may still be at work.
    let (status, body) = send().await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    // The same key with another body is refused all the same.
    let coffee = Some(product(&category, "coffee"));
    let (status, body) = keyed(&t, &k, "POST", CREATE, coffee, Some("order-1")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["code"], "api.idempotency_reused");
    let before = t.state.clock.now() - chrono::Duration::minutes(2);
    sqlx::query("UPDATE mcp_api_idempotency SET created_at = ?")
        .bind(karb_core::clock::to_db(before))
        .execute(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(send().await, first);
    assert_eq!(waiting(&t).await, 1);
    assert_eq!(kept(&t).await, (1, 1));
    let id = first.1["proposal_id"].as_str().unwrap().to_owned();
    assert_eq!(rows(&t).await, [("order-1".to_owned(), Some(id))]);
    let at = first.1["status_url"].as_str().unwrap();
    let (status, body) = keyed(&t, &k, "GET", at, None, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

/// A claim older than a day counts for nothing, swept or not.
#[tokio::test]
async fn an_expired_claim_is_no_claim_to_the_next_call() {
    let t = setup().await;
    let category = category(&t).await;
    let (id, k) = key(&t, &GRANTS).await;
    let before = t.state.clock.now() - chrono::Duration::hours(25);
    sqlx::query(
        "INSERT INTO mcp_api_idempotency \
         (key_id, idempotency_key, request_hash, proposal_id, created_at) \
         VALUES (?, 'order-1', 'another call', 'gone', ?)",
    )
    .bind(&id)
    .bind(karb_core::clock::to_db(before))
    .execute(&t.state.pool)
    .await
    .unwrap();
    let tea = Some(product(&category, "tea"));
    let (status, body) = keyed(&t, &k, "POST", CREATE, tea, Some("order-1")).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    let filed = body["proposal_id"].as_str().unwrap().to_owned();
    assert_eq!(rows(&t).await, [("order-1".to_owned(), Some(filed))]);
}

#[tokio::test]
async fn an_idempotency_key_of_a_wrong_length_is_refused_and_claims_nothing() {
    let t = setup().await;
    let category = category(&t).await;
    let (_, k) = key(&t, &GRANTS).await;
    let tea = Some(product(&category, "tea"));
    for bad in [String::new(), "x".repeat(201)] {
        let (status, body) = keyed(&t, &k, "POST", CREATE, tea.clone(), Some(&bad)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(body["code"], "api.idempotency_key");
    }
    assert_eq!((waiting(&t).await, kept(&t).await), (0, (0, 0)));
}

#[tokio::test]
async fn an_idempotency_key_that_is_no_text_is_refused_like_a_wrong_one() {
    let t = setup().await;
    let category = category(&t).await;
    let (_, k) = key(&t, &GRANTS).await;
    let raw = header::HeaderValue::from_bytes(b"caf\xc3\xa9").unwrap();
    let req = Request::builder()
        .method("POST")
        .uri(CREATE)
        .header(header::AUTHORIZATION, format!("Bearer {k}"))
        .header(header::CONTENT_TYPE, "application/json")
        .header("Idempotency-Key", raw)
        .body(Body::from(product(&category, "tea").to_string()))
        .unwrap();
    let (status, body) = send(&t.app, req).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["code"], "api.idempotency_key");
    assert_eq!((waiting(&t).await, kept(&t).await), (0, (0, 0)));
}
