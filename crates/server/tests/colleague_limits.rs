//! What a colleague's role stops at, over HTTP: an order handler changes and
//! cancels orders and does not delete them, an order's total is not edited by
//! hand, and a CRM payment has a permission of its own.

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
    password: String,
    _dir: tempfile::TempDir,
}

async fn site() -> T {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    T {
        app,
        state,
        password: format!("p{}-{nanos:x}", std::process::id()),
        _dir: dir,
    }
}

async fn send(t: &T, method: &str, uri: &str, cookie: &str, body: Value) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, cookie)
        .body(Body::from(body.to_string()))
        .unwrap();
    let res = t.app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// A signed-in user of `role`: the cookie.
async fn signed_in(t: &T, role: &str) -> String {
    create_user(&t.state.pool, role, &t.password, role)
        .await
        .unwrap();
    let req = Request::post("/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"username": role, "password": t.password}).to_string(),
        ))
        .unwrap();
    let res = t.app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
    cookie.split(';').next().unwrap().to_owned()
}

async fn make(t: &T, cookie: &str, type_: &str, data: Value) -> String {
    let uri = format!("/v1/entities/{type_}");
    let (status, body) = send(t, "POST", &uri, cookie, json!({ "data": data })).await;
    assert_eq!(status, StatusCode::OK, "{type_}: {body}");
    body["id"].as_str().unwrap().to_owned()
}

