//! The dashboard types its answers by hand and its tests answer from JSON
//! files. Here the same files are compared with what the server really
//! answers on a site with one request, one booking and one order: a key a
//! file has that the answer lacks, or holds as another type, fails.
//! Extra keys in an answer pass. Refusals are not covered.

#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user, capability::Capabilities, config::Config, ctx::Ctx, module::Module,
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::net::SocketAddr;
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
    admin: Ctx,
    password: String,
    _dir: tempfile::TempDir,
}

impl T {
    async fn run(&self, command: &str, input: Value) -> Value {
        self.state
            .commands
            .run(&self.admin, command, input)
            .await
            .unwrap_or_else(|e| panic!("{command}: {e:?}"))
    }

    async fn create(&self, type_: &str, data: Value) -> String {
        let out = self
            .run(&format!("{type_}.create"), json!({ "data": data }))
            .await;
        out["id"].as_str().unwrap().to_owned()
    }

    async fn send(&self, mut req: Request<Body>) -> (StatusCode, header::HeaderMap, String) {
        let peer = SocketAddr::from(([203, 0, 113, 7], 40000));
        req.extensions_mut().insert(ConnectInfo(peer));
        let res = self.app.clone().oneshot(req).await.unwrap();
        let (status, headers) = (res.status(), res.headers().clone());
        let body = res.into_body().collect().await.unwrap().to_bytes();
        (status, headers, String::from_utf8(body.to_vec()).unwrap())
    }

    async fn get(&self, uri: &str) -> (StatusCode, header::HeaderMap, String) {
        self.send(Request::get(uri).body(Body::empty()).unwrap())
            .await
    }

    async fn form(&self, uri: &str, fields: &[(&str, &str)]) -> String {
        let enc = |s: &str| -> String { s.bytes().map(|b| format!("%{b:02X}")).collect() };
        let body: Vec<String> = fields
            .iter()
            .map(|(k, v)| format!("{k}={}", enc(v)))
            .collect();
        let req = Request::post(uri)
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from(body.join("&")))
            .unwrap();
        let (status, headers, page) = self.send(req).await;
        assert_eq!(status, StatusCode::SEE_OTHER, "{uri}: {page}");
        headers[header::LOCATION].to_str().unwrap().to_owned()
    }
}

/// The value after `before`, up to the next quote.
fn after<'a>(body: &'a str, before: &str) -> &'a str {
    let at = body
        .find(before)
        .unwrap_or_else(|| panic!("no {before} in {body}"));
    let rest = &body[at + before.len()..];
    &rest[..rest.find('"').unwrap()]
}

async fn site() -> T {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    let password = format!("pw-{}-shapes-check", std::process::id());
    let admin = Ctx::system(
        create_user(&state.pool, "admin", &password, "admin")
            .await
            .unwrap(),
    );
    T {
        app,
        state,
        admin,
        password,
        _dir: dir,
    }
}

async fn request(t: &T) {
    t.create(
        "lead",
        json!({"name": "متقاضی", "phone": "09121234567", "message": "تماس بگیرید.", "page": "/"}),
    )
    .await;
}

/// One booking two days from now; returns its day.
async fn booking(t: &T) -> String {
    t.create(
        "booking_settings",
        json!({"key": "site", "sms_code": false}),
    )
    .await;
    let location = t
        .create(
            "location",
            json!({"name": "کلینیک", "timezone": "Asia/Tehran"}),
        )
        .await;
    let service = t
        .create(
            "service",
            json!({"name": "ویزیت", "duration_min": 30, "location": location}),
        )
        .await;
    let provider = t
        .create(
            "provider",
            json!({"name": "دکتر الف", "location": location}),
        )
        .await;
    for weekday in ["sat", "sun", "mon", "tue", "wed", "thu", "fri"] {
        t.create(
            "availability_rule",
            json!({"provider": provider, "weekday": weekday, "start": "09:00", "end": "12:00"}),
        )
        .await;
    }
    t.create(
        "provider_service",
        json!({"provider": provider, "service": service}),
    )
    .await;
    let day = (chrono::Utc::now() + chrono::Duration::days(2))
        .with_timezone(&chrono_tz::Asia::Tehran)
        .format("%Y-%m-%d")
        .to_string();
    let slots = t
        .run(
            "appointment.find_slots",
            json!({"service": service, "provider": provider, "day": day, "staff": true}),
        )
        .await;
    t.run(
        "appointment.book",
        json!({"service": service, "provider": provider, "start": slots["slots"][0]["start"],
            "name": "سارا", "mobile": "09121234567", "answers": {},
            "idempotency_key": "shapes-1", "notify": false}),
    )
    .await;
    day
}

