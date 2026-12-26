//! A euro site end to end, the first thing the shop in Portugal does (ADR 0609,
//! M4): started with `currency = "EUR"`, a buyer places an order at the public
//! door, the program is stopped and started again on the same database, and
//! the order, the site's currency and the shop pages are as they were. A start
//! whose config has no `currency` key, or another one, changes nothing: the
//! stored currency wins.

#![cfg(feature = "shop")]

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user, capability::Capabilities, config::Config, ctx::Ctx, module::Module,
    money::Currency, site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::path::Path;
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
}

/// One start of the program on `dir` with the config's `currency` key as given.
async fn start(dir: &Path, currency: Option<Currency>) -> T {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let config = Config {
        currency,
        ..Config::minimal(dir)
    };
    let (app, state) = build_app_with(config, modules, Capabilities::default())
        .await
        .unwrap();
    T { app, state }
}

async fn run(t: &T, admin: &Ctx, command: &str, data: Value) -> String {
    let out = t
        .state
        .commands
        .run(admin, command, json!({ "data": data }))
        .await
        .unwrap_or_else(|e| panic!("{command}: {e:?}"));
    out["id"].as_str().unwrap().to_owned()
}

/// Prices are in cents on a euro site: 2500 is 25.00.
async fn stock(t: &T) {
    let admin = Ctx::system(
        create_user(
            &t.state.pool,
            "admin",
            &format!("p{}-eur", std::process::id()),
            "admin",
        )
        .await
        .unwrap(),
    );
    let category = run(
        t,
        &admin,
        "shop_category.create",
        json!({"name": "things", "slug": "things", "position": 1, "attributes": [], "published": true}),
    )
    .await;
    run(
        t,
        &admin,
        "shop_product.create",
        json!({"name": "case", "slug": "case", "code": "C1", "category": category,
            "price_rial": 2_500, "in_stock": true, "photos": [], "description": "",
            "attributes": [], "published": true}),
    )
    .await;
    run(
        t,
        &admin,
        "shop_delivery_method.create",
        json!({"name": "courier", "price_rial": 600, "position": 1, "active": true}),
    )
    .await;
    run(
        t,
        &admin,
        "shop_settings.create",
        json!({"key": "site", "on_delivery": true, "card": true,
            "card_number": "6037 9975 9999 9993", "card_holder": "sample",
            "after_note": "We will call."}),
    )
    .await;
}

async fn send(t: &T, req: Request<Body>) -> (StatusCode, Option<String>, String) {
    let res = t.app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let location = res
        .headers()
        .get(header::LOCATION)
        .map(|v| v.to_str().unwrap().to_owned());
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, location, String::from_utf8(body.to_vec()).unwrap())
}

async fn get(t: &T, uri: &str) -> (StatusCode, String) {
    let (status, _, body) = send(t, Request::get(uri).body(Body::empty()).unwrap()).await;
    (status, body)
}

async fn post(t: &T, uri: &str, fields: &[(&str, String)]) -> (StatusCode, Option<String>, String) {
    // A new address each time: the per-address form limits are not the subject.
    static NEXT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);
    let host = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    post_from(t, host, uri, fields).await
}

/// A send from one address, `203.0.113.{host}`.
async fn post_from(
    t: &T,
    host: u8,
    uri: &str,
    fields: &[(&str, String)],
) -> (StatusCode, Option<String>, String) {
    let enc = |s: &str| -> String {
        s.bytes()
            .map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                    (b as char).to_string()
                }
                _ => format!("%{b:02X}"),
            })
            .collect()
    };
    let body: Vec<String> = fields
        .iter()
        .map(|(k, v)| format!("{k}={}", enc(v)))
        .collect();
    let peer = SocketAddr::from(([203, 0, 113, host], 40000));
    let req = Request::post(uri)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .extension(ConnectInfo(peer))
        .body(Body::from(body.join("&")))
        .unwrap();
    let answer = send(t, req).await;
    // A refused send answers with the form's own address to read (see
    // `a_refused_send_redirects`): followed here as a browser does.
    match &answer.1 {
        Some(to) if to.contains("?again=") => {
            let (status, body) = get(t, to).await;
            (status, None, body)
        }
        _ => answer,
    }
}

/// The value of the first `name="..."` input, or of the attribute `name`.
fn after<'a>(body: &'a str, before: &str) -> &'a str {
    let at = body
        .find(before)
        .unwrap_or_else(|| panic!("no {before} in {body}"));
    let rest = &body[at + before.len()..];
    &rest[..rest.find('"').unwrap()]
}