async fn row(t: &T, cookie: &str, type_: &str, id: &str) -> Value {
    let uri = format!("/v1/entities/{type_}/{id}");
    let (status, body) = send(t, "GET", &uri, cookie, Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

/// A cash-on-delivery order of one product.
#[cfg(feature = "shop")]
async fn order(t: &T, owner: &str, n: u32) -> String {
    let slug = format!("case{n}");
    let category = make(
        t,
        owner,
        "shop_category",
        json!({"name": slug, "slug": format!("c{n}"), "position": 1, "attributes": [], "published": true}),
    )
    .await;
    make(
        t,
        owner,
        "shop_product",
        json!({"name": "کالا", "slug": slug, "code": slug, "category": category,
            "price_rial": 1_000_000, "in_stock": true, "photos": [], "description": "",
            "attributes": [], "published": true}),
    )
    .await;
    let delivery = make(
        t,
        owner,
        "shop_delivery_method",
        json!({"name": "پیک", "price_rial": 100_000, "position": 1, "active": true}),
    )
    .await;
    let (_, settings) = send(t, "GET", "/v1/entities/shop_settings", owner, Value::Null).await;
    if settings["items"].as_array().unwrap().is_empty() {
        make(
            t,
            owner,
            "shop_settings",
            json!({"key": "site", "on_delivery": true, "card": false, "card_number": "",
                "card_holder": "", "after_note": ""}),
        )
        .await;
    }
    let token = format!("{n:048x}");
    let data = json!({"items": format!("{slug}:1"), "delivery": delivery,
        "payment_method": "on_delivery", "quoted": format!("{delivery}=1100000;"),
        "name": "خریدار", "mobile": "09120000000", "province": "فارس", "city": "شیراز",
        "address": "خیابان نمونه", "postal_code": "", "note": "", "agree": "1",
        "token": token, "key": token});
    let (status, body) = send(
        t,
        "POST",
        "/v1/commands/shop_order.intake",
        owner,
        json!({ "data": data }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["id"].as_str().unwrap().to_owned()
}

#[cfg(feature = "shop")]
#[tokio::test]
async fn an_order_handler_moves_and_cancels_orders_and_the_owner_deletes_them() {
    let t = site().await;
    let owner = signed_in(&t, "admin").await;
    let handler = signed_in(&t, "orders").await;
    let id = order(&t, &owner, 1).await;

    let (status, body) = send(
        &t,
        "POST",
        "/v1/commands/shop_order.cancel",
        &handler,
        json!({"id": id, "reason": "آزمایشی", "seen_state": "new", "seen_payment": "unpaid"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let version = row(&t, &handler, "shop_order", &id).await["version"].clone();
    let uri = format!("/v1/entities/shop_order/{id}?version={version}");
    let (status, body) = send(&t, "DELETE", &uri, &handler, Value::Null).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    let (status, body) = send(
        &t,
        "POST",
        "/v1/commands/shop_order.delete",
        &handler,
        json!({"id": id, "version": version}),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    let (status, body) = send(&t, "DELETE", &uri, &owner, Value::Null).await;
    assert!(status.is_success(), "{status} {body}");
}

#[cfg(feature = "shop")]
#[tokio::test]
async fn an_order_total_is_not_edited_by_hand() {
    let t = site().await;
    let owner = signed_in(&t, "admin").await;
    let handler = signed_in(&t, "orders").await;
    let id = order(&t, &owner, 1).await;
    let before = row(&t, &owner, "shop_order", &id).await;
    let mut data = before["data"].clone();
    data["total_rial"] = json!(10);
    // With another locked field changed too, the total is still the one named.
    let mut both = data.clone();
    both["state"] = json!("delivered");
    for cookie in [&owner, &handler] {
        for data in [&data, &both] {
            let uri = format!("/v1/entities/shop_order/{id}");
            let body = json!({"data": data, "version": before["version"]});
            let (status, body) = send(&t, "PUT", &uri, cookie, body).await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
            assert_eq!(
                body["error_codes"],
                json!({"/data/total_rial": "field.locked"}),
                "{body}"
            );
        }
    }
    assert_eq!(row(&t, &owner, "shop_order", &id).await, before);
}

#[tokio::test]
async fn a_payment_is_recorded_and_voided_with_its_own_permission() {
    let t = site().await;
    // The site's first owner, and one more.
    let owner = signed_in(&t, "admin").await;
    create_user(&t.state.pool, "second", &t.password, "admin")
        .await
        .unwrap();
    let res = t
        .app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": "second", "password": t.password}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let admin = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    let secretary = signed_in(&t, "secretary").await;
    let (status, body) = send(
        &t,
        "POST",
        "/v1/commands/modules.set_enabled",
        &owner,
        json!({"module": "crm", "enabled": true}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let business = make(&t, &owner, "crm_business", json!({"name": "نمونه"})).await;
    let deal = make(
        &t,
        &owner,
        "crm_opportunity",
        json!({"business": business, "title": "فرصت"}),
    )
    .await;

    for (cookie, reference) in [(&owner, "r-1"), (&admin, "r-2")] {
        let input = json!({"opportunity": deal, "amount_rial": 1000, "paid_on": "2026-01-10",
            "reference": reference});
        let (status, body) = send(
            &t,
            "POST",
            "/v1/commands/crm.payment.record",
            &secretary,
            input.clone(),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
        let (status, body) =
            send(&t, "POST", "/v1/commands/crm.payment.record", cookie, input).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["recorded"], true, "{body}");
    }
    let (status, listed) = send(
        &t,
        "POST",
        "/v1/commands/crm.payments",
        &secretary,
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    let ids: Vec<Value> = listed["payments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].clone())
        .collect();
    assert_eq!(ids.len(), 2);
    for (cookie, id) in [&owner, &admin].into_iter().zip(ids) {
        let input = json!({"id": id, "reason": "اشتباه"});
        let (status, body) = send(
            &t,
            "POST",
            "/v1/commands/crm.payment.void",
            &secretary,
            input.clone(),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
        let (status, body) = send(&t, "POST", "/v1/commands/crm.payment.void", cookie, input).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["voided"], true, "{body}");
    }
}

#[tokio::test]
async fn a_deal_with_a_recorded_payment_is_kept() {
    let t = site().await;
    let owner = signed_in(&t, "admin").await;
    let secretary = signed_in(&t, "secretary").await;
    let (status, body) = send(
        &t,
        "POST",
        "/v1/commands/modules.set_enabled",
        &owner,
        json!({"module": "crm", "enabled": true}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let business = make(&t, &owner, "crm_business", json!({"name": "نمونه"})).await;
    let deal = make(
        &t,
        &owner,
        "crm_opportunity",
        json!({"business": business, "title": "فرصت"}),
    )
    .await;
    let (status, body) = send(
        &t,
        "POST",
        "/v1/commands/crm.payment.record",
        &owner,
        json!({"opportunity": deal, "amount_rial": 1000, "paid_on": "2026-01-10",
            "reference": "r-1"}),
    )
    .await;
    assert_eq!(body["recorded"], true, "{status} {body}");

    let refused = async || {
        let version = row(&t, &owner, "crm_opportunity", &deal).await["version"].clone();
        let uri = format!("/v1/entities/crm_opportunity/{deal}?version={version}");
        let input = json!({"id": deal, "version": version});
        for cookie in [&owner, &secretary] {
            for (method, uri, body) in [
                ("DELETE", uri.as_str(), Value::Null),
                ("POST", "/v1/commands/crm_opportunity.delete", input.clone()),
            ] {
                let (status, body) = send(&t, method, uri, cookie, body).await;
                assert_eq!(status, StatusCode::CONFLICT, "{method} {body}");
                assert_eq!(body["code"], "entity.referenced", "{body}");
                assert_eq!(
                    body["error_codes"],
                    json!({"": "payment.recorded"}),
                    "{body}"
                );
            }
        }
    };
    refused().await;
    // A voided payment is still on record.
    let (_, listed) = send(&t, "POST", "/v1/commands/crm.payments", &owner, json!({})).await;
    let (status, body) = send(
        &t,
        "POST",
        "/v1/commands/crm.payment.void",
        &owner,
        json!({"id": listed["payments"][0]["id"], "reason": "اشتباه"}),
    )
    .await;
    assert_eq!(body["voided"], true, "{status} {body}");
    refused().await;
}

/// An order's state, lines and amounts move only by the shop's own commands:
/// a whole-record write is refused and nothing changes.
#[cfg(feature = "shop")]
#[tokio::test]
async fn a_put_changes_no_order_s_state_lines_or_amounts() {
    let t = site().await;
    let owner = signed_in(&t, "admin").await;
    let handler = signed_in(&t, "orders").await;
    let id = order(&t, &owner, 1).await;
    let before = row(&t, &owner, "shop_order", &id).await;
    let uri = format!("/v1/entities/shop_order/{id}");
    let mut lines = before["data"]["lines"].clone();
    assert!(lines[0]["qty"].is_number(), "{lines}");
    lines[0]["qty"] = json!(9);
    let changes = [
        ("state", json!("confirmed")),
        ("state", json!("delivered")),
        ("payment_state", json!("paid")),
        ("lines", lines),
        ("items_rial", json!(10)),
        ("delivery_rial", json!(10)),
        ("total_rial", json!(10)),
    ];
    for cookie in [&owner, &handler] {
        for (field, value) in &changes {
            let mut data = before["data"].clone();
            assert_ne!(&data[*field], value, "{field}");
            data[*field] = value.clone();
            let body = json!({"data": data, "version": before["version"]});
            let (status, body) = send(&t, "PUT", &uri, cookie, body).await;
            assert!(status.is_client_error(), "{field}: {status} {body}");
            assert_eq!(row(&t, &owner, "shop_order", &id).await, before, "{field}");
        }
    }
    // The same write with nothing changed goes through: the refusals above
    // were about what changed.
    let body = json!({"data": before["data"], "version": before["version"]});
    let (status, body) = send(&t, "PUT", &uri, &owner, body).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

/// A picture sent to a chat by a direct call is put in the sender's own chat
/// by the server, and is not among a colleague's files.
#[tokio::test]
async fn a_chat_picture_is_not_a_colleague_s_to_read() {
    let t = site().await;
    let owner = signed_in(&t, "admin").await;
    let owner_id: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'admin'")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    let req = Request::post("/v1/storage/small?filename=note.png&subject=chat")
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(header::COOKIE, &owner)
        .body(Body::from("x"))
        .unwrap();
    let res = t.app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let file: Value = serde_json::from_slice(&bytes).unwrap();
    let id = file["id"].as_str().unwrap().to_owned();
    let subject: String = sqlx::query_scalar("SELECT subject_id FROM storage_object WHERE id = ?")
        .bind(&id)
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(subject, format!("chat:{owner_id}"));
    for role in ["secretary", "writer", "orders"] {
        let cookie = signed_in(&t, role).await;
        let (_, list) = send(&t, "GET", "/v1/storage/files", &cookie, Value::Null).await;
        assert!(!list.to_string().contains(&id), "{role}: {list}");
        for end in ["download", "preview"] {
            let uri = format!("/v1/storage/files/{id}/{end}");
            let (status, _) = send(&t, "GET", &uri, &cookie, Value::Null).await;
            assert!(
                status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND,
                "{role} {end}: {status}"
            );
        }
    }
}