/// One order placed through the public checkout, then claimed as paid.
async fn order(t: &T) {
    let category = t
        .create(
            "shop_category",
            json!({"name": "لوازم", "slug": "things", "position": 1, "attributes": [], "published": true}),
        )
        .await;
    t.create(
        "shop_product",
        json!({"name": "قاب", "slug": "case", "code": "C1", "category": category,
            "price_rial": 2_500_000, "in_stock": true, "photos": [], "description": "",
            "attributes": [], "published": true}),
    )
    .await;
    t.create(
        "shop_delivery_method",
        json!({"name": "پیک", "price_rial": 600_000, "position": 1, "active": true}),
    )
    .await;
    t.create(
        "shop_settings",
        json!({"key": "site", "on_delivery": true, "card": true,
            "card_number": "6037 9975 9999 9993", "card_holder": "نمونه", "after_note": "تماس می‌گیریم."}),
    )
    .await;
    let (_, headers, _) = t.get("/checkout?items=case%3A1").await;
    let at = headers[header::LOCATION].to_str().unwrap().to_owned();
    let (_, _, page) = t.get(&at).await;
    let action = after(
        &page,
        "class=\"lead shop-checkout\" method=\"post\" action=\"",
    )
    .to_owned();
    let placed = t
        .form(
            &action,
            &[
                ("website", ""),
                ("items", "case:1"),
                ("key", after(&page, "name=\"key\" value=\"")),
                ("quoted", after(&page, "name=\"quoted\" value=\"")),
                ("name", "خریدار"),
                ("mobile", "09121234567"),
                ("province", "فارس"),
                ("city", "شیراز"),
                ("address", "خیابان نمونه"),
                ("postal_code", ""),
                ("note", ""),
                ("delivery", after(&page, "name=\"delivery\" value=\"")),
                ("payment_method", "card"),
                ("agree", "1"),
            ],
        )
        .await;
    let status_page = placed.split('?').next().unwrap();
    let (id,): (String,) = sqlx::query_as("SELECT id FROM shop_shop_order")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    t.run(
        "shop_order.set_state",
        json!({"id": id, "state": "confirmed", "seen_state": "new", "seen_payment": "unpaid"}),
    )
    .await;
    t.form(status_page, &[("digits", "4321")]).await;
}

/// Where `real` lacks what `sample` has. `null` in a sample accepts anything;
/// every element of a sample list is held to the first real one.
fn differences(sample: &Value, real: &Value, at: &str, out: &mut Vec<String>) {
    let kind = |v: &Value| match v {
        Value::Null => "null",
        Value::Bool(_) => "a boolean",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Array(_) => "a list",
        Value::Object(_) => "an object",
    };
    match (sample, real) {
        (Value::Null, _) => {}
        (Value::Object(s), Value::Object(r)) => {
            for (key, value) in s {
                match r.get(key) {
                    Some(found) => differences(value, found, &format!("{at}.{key}"), out),
                    None => out.push(format!("{at}.{key}: the server does not send it")),
                }
            }
        }
        (Value::Array(s), Value::Array(r)) => {
            if !s.is_empty() && r.is_empty() {
                out.push(format!("{at}: the server sends none, nothing to compare"));
            } else {
                for value in s {
                    differences(value, &r[0], &format!("{at}[]"), out);
                }
            }
        }
        _ if kind(sample) == kind(real) => {}
        _ => out.push(format!(
            "{at}: {} in the sample, the server sends {}",
            kind(sample),
            kind(real)
        )),
    }
}

#[test]
fn a_renamed_a_retyped_and_a_missing_row_are_each_found() {
    let sample = json!({"items": [{"name": "a", "n": 1}], "next": null});
    for (real, expected) in [
        (
            json!({"items": [{"name": "b", "n": 2, "more": true}], "next": "x"}),
            0,
        ),
        (json!({"items": [{"title": "b", "n": 2}], "next": null}), 1),
        (json!({"items": [{"name": "b", "n": "2"}], "next": null}), 1),
        (json!({"items": [], "next": null}), 1),
        (json!({"items": [{"name": null, "n": 2}]}), 2),
    ] {
        let mut out = vec![];
        differences(&sample, &real, "", &mut out);
        assert_eq!(out.len(), expected, "{real}: {out:?}");
    }
}

#[tokio::test]
async fn the_daily_screens_samples_match_what_the_server_answers() {
    let t = site().await;
    request(&t).await;
    let day = booking(&t).await;
    order(&t).await;

    let login = json!({"username": "admin", "password": t.password}).to_string();
    let req = Request::post("/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(login))
        .unwrap();
    let (status, headers, body) = t.send(req).await;
    assert!(status.is_success(), "{body}");
    let cookie = headers[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();

    let mut out = vec![];
    for file in ["requests", "bookings", "orders"] {
        let path = format!(
            "{}/../../web/dashboard/e2e/fixtures/screens/{file}.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let samples: serde_json::Map<String, Value> =
            serde_json::from_str(&std::fs::read_to_string(&path).expect("the sample file"))
                .unwrap();
        for (route, sample) in &samples {
            let (method, uri) = route.split_once(' ').expect("METHOD /path");
            let input = if uri.ends_with("appointment.day") {
                json!({"date": day})
            } else {
                json!({})
            };
            let req = Request::builder()
                .method(method)
                .uri(uri)
                .header(header::COOKIE, &cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(input.to_string()))
                .unwrap();
            let (status, _, body) = t.send(req).await;
            assert_eq!(status, StatusCode::OK, "{route}: {body}");
            let real: Value = serde_json::from_str(&body).unwrap();
            differences(sample, &real, &format!("{file}: {route} "), &mut out);
        }
    }
    assert!(out.is_empty(), "{}", out.join("\n"));
}
