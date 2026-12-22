//! Shop step 2 end to end with no script: from a pack's store, `/checkout`
//! to the placed order, its status page, the payment claim and the owner's
//! list; and a store that takes no orders says nothing about them.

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
    _dir: tempfile::TempDir,
}

async fn run(t: &T, command: &str, data: Value) -> String {
    let out = t
        .state
        .commands
        .run(&t.admin, command, json!({ "data": data }))
        .await
        .unwrap_or_else(|e| panic!("{command}: {e:?}"));
    out["id"].as_str().unwrap().to_owned()
}

/// A store with one priced product; `selling` adds delivery and payment.
async fn setup(selling: bool) -> T {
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
    let password = format!(
        "p{}-{:x}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let admin = Ctx::system(
        create_user(&state.pool, "admin", &password, "admin")
            .await
            .unwrap(),
    );
    let t = T {
        app,
        state,
        admin,
        _dir: dir,
    };
    let category = run(
        &t,
        "shop_category.create",
        json!({"name": "لوازم", "slug": "things", "position": 1, "attributes": [], "published": true}),
    )
    .await;
    run(
        &t,
        "shop_product.create",
        json!({"name": "قاب سیلیکونی", "slug": "case", "code": "C1", "category": category,
            "price_rial": 2_500_000, "in_stock": true, "photos": [], "description": "",
            "attributes": [], "published": true}),
    )
    .await;
    if selling {
        run(
            &t,
            "shop_delivery_method.create",
            json!({"name": "پیک", "price_rial": 600_000, "position": 1, "active": true}),
        )
        .await;
        run(
            &t,
            "shop_settings.create",
            json!({"key": "site", "on_delivery": true, "card": true,
                "card_number": "0000 0000 0000 0000", "card_holder": "نمونه",
                "after_note": "تماس می‌گیریم."}),
        )
        .await;
    }
    t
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
    let peer: SocketAddr = "203.0.113.9:40000".parse().unwrap();
    let req = Request::post(uri)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .extension(ConnectInfo(peer))
        .body(Body::from(body.join("&")))
        .unwrap();
    send(t, req).await
}

/// The value of the first `name="..."` input, or of the attribute `name`.
fn after<'a>(body: &'a str, before: &str) -> &'a str {
    let at = body
        .find(before)
        .unwrap_or_else(|| panic!("no {before} in {body}"));
    let rest = &body[at + before.len()..];
    &rest[..rest.find('"').unwrap()]
}

const NOINDEX: &str = "<meta name=\"robots\" content=\"noindex\">";
const REFERRER: &str = "<meta name=\"referrer\" content=\"same-origin\">";