/// Status, `Location` and body, with the headers a private page must carry.
async fn private(t: &T, uri: &str) -> (StatusCode, String) {
    let res = t
        .app
        .clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.headers()[header::CACHE_CONTROL], "no-store", "{uri}");
    assert_eq!(
        res.headers()[header::REFERRER_POLICY],
        "same-origin",
        "{uri}"
    );
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

/// Where `/checkout?items=...` sends a buyer: the form's own address.
async fn form_address(t: &T, uri: &str) -> String {
    let res = t
        .app
        .clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SEE_OTHER, "{uri}");
    assert_eq!(res.headers()[header::CACHE_CONTROL], "no-store", "{uri}");
    res.headers()[header::LOCATION].to_str().unwrap().to_owned()
}

/// The order form of `/checkout?items=...` filled in by a made-up buyer:
/// its address and fields, without the tick.
async fn filled(t: &T, items: &str) -> (String, Vec<(&'static str, String)>) {
    let at = form_address(t, &format!("/checkout?items={items}")).await;
    let (status, page) = private(t, &at).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    let action = after(
        &page,
        "class=\"lead shop-checkout\" method=\"post\" action=\"",
    )
    .to_owned();
    let key = after(&page, "name=\"key\" value=\"").to_owned();
    assert_eq!(key.len(), 48);
    assert_eq!(action, format!("/checkout/{key}/{items}"));
    let fields = vec![
        ("website", String::new()),
        ("items", items.to_owned()),
        ("key", key),
        (
            "quoted",
            after(&page, "name=\"quoted\" value=\"").to_owned(),
        ),
        ("name", "خریدار آزمایشی".to_owned()),
        ("mobile", "09121234567".to_owned()),
        ("province", "فارس".to_owned()),
        ("city", "شیراز".to_owned()),
        ("address", "خیابان نمونه".to_owned()),
        ("postal_code", String::new()),
        ("note", String::new()),
        (
            "delivery",
            after(&page, "name=\"delivery\" value=\"").to_owned(),
        ),
        ("payment_method", "card".to_owned()),
    ];
    (action, fields)
}

async fn order_currencies(t: &T) -> Vec<Option<String>> {
    let rows: Vec<String> = sqlx::query_scalar("SELECT data FROM shop_shop_order ORDER BY id")
        .fetch_all(&t.state.pool)
        .await
        .unwrap();
    rows.iter()
        .map(|r| {
            serde_json::from_str::<Value>(r).unwrap()["currency"]
                .as_str()
                .map(str::to_owned)
        })
        .collect()
}

async fn place(t: &T) {
    let (action, mut fields) = filled(t, "case:2").await;
    fields.push(("agree", "1".to_owned()));
    let (status, _, body) = post(t, &action, &fields).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
}

async fn stored_currency(t: &T) -> String {
    sqlx::query_scalar(
        r#"SELECT json_extract(value, '$.code') FROM settings WHERE "group" = 'currency'"#,
    )
    .fetch_one(&t.state.pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn a_euro_site_keeps_its_currency_and_its_orders_across_restarts() {
    let dir = tempfile::tempdir().unwrap();

    // First start: the site is made in euro; one order is placed.
    let t = start(dir.path(), Some(Currency::EUR)).await;
    assert_eq!(stored_currency(&t).await, "EUR");
    stock(&t).await;
    place(&t).await;
    assert_eq!(order_currencies(&t).await, vec![Some("EUR".to_owned())]);
    let (status, page) = get(&t, "/products/case").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        page.contains('\u{20ac}'),
        "the product page shows euro: {page}"
    );
    assert!(!page.contains("تومان"), "no toman on a euro site: {page}");
    drop(t);

    // Stopped and started again, same config: nothing changes.
    let t = start(dir.path(), Some(Currency::EUR)).await;
    assert_eq!(stored_currency(&t).await, "EUR");
    assert_eq!(order_currencies(&t).await, vec![Some("EUR".to_owned())]);
    drop(t);

    // The config lost its key, or names another currency: the stored one wins,
    // the shop still takes orders in euro, the first order is untouched.
    for config_says in [None, Some(Currency::IRR), Some(Currency::USD)] {
        let t = start(dir.path(), config_says).await;
        assert_eq!(
            stored_currency(&t).await,
            "EUR",
            "config said {config_says:?}"
        );
        let before = order_currencies(&t).await.len();
        place(&t).await;
        let after = order_currencies(&t).await;
        assert_eq!(after.len(), before + 1);
        assert!(
            after.iter().all(|c| c.as_deref() == Some("EUR")),
            "{after:?}"
        );
        let (_, page) = get(&t, "/products/case").await;
        assert!(
            page.contains('\u{20ac}') && !page.contains("تومان"),
            "{page}"
        );
    }
}