#[tokio::test]
async fn an_order_is_placed_without_script_and_reaches_the_owner() {
    let t = setup(true).await;
    // The product page offers it as a plain GET form.
    let (status, page) = get(&t, "/products/case").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains("action=\"/checkout\""), "{page}");
    assert!(page.contains("<option value=\"case:2\">۲</option>"));

    let (status, cart) = get(&t, "/cart?items=case:2,nothing:1").await;
    assert_eq!(status, StatusCode::OK);
    assert!(cart.contains("۵۶۰٬۰۰۰ تومان"), "items and courier: {cart}");
    assert!(cart.contains("در جمع نیامده"), "the unavailable line");
    assert!(cart.contains("/cart?items=case:3,nothing:1&amp;delivery="));
    assert!(cart.contains(NOINDEX) && cart.contains(REFERRER));

    // As the product page's form sends it.
    let (status, checkout) = get(&t, "/checkout?items=case%3A2").await;
    assert_eq!(status, StatusCode::OK, "{checkout}");
    assert!(checkout.contains(NOINDEX) && checkout.contains(REFERRER));
    let action = after(
        &checkout,
        "class=\"lead shop-checkout\" method=\"post\" action=\"",
    );
    let token = after(&checkout, "name=\"token\" value=\"").to_owned();
    assert_eq!(token.len(), 48);
    assert_eq!(action, format!("/checkout/{token}/case:2"));
    let delivery = after(&checkout, "name=\"delivery\" value=\"").to_owned();
    assert!(
        checkout.contains("۵۶۰٬۰۰۰ تومان"),
        "the total with delivery"
    );

    let mut fields = vec![
        ("website", String::new()),
        ("items", "case:2".to_owned()),
        ("token", token.clone()),
        ("name", "خریدار آزمایشی".to_owned()),
        ("mobile", "09121234567".to_owned()),
        ("province", "فارس".to_owned()),
        ("city", "شیراز".to_owned()),
        ("address", "خیابان نمونه".to_owned()),
        ("postal_code", String::new()),
        ("note", String::new()),
        ("delivery", delivery),
        ("payment_method", "card".to_owned()),
    ];
    // Without the tick: the form again, under its field, with what was typed.
    let (status, _, refused) = post(&t, action, &fields).await;
    assert_eq!(status, StatusCode::OK, "{refused}");
    assert!(refused.contains("id=\"order-agree-error\""), "{refused}");
    assert!(refused.contains("value=\"خریدار آزمایشی\""));
    fields.push(("agree", "1".to_owned()));

    let (status, location, body) = post(&t, action, &fields).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    let to = location.unwrap();
    assert_eq!(to, format!("{action}?sent=1"));
    let link = format!("href=\"/orders/{token}\"");
    let (_, done) = get(&t, &to).await;
    assert!(done.contains(&link) && done.contains("۱۰۰۱"), "{done}");
    assert!(!done.contains("خریدار آزمایشی"));
    assert!(done.contains(NOINDEX) && done.contains(REFERRER));
    // Sent twice: one order, and the same answer.
    let (status, _, twice) = post(&t, action, &fields).await;
    assert_eq!(status, StatusCode::OK, "{twice}");
    assert!(twice.contains(&link), "{twice}");

    let (status, order) = get(&t, &format!("/orders/{token}")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(order.contains(NOINDEX) && order.contains(REFERRER));
    assert!(order.contains("۰۹۱۲•••۴۵۶۷"), "the mobile masked: {order}");
    assert!(order.contains("0000 0000 0000 0000"), "the card");
    for hidden in [
        "خریدار آزمایشی",
        "خیابان نمونه",
        "09121234567",
        "۰۹۱۲۱۲۳۴۵۶۷",
    ] {
        assert!(!order.contains(hidden), "{hidden}");
    }

    let claim = format!("/orders/{token}");
    let (status, _, bad) = post(&t, &claim, &[("digits", "1".to_owned())]).await;
    assert_eq!(status, StatusCode::OK, "{bad}");
    assert!(bad.contains("id=\"pay-digits-error\""), "{bad}");
    let (status, location, _) = post(&t, &claim, &[("digits", "4321".to_owned())]).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let (_, claimed) = get(&t, &location.unwrap()).await;
    assert!(claimed.contains("در انتظار بررسی"), "{claimed}");

    // The owner's lists.
    let list = t
        .state
        .modules
        .entity("shop_order")
        .expect("orders are a record type");
    assert!(list.schema["x-menu"] != false);
    let rows: Vec<String> = sqlx::query_scalar("SELECT data FROM shop_shop_order")
        .fetch_all(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    let row: Value = serde_json::from_str(&rows[0]).unwrap();
    assert_eq!(row["total_rial"], 5_600_000);
    assert_eq!(row["payment_state"], "claimed");

    // No address of these pages is in the sitemap.
    let (_, sitemap) = get(&t, "/sitemap.xml").await;
    for part in ["/cart", "/checkout", "/orders"] {
        assert!(!sitemap.contains(part), "{part}: {sitemap}");
    }
    // Only a token a loader could have made opens anything.
    for uri in [
        "/orders/abc".to_owned(),
        format!("/orders/{}", "0".repeat(48)),
        "/checkout/abc/case:1".to_owned(),
    ] {
        assert_eq!(get(&t, &uri).await.0, StatusCode::NOT_FOUND, "{uri}");
    }
}

#[tokio::test]
async fn a_store_with_no_way_to_pay_or_deliver_offers_no_ordering() {
    let t = setup(false).await;
    for uri in ["/products", "/products/case"] {
        let (status, page) = get(&t, uri).await;
        assert_eq!(status, StatusCode::OK);
        assert!(!page.contains("data-shop-cart"), "{uri}");
        assert!(
            !page.contains("/checkout") && !page.contains("/cart"),
            "{uri}"
        );
    }
    let (status, checkout) = get(&t, "/checkout?items=case:1").await;
    assert_eq!(status, StatusCode::OK);
    assert!(!checkout.contains("<form class=\"lead"), "{checkout}");
    assert!(checkout.contains("سفارش اینترنتی نمی‌گیرد"));
}
