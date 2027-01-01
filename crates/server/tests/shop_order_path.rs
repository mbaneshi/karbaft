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
    types::phone::Country,
};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
use serde_json::{Value, json};
use std::net::SocketAddr;
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
    admin: Ctx,
    /// Made at run time.
    password: String,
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
    setup_in(selling, Country::Ir).await
}

async fn setup_in(selling: bool, country: Country) -> T {
    let dir = tempfile::tempdir().unwrap();
    let mut config = Config::minimal(dir.path());
    config.country = country;
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (app, state) = build_app_with(config, modules, Capabilities::default())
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
        password,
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
                "card_number": "6037 9975 9999 9993", "card_holder": "نمونه",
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

/// The address of the tables and columns that hold `secret`.
async fn holding(t: &T, secret: &str) -> Vec<String> {
    let tables: Vec<String> =
        sqlx::query_scalar("SELECT name FROM sqlite_master WHERE type = 'table'")
            .fetch_all(&t.state.pool)
            .await
            .unwrap();
    let mut found = vec![];
    for table in tables {
        let columns: Vec<String> = sqlx::query_scalar("SELECT name FROM pragma_table_info(?)")
            .bind(&table)
            .fetch_all(&t.state.pool)
            .await
            .unwrap();
        for column in columns {
            let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                "SELECT COUNT(*) FROM \"{table}\" WHERE instr(CAST(\"{column}\" AS TEXT), ?) > 0"
            )))
            .bind(secret)
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
            if n > 0 {
                found.push(format!("{table}.{column}"));
            }
        }
    }
    found
}

/// The owner's CSV export of one table, as the dashboard downloads it.
async fn export(t: &T, table: &str) -> String {
    let login = json!({"username": "admin", "password": t.password}).to_string();
    let res = t
        .app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(login))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let cookie = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    let (status, _, csv) = send(
        t,
        Request::post("/v1/daftar/export")
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::COOKIE, cookie)
            .body(Body::from(json!({"table": table}).to_string()))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{csv}");
    csv
}

const NOINDEX: &str = "<meta name=\"robots\" content=\"noindex\">";
const REFERRER: &str = "<meta name=\"referrer\" content=\"same-origin\">";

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

async fn order_rows(t: &T) -> Vec<Value> {
    let rows: Vec<String> = sqlx::query_scalar("SELECT data FROM shop_shop_order")
        .fetch_all(&t.state.pool)
        .await
        .unwrap();
    rows.iter()
        .map(|r| serde_json::from_str(r).unwrap())
        .collect()
}

#[tokio::test]
async fn an_order_is_placed_without_script_and_reaches_the_owner() {
    let t = setup(true).await;
    // The product page offers it as a plain GET form.
    let (status, page) = get(&t, "/products/case").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains("action=\"/checkout\""), "{page}");
    assert!(page.contains("<option value=\"case:2\">۲</option>"));

    let (status, cart) = private(&t, "/cart?items=case:2,nothing:1").await;
    assert_eq!(status, StatusCode::OK);
    assert!(cart.contains("۵۶۰٬۰۰۰ تومان"), "items and courier: {cart}");
    assert!(cart.contains("در جمع نیامده"), "the unavailable line");
    assert!(cart.contains("/cart?items=case:3,nothing:1&amp;delivery="));
    assert!(cart.contains(NOINDEX) && cart.contains(REFERRER));

    let at = form_address(&t, "/checkout?items=case%3A2").await;
    let (_, checkout) = private(&t, &at).await;
    assert!(checkout.contains(NOINDEX) && checkout.contains(REFERRER));
    for words in [
        "همین الان پولی پرداخت نمی‌شود",
        "همان‌جا پرداخت کنید",
        "ثبت سفارش، پرداخت نیست.",
        "مبلغ کل با «پیک»",
        "<option value=\"فارس\">",
    ] {
        assert!(checkout.contains(words), "{words}: {checkout}");
    }

    let (action, mut fields) = filled(&t, "case:2").await;
    // Without the tick: the form again, under its field, with what was typed.
    let (status, _, refused) = post(&t, &action, &fields).await;
    assert_eq!(status, StatusCode::OK, "{refused}");
    assert!(refused.contains("id=\"order-agree-error\""), "{refused}");
    assert!(refused.contains("value=\"خریدار آزمایشی\""));
    fields.push(("agree", "1".to_owned()));
    fields.push(("from", "search".to_owned()));

    // What a visitor posts as the server's own fields is not used.
    let chosen = "a".repeat(48);
    let mut tampered = fields.clone();
    tampered.push(("token", chosen.clone()));
    tampered.push(("token_hash", "b".repeat(64)));
    tampered.push(("key_hash", "c".repeat(64)));
    tampered.push(("next", "https://example.org/".to_owned()));
    let (status, location, body) = post(&t, &action, &tampered).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    let to = location.unwrap();
    let token = to
        .strip_prefix("/orders/")
        .and_then(|rest| rest.strip_suffix("?placed=1"))
        .unwrap_or_else(|| panic!("{to}"))
        .to_owned();
    assert_eq!(token.len(), 48);
    assert_ne!(token, chosen);
    assert_eq!(
        get(&t, &format!("/orders/{chosen}")).await.0,
        StatusCode::NOT_FOUND
    );
    let row = order_rows(&t).await.remove(0);
    assert_ne!(row["token_hash"], "b".repeat(64));
    assert_ne!(row["key_hash"], "c".repeat(64));

    // The landing: placed, the card, what to do, keep the address.
    let (status, placed) = private(&t, &to).await;
    assert_eq!(status, StatusCode::OK);
    for words in [
        "سفارش شما ثبت شد.",
        "۱۰۰۱",
        CARD_LATER,
        "همین نشانی نشان داده می‌شود",
        "با شمارهٔ سفارش به فروشگاه زنگ بزنید",
        "تماس می‌گیریم.",
    ] {
        assert!(placed.contains(words), "{words}: {placed}");
    }
    assert!(placed.contains(&format!("/orders/{token}</bdi>")));
    assert!(placed.contains(NOINDEX) && placed.contains(REFERRER));

    // The same form again lands on the same order; nothing new is stored.
    let (status, again, body) = post(&t, &action, &fields).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    assert_eq!(again.as_deref(), Some(to.as_str()));
    // With anything changed it reveals nothing.
    let mut other = fields.clone();
    other.iter_mut().find(|(k, _)| *k == "city").unwrap().1 = "مرودشت".to_owned();
    let (status, location, body) = post(&t, &action, &other).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(location, None);
    assert!(body.contains("پیش‌تر فرستاده شده است"), "{body}");
    assert!(!body.contains(&token) && !body.contains("/orders/") && !body.contains("۱۰۰۱"));
    // Neither does the form's own address, which Back returns to: it holds
    // the same key, so the same words typed again are the same send.
    let (_, form) = private(&t, &action).await;
    assert_eq!(
        after(&form, "name=\"key\" value=\""),
        fields.iter().find(|(k, _)| *k == "key").unwrap().1
    );
    assert!(!form.contains(&token) && !form.contains("/orders/") && !form.contains("۱۰۰۱"));
    assert_eq!(order_rows(&t).await.len(), 1);

    let (status, order) = private(&t, &format!("/orders/{token}")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(order.contains("••••••••۵۶۷"), "the mobile masked: {order}");
    assert!(!order.contains("سفارش شما ثبت شد."));
    for hidden in ["خریدار آزمایشی", "خیابان نمونه", "09121234567", "۰۹۱۲"]
    {
        assert!(!order.contains(hidden), "{hidden}");
    }

    let claim = format!("/orders/{token}");
    // The store confirms it: now the buyer sees the card and may say so.
    let id: String = sqlx::query_scalar("SELECT id FROM shop_shop_order")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    moved(
        &t,
        "shop_order.set_state",
        &id,
        json!({"state": "confirmed"}),
    )
    .await;
    let (_, body) = private(&t, &claim).await;
    assert!(body.contains("6037 9975 9999 9993"), "{body}");
    let (status, _, bad) = post(&t, &claim, &[("digits", "1".to_owned())]).await;
    assert_eq!(status, StatusCode::OK, "{bad}");
    assert!(bad.contains("id=\"pay-digits-error\""), "{bad}");
    // A whole card number is refused, with a sentence that says what to type.
    let (status, _, card) = post(&t, &claim, &[("digits", "6037 9975 9999 9993".to_owned())]).await;
    assert_eq!(status, StatusCode::OK);
    assert!(card.contains("نه کل شمارهٔ کارت"), "{card}");
    let (status, location, _) = post(
        &t,
        &claim,
        &[("digits", "4321".to_owned()), ("from", "search".to_owned())],
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    // A second click, or Back and send again: answered the same, one claim.
    let (status, second, body) = post(&t, &claim, &[("digits", "۴۳ ۲۱".to_owned())]).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    assert_eq!(second, location);
    let claims: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM shop_shop_payment_claim")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(claims, 1);
    let causes: Vec<Option<String>> =
        sqlx::query_scalar("SELECT cause FROM event_log WHERE event = 'shop_order.created'")
            .fetch_all(&t.state.pool)
            .await
            .unwrap();
    // Sent through a marked link, and saying nothing of it: only the listed say.
    assert_eq!(causes, [None]);
    let causes: Vec<Option<String>> = sqlx::query_scalar(
        "SELECT cause FROM event_log WHERE event = 'shop_payment_claim.created'",
    )
    .fetch_all(&t.state.pool)
    .await
    .unwrap();
    assert_eq!(causes, [None]);
    let (_, claimed) = private(&t, &location.unwrap()).await;
    assert!(claimed.contains("در انتظار بررسی"), "{claimed}");

    // The owner's list; the token is in no table, export or event.
    let row = order_rows(&t).await.remove(0);
    assert_eq!(row["total_rial"], 5_600_000);
    assert_eq!(row["payment_state"], "claimed");
    assert_eq!(holding(&t, &token).await, Vec::<String>::new());
    for (table, held) in [
        ("shop_shop_order", "شیراز"),
        ("shop_shop_payment_claim", "4321"),
    ] {
        let csv = export(&t, table).await;
        assert!(csv.contains(held), "the export has the rows: {csv}");
        assert!(!csv.contains(&token), "{table}: {csv}");
    }

    // No address of these pages is in the sitemap.
    let (_, sitemap) = get(&t, "/sitemap.xml").await;
    for part in ["/cart", "/checkout", "/orders"] {
        assert!(!sitemap.contains(part), "{part}: {sitemap}");
    }
    for uri in [
        "/orders/abc".to_owned(),
        format!("/orders/{}", "0".repeat(48)),
        "/checkout/abc/case:1".to_owned(),
    ] {
        assert_eq!(private(&t, &uri).await.0, StatusCode::NOT_FOUND, "{uri}");
    }
}

#[tokio::test]
async fn the_sum_is_the_same_in_the_cart_at_checkout_and_on_the_order() {
    let t = setup(true).await;
    for (name, price, position) in [("حضوری", 0, 2), ("پست", 900_000, 3)] {
        run(
            &t,
            "shop_delivery_method.create",
            json!({"name": name, "price_rial": price, "position": position, "active": true}),
        )
        .await;
    }
    let methods: Vec<(String, String)> =
        sqlx::query_as("SELECT id, json_extract(data, '$.name') FROM shop_shop_delivery_method")
            .fetch_all(&t.state.pool)
            .await
            .unwrap();
    assert_eq!(methods.len(), 3);
    // 2 x 250,000 toman, and each way's price.
    for (id, name) in methods {
        let sum = match name.as_str() {
            "پیک" => "۵۶۰٬۰۰۰ تومان",
            "پست" => "۵۹۰٬۰۰۰ تومان",
            _ => "۵۰۰٬۰۰۰ تومان",
        };
        // The label of the choice, in the cart and at checkout: what this
        // way of delivery costs, not the total.
        let postage = match name.as_str() {
            "پیک" => "۶۰٬۰۰۰ تومان",
            "پست" => "۹۰٬۰۰۰ تومان",
            _ => "رایگان",
        };
        let label = format!("<span>{name}</span><strong>{postage}</strong>");
        let (_, cart) = private(&t, &format!("/cart?items=case:2&delivery={id}")).await;
        assert!(cart.contains(&label), "{name}: {cart}");
        assert!(cart.contains(&format!("<dd>{sum}</dd>")), "{name}: {cart}");
        let at = form_address(&t, &format!("/checkout?items=case:2&delivery={id}")).await;
        let (_, checkout) = private(&t, &at).await;
        assert!(checkout.contains(&label), "{name}: {checkout}");
        assert!(
            checkout.contains(&format!("«{name}»</dt><dd>{sum}</dd>")),
            "{name}"
        );

        let (action, mut fields) = filled(&t, "case:2").await;
        fields.iter_mut().find(|(k, _)| *k == "delivery").unwrap().1 = id;
        fields.push(("agree", "1".to_owned()));
        let (status, location, body) = post(&t, &action, &fields).await;
        assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
        let (_, order) = private(&t, &location.unwrap()).await;
        assert!(
            order.contains(&format!("<dd>{sum}</dd>")),
            "{name}: {order}"
        );
    }
}

/// A price or a delivery price that changed while the form was open: the
/// buyer is shown the new total and sends the form again.
#[tokio::test]
async fn a_changed_price_is_confirmed_by_the_buyer_first() {
    let t = setup(true).await;
    for (table, command_name, price, total) in [
        (
            "shop_shop_product",
            "shop_product.update",
            3_000_000,
            "۶۶۰٬۰۰۰ تومان",
        ),
        (
            "shop_shop_delivery_method",
            "shop_delivery_method.update",
            800_000,
            "۶۸۰٬۰۰۰ تومان",
        ),
    ] {
        let (action, mut fields) = filled(&t, "case:2").await;
        fields.push(("agree", "1".to_owned()));
        let before = order_rows(&t).await.len();
        let (id, data, version): (String, String, i64) = sqlx::query_as(sqlx::AssertSqlSafe(
            format!("SELECT id, data, version FROM {table}"),
        ))
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
        let mut data: Value = serde_json::from_str(&data).unwrap();
        data["price_rial"] = json!(price);
        command(
            &t,
            command_name,
            json!({"id": id, "data": data, "version": version}),
        )
        .await;

        let (status, location, body) = post(&t, &action, &fields).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(location, None);
        assert!(body.contains("سفارش ثبت نشد"), "{body}");
        assert!(
            body.contains(&format!("<strong>{total}</strong></span></p>")),
            "{body}"
        );
        assert!(body.contains("value=\"خریدار آزمایشی\""));
        assert_eq!(order_rows(&t).await.len(), before);

        fields.iter_mut().find(|(k, _)| *k == "quoted").unwrap().1 =
            after(&body, "name=\"quoted\" value=\"").to_owned();
        let (status, _, body) = post(&t, &action, &fields).await;
        assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
        assert_eq!(order_rows(&t).await.len(), before + 1);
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

async fn command(t: &T, name: &str, input: serde_json::Value) {
    t.state
        .commands
        .run(&t.admin, name, input)
        .await
        .unwrap_or_else(|e| panic!("{name}: {e:?}"));
}

/// The kernel's sweep deletes whole rows of a type with a retention period,
/// and one line of the order's definition keeps it off orders
/// (`RETENTION_WHERE`). What stays, what goes and when.
#[tokio::test]
async fn an_old_order_outlives_the_kernels_sweep_and_loses_only_the_buyer() {
    let t = setup(true).await;
    let delivery: String = sqlx::query_scalar("SELECT id FROM shop_shop_delivery_method")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    for _ in 0..3 {
        run(
            &t,
            "shop_order.create",
            json!({"items": "case:1", "delivery": delivery, "payment_method": "card",
                "name": "خریدار نمونه", "mobile": "09120000000", "province": "فارس",
                "city": "شیراز", "address": "نشانی نمونه", "agree": "1"}),
        )
        .await;
    }
    let ids: Vec<String> = sqlx::query_scalar("SELECT id FROM shop_shop_order ORDER BY id")
        .fetch_all(&t.state.pool)
        .await
        .unwrap();
    // One delivered, one cancelled, one still open; all placed three years ago.
    let mut seen = "new";
    for state in ["confirmed", "packed", "sent", "delivered"] {
        command(
            &t,
            "shop_order.set_state",
            json!({"id": ids[0], "state": state, "seen_state": seen, "seen_payment": "unpaid"}),
        )
        .await;
        seen = state;
    }
    command(
        &t,
        "shop_order.cancel",
        json!({"id": ids[1], "reason": "پشیمان شد", "seen_state": "new", "seen_payment": "unpaid"}),
    )
    .await;
    sqlx::query(
        "UPDATE shop_shop_order
         SET created_at = '2023-01-01T00:00:00.000Z', updated_at = '2023-01-01T00:00:00.000Z'",
    )
    .execute(&t.state.pool)
    .await
    .unwrap();
    let rows = async || -> Vec<(String, serde_json::Value)> {
        let rows: Vec<(String, String)> =
            sqlx::query_as("SELECT id, data FROM shop_shop_order ORDER BY id")
                .fetch_all(&t.state.pool)
                .await
                .unwrap();
        rows.into_iter()
            .map(|(id, data)| (id, serde_json::from_str(&data).unwrap()))
            .collect()
    };
    let before = rows().await;

    karb_core::retention::sweep(
        &t.state.pool,
        &t.state.modules.retained_entities(),
        t.state.clock.clone(),
    )
    .await
    .unwrap();
    assert_eq!(rows().await, before, "the sweep takes no order");

    // The daily job is scheduled, and keeps everything while no period is set.
    let jobs = t.state.modules.jobs();
    assert!(
        jobs.iter()
            .any(|(_, j)| j.command == "shop_order.retention" && j.every.as_secs() == 86_400)
    );
    command(&t, "shop_order.retention", json!({})).await;
    assert_eq!(rows().await, before, "no period, nothing blanked");
    let (id, version, data): (String, i64, String) =
        sqlx::query_as("SELECT id, version, data FROM shop_shop_settings")
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
    let mut data: serde_json::Value = serde_json::from_str(&data).unwrap();
    data["blank_after_days"] = json!(365);
    let input = json!({"id": id, "version": version, "data": data});
    command(&t, "shop_settings.update", input).await;
    command(&t, "shop_order.retention", json!({})).await;
    let after = rows().await;
    assert_eq!(after.len(), 3);
    for ((id, old), (_, new)) in before.iter().zip(&after) {
        for kept in [
            "number",
            "lines",
            "items_rial",
            "delivery_rial",
            "total_rial",
            "state",
        ] {
            assert_eq!(new[kept], old[kept], "{kept}");
        }
        if id == &ids[2] {
            assert_eq!(new, old, "an open order is not touched");
        } else {
            let text = new.to_string();
            for gone in ["خریدار نمونه", "09120000000", "نشانی نمونه"] {
                assert!(!text.contains(gone), "{gone}");
            }
        }
    }
}

/// Places one card order as a buyer: its id and its page's address.
async fn placed_order(t: &T) -> (String, String) {
    let known: Vec<String> = sqlx::query_scalar("SELECT id FROM shop_shop_order")
        .fetch_all(&t.state.pool)
        .await
        .unwrap();
    let (action, mut fields) = filled(t, "case:1").await;
    fields.push(("agree", "1".to_owned()));
    let (status, location, body) = post(t, &action, &fields).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    let ids: Vec<String> = sqlx::query_scalar("SELECT id FROM shop_shop_order")
        .fetch_all(&t.state.pool)
        .await
        .unwrap();
    let id = ids.into_iter().find(|i| !known.contains(i)).unwrap();
    let page = location.unwrap().replace("?placed=1", "");
    (id, page)
}

/// Runs an order command as the owner does, with what the order now shows.
async fn moved(t: &T, command: &str, id: &str, mut input: Value) {
    let (state, payment): (String, String) = sqlx::query_as(
        "SELECT json_extract(data, '$.state'), json_extract(data, '$.payment_state')
         FROM shop_shop_order WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&t.state.pool)
    .await
    .unwrap();
    input["id"] = json!(id);
    input["seen_state"] = json!(state);
    input["seen_payment"] = json!(payment);
    t.state
        .commands
        .run(&t.admin, command, input)
        .await
        .unwrap_or_else(|e| panic!("{command}: {e:?}"));
}

async fn paid(t: &T, id: &str) {
    moved(t, "shop_order.confirm_payment", id, json!({})).await;
}

async fn cancelled(t: &T, id: &str) {
    moved(t, "shop_order.cancel", id, json!({"reason": "تمام شد"})).await;
}

const WILL_RETURN: &str = "پول شما برگردانده می‌شود";
const RETURNED: &str = "پول شما برگردانده شد";

#[tokio::test]
async fn the_buyer_is_told_about_their_money_after_a_cancel() {
    let t = setup(true).await;
    let (id, page) = placed_order(&t).await;
    cancelled(&t, &id).await;
    let (_, body) = private(&t, &page).await;
    assert!(
        !body.contains(WILL_RETURN) && !body.contains(RETURNED),
        "{body}"
    );

    let (id, page) = placed_order(&t).await;
    paid(&t, &id).await;
    let (_, body) = private(&t, &page).await;
    assert!(!body.contains(WILL_RETURN), "an open order: {body}");
    cancelled(&t, &id).await;
    let (_, body) = private(&t, &page).await;
    assert!(
        body.contains(WILL_RETURN) && !body.contains(RETURNED),
        "{body}"
    );
    let today: String = sqlx::query_scalar("SELECT date('now')")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    let input = json!({"outcome": "returned", "day": today});
    moved(&t, "shop_order.close_money", &id, input).await;
    let (_, body) = private(&t, &page).await;
    assert!(
        body.contains(RETURNED) && !body.contains(WILL_RETURN),
        "{body}"
    );
    let said = &body[body.find(RETURNED).unwrap()..];
    let said = &said[..said.find("</p>").unwrap()];
    assert!(said.contains("۱۴۰"), "the Jalali day: {said}");
    assert!(!said.contains(&today), "{said}");

    // Said to have been paid, and nothing came: no claim about money.
    let (id, page) = placed_order(&t).await;
    moved(
        &t,
        "shop_order.set_state",
        &id,
        json!({"state": "confirmed"}),
    )
    .await;
    let (status, _, _) = post(&t, &page, &[("digits", "4321".to_owned())]).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    cancelled(&t, &id).await;
    let input = json!({"outcome": "nothing_arrived"});
    moved(&t, "shop_order.close_money", &id, input).await;
    let (_, body) = private(&t, &page).await;
    assert!(
        !body.contains(WILL_RETURN) && !body.contains(RETURNED),
        "{body}"
    );
}

#[tokio::test]
async fn an_order_not_yet_confirmed_says_stock_is_confirmed_first() {
    const STOCK: &str = "ابتدا موجودی را تأیید می‌کنیم";
    let t = setup(true).await;
    // To be paid at the door; a card order says it in the card's words.
    let (action, mut fields) = filled(&t, "case:1").await;
    fields.retain(|(k, _)| *k != "payment_method");
    fields.push(("payment_method", "on_delivery".to_owned()));
    fields.push(("agree", "1".to_owned()));
    let (_, location, body) = post(&t, &action, &fields).await;
    let page = location.expect(&body).replace("?placed=1", "");
    let id: String = sqlx::query_scalar("SELECT id FROM shop_shop_order")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    for uri in [format!("{page}?placed=1"), page.clone()] {
        let (_, body) = private(&t, &uri).await;
        assert_eq!(body.matches(STOCK).count(), 1, "{uri}: {body}");
    }
    moved(
        &t,
        "shop_order.set_state",
        &id,
        json!({"state": "confirmed"}),
    )
    .await;
    for uri in [format!("{page}?placed=1"), page] {
        let (_, body) = private(&t, &uri).await;
        assert!(!body.contains(STOCK), "{uri}: {body}");
    }
}
#[tokio::test]
async fn the_placed_notice_follows_how_and_whether_the_order_is_to_be_paid() {
    const AT_THE_DOOR: &str = "هنگام تحویل می‌دهید";
    const STOCK: &str = "ابتدا موجودی را تأیید می‌کنیم";
    let t = setup(true).await;
    let (id, page) = placed_order(&t).await;
    let placed = format!("{page}?placed=1");
    let (_, body) = private(&t, &placed).await;
    assert!(
        body.contains(CARD_LATER) && !body.contains(AT_THE_DOOR),
        "{body}"
    );
    paid(&t, &id).await;
    let (_, body) = private(&t, &placed).await;
    assert!(!body.contains(AT_THE_DOOR), "paid by card: {body}");
    moved(
        &t,
        "shop_order.set_state",
        &id,
        json!({"state": "confirmed"}),
    )
    .await;
    let (_, body) = private(&t, &placed).await;
    assert!(!body.contains(CARD_LATER), "confirmed: {body}");

    let (id, page) = placed_order(&t).await;
    cancelled(&t, &id).await;
    let (_, body) = private(&t, &format!("{page}?placed=1")).await;
    assert!(
        !body.contains(AT_THE_DOOR) && !body.contains(STOCK) && !body.contains(CARD_LATER),
        "{body}"
    );

    let (action, mut fields) = filled(&t, "case:1").await;
    fields.retain(|(k, _)| *k != "payment_method");
    fields.push(("payment_method", "on_delivery".to_owned()));
    fields.push(("agree", "1".to_owned()));
    let (_, location, body) = post(&t, &action, &fields).await;
    let (_, body) = private(&t, &location.expect(&body)).await;
    assert!(body.contains(STOCK) && body.contains(AT_THE_DOOR), "{body}");
}
#[tokio::test]
async fn an_open_order_stays_readable_with_the_shop_switched_off() {
    let t = setup(true).await;
    let (id, open) = placed_order(&t).await;
    moved(
        &t,
        "shop_order.set_state",
        &id,
        json!({"state": "confirmed"}),
    )
    .await;
    let (id, owed) = placed_order(&t).await;
    paid(&t, &id).await;
    cancelled(&t, &id).await;
    let (id, done) = placed_order(&t).await;
    for state in ["confirmed", "packed", "delivered"] {
        moved(&t, "shop_order.set_state", &id, json!({"state": state})).await;
    }
    let (id, gone) = placed_order(&t).await;
    cancelled(&t, &id).await;
    let (action, mut fields) = filled(&t, "case:1").await;
    fields.push(("agree", "1".to_owned()));
    let checkout = form_address(&t, "/checkout?items=case:1").await;

    let off = json!({"module": "shop", "enabled": false});
    t.state
        .commands
        .run(&t.admin, "modules.set_enabled", off)
        .await
        .unwrap();

    let (status, body) = private(&t, &open).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains("۱۰۰۱") && body.contains("6037 9975 9999 9993"));
    assert!(
        !body.contains("<form class=\"lead"),
        "no claim form: {body}"
    );
    let (status, body) = private(&t, &owed).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains(WILL_RETURN), "{body}");
    for uri in [
        done.as_str(),
        gone.as_str(),
        "/cart?items=case:1",
        "/checkout?items=case:1",
        &checkout,
        "/products/case",
    ] {
        assert_eq!(get(&t, uri).await.0, StatusCode::NOT_FOUND, "{uri}");
    }
    for (uri, fields) in [
        (action.as_str(), fields),
        (open.as_str(), vec![("digits", "4321".to_owned())]),
    ] {
        assert_eq!(
            post(&t, uri, &fields).await.0,
            StatusCode::NOT_FOUND,
            "{uri}"
        );
    }
    assert_eq!(order_rows(&t).await.len(), 4);
}

const CARD_LATER: &str = "اول موجودی را تأیید می‌کنیم. تا آن وقت پولی واریز نکنید؛ \
شمارهٔ کارت بعد از تأیید در همین صفحه می‌آید.";

#[tokio::test]
async fn the_card_is_shown_only_once_the_order_is_confirmed() {
    const CARD: &str = "6037 9975 9999 9993";
    const FORM: &str = "name=\"digits\"";
    let t = setup(true).await;
    let (id, page) = placed_order(&t).await;
    let placed = format!("{page}?placed=1");
    let (_, checkout) = get_checkout(&t).await;
    assert!(!checkout.contains(CARD), "{checkout}");
    assert!(checkout.contains("بعد از تأیید سفارش"), "{checkout}");
    for uri in [&page, &placed] {
        let (_, body) = private(&t, uri).await;
        assert_eq!(body.matches(CARD_LATER).count(), 1, "{uri}: {body}");
        assert!(
            !body.contains(CARD) && !body.contains(FORM),
            "{uri}: {body}"
        );
    }
    let (status, _, body) = post(&t, &page, &[("digits", "4321".to_owned())]).await;
    assert_ne!(status, StatusCode::SEE_OTHER, "{body}");
    let claims: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM shop_shop_payment_claim")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(claims, 0);

    moved(
        &t,
        "shop_order.set_state",
        &id,
        json!({"state": "confirmed"}),
    )
    .await;
    for uri in [&page, &placed] {
        let (_, body) = private(&t, uri).await;
        assert!(body.contains(CARD) && body.contains(FORM), "{uri}: {body}");
        assert!(!body.contains(CARD_LATER), "{uri}: {body}");
    }
    let (status, _, body) = post(&t, &page, &[("digits", "4321".to_owned())]).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    paid(&t, &id).await;
    let (_, body) = private(&t, &page).await;
    assert!(!body.contains(CARD) && !body.contains(FORM), "paid: {body}");
}

/// The order form of one `case`, as `/checkout` sends a buyer to it.
async fn get_checkout(t: &T) -> (StatusCode, String) {
    let at = form_address(t, "/checkout?items=case:1").await;
    private(t, &at).await
}

#[tokio::test]
async fn a_purchase_request_is_kept_by_the_shop_s_period() {
    let t = setup(true).await;
    let input = json!({"name": "خریدار نمونه", "phone": "09700000101"});
    let old = run(&t, "shop_request.create", input.clone()).await;
    let new = run(&t, "shop_request.create", input).await;
    sqlx::query(
        "UPDATE shop_shop_request SET created_at = '2020-01-01T00:00:00.000Z' WHERE id = ?",
    )
    .bind(&old)
    .execute(&t.state.pool)
    .await
    .unwrap();
    let sweep = async || -> Vec<String> {
        karb_core::retention::sweep(
            &t.state.pool,
            &t.state.modules.retained_entities(),
            t.state.clock.clone(),
        )
        .await
        .unwrap();
        sqlx::query_scalar("SELECT id FROM shop_shop_request ORDER BY id")
            .fetch_all(&t.state.pool)
            .await
            .unwrap()
    };
    let mut both = vec![old.clone(), new.clone()];
    both.sort();
    assert_eq!(sweep().await, both, "no period: the owner removes them");
    let (id, version, data): (String, i64, String) =
        sqlx::query_as("SELECT id, version, data FROM shop_shop_settings")
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
    let mut data: serde_json::Value = serde_json::from_str(&data).unwrap();
    data["blank_after_days"] = json!(90);
    let input = json!({"id": id, "version": version, "data": data});
    t.state
        .commands
        .run(&t.admin, "shop_settings.update", input)
        .await
        .unwrap();
    assert_eq!(sweep().await, [new]);
}

/// A privacy page is a text the owner keeps: for a shop it says both ways a
/// purchase request may be kept, and promises no fixed time for one.
#[test]
fn a_shop_pack_s_privacy_text_says_how_long_a_purchase_request_is_kept() {
    const SENTENCE: &str = "درخواست خرید از فروشگاه جداست: تا وقتی صاحب سایت آن را پاک کند نگه \
داشته می‌شود، مگر این‌که برای فروشگاه دوره‌ای برای پاک کردن تعیین کرده باشد.";
    let packs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let mut shops = 0;
    let dirs = std::fs::read_dir(packs).unwrap().map(|e| e.unwrap().path());
    for dir in dirs.filter(|d| d.join("pack.json").is_file()) {
        let text = std::fs::read_to_string(dir.join("pack.json")).unwrap();
        let pack: Value = serde_json::from_str(&text).unwrap();
        let shop = pack["modules"].as_array().unwrap().contains(&json!("shop"));
        shops += usize::from(shop);
        assert_eq!(text.contains(SENTENCE), shop, "{}", pack["id"]);
    }
    assert_eq!(shops, 4);
}

/// Each way of delivery shows its own price; the total stands below the
/// form's fields, one row per way so that it follows the choice with no
/// script, and the form still posts totals.
#[tokio::test]
async fn a_delivery_choice_shows_its_price_and_the_total_stands_once() {
    let t = setup(true).await;
    run(
        &t,
        "shop_delivery_method.create",
        json!({"name": "پست", "price_rial": 900_000, "position": 2, "active": true}),
    )
    .await;
    let (_, page) = get_checkout(&t).await;
    for (name, postage, total) in [
        ("پیک", "۶۰٬۰۰۰ تومان", "۳۱۰٬۰۰۰ تومان"),
        ("پست", "۹۰٬۰۰۰ تومان", "۳۴۰٬۰۰۰ تومان"),
    ] {
        assert!(
            page.contains(&format!("<span>{name}</span><strong>{postage}</strong>")),
            "{page}"
        );
        assert_eq!(page.matches(total).count(), 1, "{total}: {page}");
        assert!(page.contains(&format!("«{name}»</dt><dd>{total}</dd>")));
    }
    // With `:has`, only the checked way's total is drawn.
    assert!(page.contains(".shop-checkout .shop-way-total { display: none; }"));
    assert!(page.contains(":checked)"), "{page}");
    let quoted = after(&page, "name=\"quoted\" value=\"");
    assert!(
        quoted.contains("=3100000;") && quoted.contains("=3400000;"),
        "{quoted}"
    );
}

/// A number that is not a card's is never shown to a buyer, whatever the
/// settings row holds.
#[tokio::test]
async fn only_a_real_card_number_is_shown() {
    let t = setup(true).await;
    let (id, page) = placed_order(&t).await;
    moved(
        &t,
        "shop_order.set_state",
        &id,
        json!({"state": "confirmed"}),
    )
    .await;
    for number in ["1234", "0000 0000 0000 0000", "کارت نداریم"] {
        sqlx::query("UPDATE shop_shop_settings SET data = json_set(data, '$.card_number', ?)")
            .bind(number)
            .execute(&t.state.pool)
            .await
            .unwrap();
        for uri in [page.clone(), format!("{page}?placed=1")] {
            let (_, body) = private(&t, &uri).await;
            // The order's random address may hold four digits by chance.
            let body = body.replace(page.trim_start_matches("/orders/"), "");
            assert!(!body.contains(number), "{uri}: {body}");
            assert!(!body.contains("shop-card-number\">"), "{uri}: {body}");
            assert!(!body.contains("name=\"digits\""), "{uri}: {body}");
        }
    }
}

/// A published product with no category is on sale like any other: listed,
/// with its own page, in the sitemap, and it can be ordered.
#[tokio::test]
async fn a_published_product_without_a_category_is_on_sale() {
    let t = setup(true).await;
    sqlx::query("UPDATE shop_shop_product SET data = json_set(data, '$.category', '')")
        .execute(&t.state.pool)
        .await
        .unwrap();
    let (status, list) = get(&t, "/products").await;
    assert_eq!(status, StatusCode::OK);
    assert!(list.contains("href=\"/products/case\""), "{list}");
    let (status, page) = get(&t, "/products/case").await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert!(page.contains("action=\"/checkout\""), "{page}");
    assert!(!page.contains("?category=\""), "{page}");
    let (_, sitemap) = get(&t, "/sitemap.xml").await;
    assert!(sitemap.contains("/products/case</loc>"), "{sitemap}");
    let (_, cart) = private(&t, "/cart?items=case:1").await;
    assert!(cart.contains("قاب سیلیکونی"), "{cart}");
    placed_order(&t).await;

    // A hidden category still hides its products.
    let category: String = sqlx::query_scalar("SELECT id FROM shop_shop_category")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    sqlx::query("UPDATE shop_shop_product SET data = json_set(data, '$.category', ?)")
        .bind(&category)
        .execute(&t.state.pool)
        .await
        .unwrap();
    // In a shown category (the one a product without its own may be put
    // in) it is on sale too.
    sqlx::query("UPDATE shop_shop_category SET data = json_set(data, '$.name', 'سایر کالاها')")
        .execute(&t.state.pool)
        .await
        .unwrap();
    let (_, list) = get(&t, "/products").await;
    assert!(list.contains("href=\"/products/case\""), "{list}");
    sqlx::query(
        "UPDATE shop_shop_category SET data = json_set(data, '$.published', json('false'))",
    )
    .execute(&t.state.pool)
    .await
    .unwrap();
    let (_, list) = get(&t, "/products").await;
    assert!(!list.contains("href=\"/products/case\""), "{list}");
    assert_eq!(get(&t, "/products/case").await.0, StatusCode::NOT_FOUND);
}

const PENDING: &str = "هزینهٔ ارسال در این مبلغ نیست";

/// Whether an input of `name` is drawn already checked.
fn preselected(page: &str, name: &str) -> bool {
    page.split('<')
        .filter(|tag| tag.starts_with("input ") && tag.contains(&format!("name=\"{name}\"")))
        .any(|tag| tag.split('>').next().unwrap().contains(" checked"))
}

async fn second_way(t: &T) -> String {
    run(
        t,
        "shop_delivery_method.create",
        json!({"name": "پست", "price_rial": 900_000, "position": 2, "active": true}),
    )
    .await
}

#[tokio::test]
async fn the_only_way_to_deliver_is_chosen_already() {
    let t = setup(true).await;
    let (_, page) = get_checkout(&t).await;
    assert!(preselected(&page, "delivery"), "{page}");
    assert!(!page.contains(PENDING), "{page}");
    // Two ways to pay: the buyer says which.
    assert!(!preselected(&page, "payment_method"), "{page}");
}

#[tokio::test]
async fn with_several_ways_the_buyer_chooses_and_the_total_says_so() {
    let t = setup(true).await;
    let post_id = second_way(&t).await;
    let (_, page) = get_checkout(&t).await;
    assert!(!preselected(&page, "delivery"), "{page}");
    assert!(page.contains(PENDING), "{page}");
    let (_, cart) = private(&t, "/cart?items=case:2").await;
    assert!(!cart.contains("\" aria-current=\"true\">"), "{cart}");
    assert!(cart.contains(PENDING), "{cart}");
    assert!(!cart.contains("۵۶۰٬۰۰۰ تومان"), "no total yet: {cart}");
    assert!(cart.contains("/checkout?items=case:2\""), "{cart}");

    // Chosen in the cart: kept at checkout.
    let at = form_address(&t, &format!("/checkout?items=case:2&delivery={post_id}")).await;
    let (_, chosen) = private(&t, &at).await;
    assert!(
        chosen.contains(&format!("value=\"{post_id}\" required checked")),
        "{chosen}"
    );
    assert!(!chosen.contains(PENDING), "{chosen}");
}

/// A send without a way of delivery or of payment places nothing: the form
/// comes back at the choice with everything typed.
#[tokio::test]
async fn a_send_without_a_choice_returns_to_it_with_what_was_typed() {
    let t = setup(true).await;
    second_way(&t).await;
    for (missing, said) in [
        ("delivery", "یک روش ارسال انتخاب کنید"),
        ("payment_method", "یک روش پرداخت انتخاب کنید"),
    ] {
        let (action, mut fields) = filled(&t, "case:1").await;
        fields.retain(|(k, _)| *k != missing);
        fields.push(("agree", "1".to_owned()));
        let (status, location, body) = post(&t, &action, &fields).await;
        assert_eq!(
            (status, location),
            (StatusCode::OK, None),
            "{missing}: {body}"
        );
        assert!(body.contains(said), "{missing}: {body}");
        for kept in ["خریدار آزمایشی", "09121234567", "خیابان نمونه", "شیراز"]
        {
            assert!(body.contains(kept), "{missing}: {kept}");
        }
        assert!(!preselected(&body, missing), "{missing}: {body}");
    }
    assert!(order_rows(&t).await.is_empty());
}

const TOO_MANY: &str = "تلاش‌ها زیاد بود";
/// One address shared by many buyers, as on a mobile network.
const SHARED: u8 = 200;

/// Sends the order form for `items` from the shared address.
async fn order_from_shared(t: &T, items: &str, mobile: &str) -> (StatusCode, String) {
    let (action, mut fields) = filled(t, items).await;
    fields.push(("agree", "1".to_owned()));
    fields.iter_mut().find(|(k, _)| *k == "mobile").unwrap().1 = mobile.to_owned();
    let (status, _, body) = post_from(t, SHARED, &action, &fields).await;
    (status, body)
}

const MOBILE: &str = "09121234567";

#[tokio::test]
async fn a_refused_send_keeps_what_was_typed_and_counts_as_no_order() {
    let t = setup(true).await;
    // A mistyped mobile, again and again: nothing is used up.
    for _ in 0..8 {
        let (status, body) = order_from_shared(&t, "case:1", "0912").await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    // Five orders of one cart, then that cart waits.
    for _ in 0..5 {
        let (status, body) = order_from_shared(&t, "case:1", MOBILE).await;
        assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    }
    let (status, body) = order_from_shared(&t, "case:1", MOBILE).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
    assert!(body.contains(TOO_MANY), "{body}");
    for kept in ["خریدار آزمایشی", MOBILE, "خیابان نمونه", "شیراز"] {
        assert!(body.contains(kept), "{kept}: {body}");
    }
    assert_eq!(order_rows(&t).await.len(), 5);
    // Another cart behind the same address is another buyer's.
    let (status, body) = order_from_shared(&t, "case:2", MOBILE).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
}

#[tokio::test]
async fn one_address_has_a_bound_whatever_the_cart() {
    let t = setup(true).await;
    for qty in 1..=20 {
        let (status, body) = order_from_shared(&t, &format!("case:{qty}"), MOBILE).await;
        assert_eq!(status, StatusCode::SEE_OTHER, "{qty}: {body}");
    }
    let (status, body) = order_from_shared(&t, "case:1", MOBILE).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
    assert_eq!(order_rows(&t).await.len(), 20);

    // Saying that an order was paid is no new order.
    let id: String = sqlx::query_scalar("SELECT id FROM shop_shop_order LIMIT 1")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    moved(
        &t,
        "shop_order.set_state",
        &id,
        json!({"state": "confirmed"}),
    )
    .await;
    let (action, mut fields) = filled(&t, "case:1").await;
    fields.push(("agree", "1".to_owned()));
    let (_, location, body) = post(&t, &action, &fields).await;
    let page = location.expect(&body).replace("?placed=1", "");
    let id: String = sqlx::query_scalar(
        "SELECT id FROM shop_shop_order ORDER BY json_extract(data, '$.number') DESC LIMIT 1",
    )
    .fetch_one(&t.state.pool)
    .await
    .unwrap();
    moved(
        &t,
        "shop_order.set_state",
        &id,
        json!({"state": "confirmed"}),
    )
    .await;
    let (status, _, body) = post_from(&t, SHARED, &page, &[("digits", "4321".to_owned())]).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
}

#[tokio::test]
async fn sends_from_one_address_are_bounded_even_when_all_are_refused() {
    let t = setup(true).await;
    let (action, fields) = filled(&t, "case:1").await;
    for n in 0..60 {
        let (status, _, body) = post_from(&t, SHARED, &action, &fields).await;
        assert_eq!(status, StatusCode::OK, "{n}: {body}");
    }
    let (status, _, body) = post_from(&t, SHARED, &action, &fields).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
    assert!(body.contains("خیابان نمونه"), "{body}");
}

async fn stock(t: &T, slug: &str, on: bool) {
    let sql = "UPDATE shop_shop_product SET data = json_set(data, '$.in_stock', json(?))
               WHERE json_extract(data, '$.slug') = ?";
    sqlx::query(sql)
        .bind(if on { "true" } else { "false" })
        .bind(slug)
        .execute(&t.state.pool)
        .await
        .unwrap();
}

/// Sold out while the form was open: the buyer is told which product, keeps
/// the rest of the cart and what they typed, and has a way to the products.
#[tokio::test]
async fn a_product_sold_out_at_checkout_is_named_and_the_rest_is_kept() {
    let t = setup(true).await;
    let category: String = sqlx::query_scalar("SELECT id FROM shop_shop_category")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    run(
        &t,
        "shop_product.create",
        json!({"name": "شارژر دیواری", "slug": "charger", "code": "C2", "category": category,
            "price_rial": 4_000_000, "in_stock": true, "photos": [], "description": "",
            "attributes": [], "published": true}),
    )
    .await;
    let (action, mut fields) = filled(&t, "case:1,charger:1").await;
    fields.push(("agree", "1".to_owned()));
    stock(&t, "charger", false).await;

    let (status, _, body) = post(&t, &action, &fields).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let alert = &body[body.find("role=\"alert\"").expect(&body)..];
    let alert = &alert[..alert.find("</div>").unwrap()];
    assert!(alert.contains("شارژر دیواری"), "{alert}");
    assert!(!alert.contains("قاب سیلیکونی"), "{alert}");
    assert!(alert.contains("href=\"/products\""), "{alert}");
    assert!(body.contains("name=\"items\" value=\"case:1\""), "{body}");
    for kept in ["خریدار آزمایشی", "09121234567", "خیابان نمونه", "شیراز"]
    {
        assert!(body.contains(kept), "{kept}");
    }
    // Sent again as the page now stands: the rest is ordered.
    for field in ["items", "quoted"] {
        fields.iter_mut().find(|(k, _)| *k == field).unwrap().1 =
            after(&body, &format!("name=\"{field}\" value=\"")).to_owned();
    }
    let (status, _, body) = post(&t, &action, &fields).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    assert_eq!(order_rows(&t).await[0]["lines"][0]["slug"], "case");

    // Nothing left to buy: what was typed still stands, with no total.
    let (action, mut fields) = filled(&t, "case:1").await;
    fields.push(("agree", "1".to_owned()));
    stock(&t, "case", false).await;
    let (status, _, body) = post(&t, &action, &fields).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains("قاب سیلیکونی"), "{body}");
    assert!(body.contains("value=\"خریدار آزمایشی\""), "{body}");
    assert!(body.contains("href=\"/products\""), "{body}");
    assert!(!body.contains("type=\"submit\">ثبت سفارش"), "{body}");
}

async fn page(t: &T, slug: &str) {
    run(
        t,
        "page.create",
        json!({"slug": slug, "title": "دربارهٔ ما", "published": true,
            "doc": {"sections": [{"blocks": [
                {"id": "a", "type": "text", "props": {"markdown": "سلام"}}]}]}}),
    )
    .await;
}

const SHOP_LINK: &str = "href=\"/products\"";

/// A new site: the menu leads to the store as soon as a product is on sale,
/// and every page can show the cart. A menu the owner wrote is left as it is.
#[tokio::test]
async fn a_new_site_leads_to_its_store_and_its_cart() {
    let t = setup(true).await;
    page(&t, "about").await;
    let (_, body) = get(&t, "/about").await;
    assert!(
        body.contains(SHOP_LINK) && body.contains(">محصولات</a>"),
        "{body}"
    );
    assert_eq!(body.matches("<script data-shop-cart").count(), 1, "{body}");
    // Once on the store's own pages too.
    let (action, mut fields) = filled(&t, "case:1").await;
    let (_, _, again) = post(&t, &action, &fields).await;
    fields.push(("agree", "1".to_owned()));
    let (_, location, _) = post(&t, &action, &fields).await;
    let (_, placed) = private(&t, &location.unwrap()).await;
    let (_, list) = get(&t, "/products").await;
    let (_, product) = get(&t, "/products/case").await;
    let (_, cart) = private(&t, "/cart?items=case:1").await;
    for body in [again, placed, list, product, cart] {
        assert_eq!(body.matches("<script data-shop-cart").count(), 1, "{body}");
    }

    // The owner's own menu.
    command(
        &t,
        "settings.update",
        json!({"group": "chrome", "version": 0,
            "value": {"menu": [{"label": "خانه", "href": "/"}]}}),
    )
    .await;
    let (_, body) = get(&t, "/about").await;
    assert!(!body.contains(SHOP_LINK), "{body}");

    // Nothing on sale, nothing to lead to.
    let t = setup(false).await;
    page(&t, "about").await;
    let (_, body) = get(&t, "/about").await;
    assert!(body.contains(SHOP_LINK), "on sale, ordering or not: {body}");
    assert!(!body.contains("data-shop-cart"), "{body}");
    sqlx::query("UPDATE shop_shop_product SET data = json_set(data, '$.published', json('false'))")
        .execute(&t.state.pool)
        .await
        .unwrap();
    let (_, body) = get(&t, "/about").await;
    assert!(!body.contains(SHOP_LINK), "{body}");
}

/// The order's page shows its own address in full, as text a buyer can
/// select, and says what appears there; copying is an addition.
#[tokio::test]
async fn the_order_page_shows_its_full_address() {
    let t = setup(true).await;
    let origin = t
        .state
        .config
        .base_url
        .as_str()
        .trim_end_matches('/')
        .to_owned();
    let (_, page) = placed_order(&t).await;
    let full = format!(">{origin}{page}</bdi>");
    for uri in [page.clone(), format!("{page}?placed=1")] {
        let (_, body) = private(&t, &uri).await;
        assert_eq!(body.matches(&full).count(), 1, "{uri}: {body}");
        assert!(
            body.contains("شمارهٔ کارت و وضعیت سفارش در همین نشانی"),
            "{body}"
        );
        assert!(body.contains("data-copy hidden"), "{uri}: {body}");
    }
    // Paid at the door: there is no card to speak of.
    let (action, mut fields) = filled(&t, "case:1").await;
    fields.retain(|(k, _)| *k != "payment_method");
    fields.push(("payment_method", "on_delivery".to_owned()));
    fields.push(("agree", "1".to_owned()));
    let (_, location, body) = post(&t, &action, &fields).await;
    let (_, body) = private(&t, &location.expect(&body)).await;
    assert!(body.contains("وضعیت سفارش در همین نشانی"), "{body}");
    assert!(!body.contains("شمارهٔ کارت و وضعیت"), "{body}");
}

/// A cancelled order's page offers the shop's phone. The reason the owner
/// wrote is theirs: the dashboard asks for it as a note to themselves.
#[tokio::test]
async fn a_cancelled_order_offers_the_shops_phone_and_keeps_the_note_private() {
    const ASK: &str = "این سفارش لغو شده است";
    let t = setup(true).await;
    let (id, page) = placed_order(&t).await;
    let (_, body) = private(&t, &page).await;
    assert!(!body.contains(ASK), "{body}");
    cancelled(&t, &id).await;
    let (_, body) = private(&t, &page).await;
    assert!(body.contains(ASK) && !body.contains("تمام شد"), "{body}");
    // No card will appear for it any more, so none is spoken of.
    assert!(body.contains("وضعیت سفارش در همین نشانی"), "{body}");
    assert!(!body.contains("شمارهٔ کارت و وضعیت"), "{body}");

    run(
        &t,
        "page.create",
        json!({"slug": "contact", "title": "تماس", "published": true,
            "doc": {"sections": [{"blocks": [
                {"id": "c", "type": "contact", "props": {"mobile": "0900-000-0000"}}]}]}}),
    )
    .await;
    let (_, body) = private(&t, &page).await;
    assert!(body.contains("href=\"tel:09000000000\""), "{body}");
    assert!(body.contains("۰۹۰۰۰۰۰۰۰۰۰"), "{body}");
}

/// The tick's privacy link is there once there is a page for it to open.
#[tokio::test]
async fn the_privacy_link_beside_the_tick_always_opens() {
    const LINK: &str = "href=\"/privacy\"";
    let t = setup(true).await;
    let (_, page) = get_checkout(&t).await;
    assert!(!page.contains(LINK), "{page}");
    self::page(&t, "privacy").await;
    let (_, page) = get_checkout(&t).await;
    let after_tick = &page[page.find("name=\"agree\"").unwrap()..];
    assert!(
        after_tick[..after_tick.find("</form>").unwrap()].contains(LINK),
        "{page}"
    );
    assert_eq!(get(&t, "/privacy").await.0, StatusCode::OK);
}

/// Post, redirect, get for a refusal too: going Back from the order's page
/// lands on a page that was read, never on a send to be repeated. The address
/// carries nothing that was typed, and opens for its own form only.
#[tokio::test]
async fn a_refused_send_redirects() {
    let t = setup(true).await;
    let (action, fields) = filled(&t, "case:1").await;
    let body: String = fields
        .iter()
        .map(|(k, v)| format!("{k}={}&", v.replace(' ', "+")))
        .collect();
    let req = Request::post(&action)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(body))
        .unwrap();
    let (status, location, _) = send(&t, req).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let to = location.unwrap();
    let id = to.strip_prefix(&format!("{action}?again=")).expect(&to);
    assert!(
        id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit()),
        "{to}"
    );
    // Read twice (a reload, or Back): the same page.
    for _ in 0..2 {
        let (status, page) = private(&t, &to).await;
        assert_eq!(status, StatusCode::OK);
        assert!(page.contains("id=\"order-agree-error\""), "{page}");
        assert!(page.contains("value=\"خریدار آزمایشی\""), "{page}");
    }
    // Under another form's address it shows nothing of this one.
    let (other, _) = filled(&t, "case:1").await;
    let (status, page) = private(&t, &format!("{other}?again={id}")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!page.contains("خریدار آزمایشی"), "{page}");
}

/// The parcel's tracking code, once there is one: selectable, left to right.
/// Without one the page says nothing of it.
#[tokio::test]
async fn the_order_page_shows_the_tracking_code_when_there_is_one() {
    let t = setup(true).await;
    let (id, page) = placed_order(&t).await;
    for stored in [None, Some(""), Some("RR-123456789-IR")] {
        if let Some(code) = stored {
            sqlx::query(
                "UPDATE shop_shop_order SET data = json_set(data, '$.tracking_code', ?) WHERE id = ?",
            )
            .bind(code)
            .bind(&id)
            .execute(&t.state.pool)
            .await
            .unwrap();
        }
        let (_, body) = private(&t, &page).await;
        match stored {
            Some(code) if !code.is_empty() => {
                assert!(body.contains("کد رهگیری مرسوله"), "{body}");
                assert!(
                    body.contains(&format!(
                        "<bdi class=\"shop-link\" dir=\"ltr\">{code}</bdi>"
                    )),
                    "{body}"
                );
            }
            _ => assert!(!body.contains("کد رهگیری مرسوله"), "{body}"),
        }
    }
}

/// An order sent while the database has no turn to give (#608): the form
/// again with what was typed, one sentence, and 503; no order is stored; the
/// same send works once the turn is free.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_order_sent_while_the_database_is_busy_comes_back_filled_with_a_sentence_and_503() {
    let t = setup(true).await;
    let (action, mut fields) = filled(&t, "case:2").await;
    fields.push(("agree", "1".to_owned()));
    karb_core::db::tune_write_queue(&t.state.pool, std::time::Duration::from_millis(200), false);
    let held = karb_core::db::begin_write(&t.state.pool).await.unwrap();
    let (status, _, body) = post(&t, &action, &fields).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert!(body.contains("سایت الان کمی شلوغ است"), "{body}");
    assert!(body.contains("خریدار آزمایشی"), "what was typed: {body}");
    held.commit().await.unwrap();
    assert!(order_rows(&t).await.is_empty(), "no order stored");
    let (status, _, body) = post(&t, &action, &fields).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    assert_eq!(order_rows(&t).await.len(), 1);
}

/// The same walk on a site with `country = "PT"`, through the form the site
/// serves. The euro is not open, so the amounts are still rials.
#[tokio::test]
async fn a_buyer_in_portugal_orders_through_the_form() {
    let t = setup_in(true, Country::Pt).await;
    let at = form_address(&t, "/checkout?items=case:1").await;
    let (status, page) = private(&t, &at).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert!(!page.contains("name=\"province\""), "{page}");
    let action = after(
        &page,
        "class=\"lead shop-checkout\" method=\"post\" action=\"",
    )
    .to_owned();
    let mut fields = vec![
        ("website", String::new()),
        ("items", "case:1".to_owned()),
        ("key", after(&page, "name=\"key\" value=\"").to_owned()),
        (
            "quoted",
            after(&page, "name=\"quoted\" value=\"").to_owned(),
        ),
        ("name", "Ana Exemplo".to_owned()),
        ("mobile", "912345678".to_owned()),
        ("city", "Lisboa".to_owned()),
        ("address", "Rua do Exemplo 7".to_owned()),
        ("postal_code", "123".to_owned()),
        ("note", String::new()),
        (
            "delivery",
            after(&page, "name=\"delivery\" value=\"").to_owned(),
        ),
        ("payment_method", "card".to_owned()),
        ("agree", "1".to_owned()),
    ];
    let (_, _, refused) = post(&t, &action, &fields).await;
    assert!(refused.contains("1000-001"), "{refused}");
    assert!(order_rows(&t).await.is_empty());

    fields[8].1 = "1000-001".to_owned();
    let (status, location, body) = post(&t, &action, &fields).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    let location = location.unwrap();
    assert!(location.starts_with("/orders/"), "{location}");
    let (status, page) = private(&t, &location).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    let row = &order_rows(&t).await[0];
    assert_eq!(row["mobile"], "+351912345678");
    assert_eq!(row["postal_code"], "1000-001");
}

/// `agreed_to` is the record of what a buyer agreed to: in each language it
/// is the sentence that stood beside the tick on the page they sent.
#[tokio::test]
async fn the_order_stores_the_consent_the_page_showed_in_every_language() {
    for lang in ["fa", "ar", "en", "pt"] {
        let t = setup(true).await;
        command(
            &t,
            "settings.update",
            json!({"group": "languages", "version": 0, "value": {"base": lang, "enabled": []}}),
        )
        .await;
        let (action, mut fields) = filled(&t, "case:1").await;
        let at = form_address(&t, "/checkout?items=case:1").await;
        let (_, page) = private(&t, &at).await;
        let tick = &page[page
            .find("name=\"agree\"")
            .unwrap_or_else(|| panic!("{lang}: no tick in {page}"))..];
        let tick = &tick[tick.find("<span>").unwrap() + "<span>".len()..];
        let shown = &tick[..tick.find("</span>").unwrap()];
        assert!(!shown.trim().is_empty(), "{lang}");

        fields.push(("agree", "1".to_owned()));
        let (status, _, body) = post(&t, &action, &fields).await;
        assert_eq!(status, StatusCode::SEE_OTHER, "{lang}: {body}");
        let rows = order_rows(&t).await;
        assert_eq!(rows.len(), 1, "{lang}");
        assert_eq!(rows[0]["agreed_to"].as_str().unwrap(), shown, "{lang}");
    }
}

/// A Persian store that also serves Arabic and English: each second language
/// needs a translated home page, site name and menu before it is shown.
async fn with_second_languages(t: &T, base: &str, others: &[&str]) {
    command(
        t,
        "page.create",
        json!({"data": {"slug": "home", "title": "خانه", "published": true, "doc": {"sections": [
            {"blocks": [{"id": "t1", "type": "text", "props": {"markdown": "سلام"}}]}]}}}),
    )
    .await;
    command(
        t,
        "settings.update",
        json!({"group": "languages", "version": 0, "value": {"base": base, "enabled": others}}),
    )
    .await;
    command(
        t,
        "settings.update",
        json!({"group": "site", "version": 0, "value": {"name": "نمونه", "tagline": "",
            "primary_color": "#16235A", "show_tagline": true}}),
    )
    .await;
    command(
        t,
        "settings.update",
        json!({"group": "chrome", "version": 0,
            "value": {"menu": [{"label": "خانه", "href": "/"}]}}),
    )
    .await;
    let home: String =
        sqlx::query_scalar("SELECT id FROM site_page WHERE json_extract(data, '$.slug') = 'home'")
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
    for lang in others {
        for (target, id, fields) in [
            ("settings", "site", json!({"name": "Sample"})),
            ("settings", "chrome", json!({"menu://label": "Home"})),
            (
                "page",
                home.as_str(),
                json!({"title": "Home", "block:t1/markdown": "Hello"}),
            ),
        ] {
            command(
                t,
                "translation.set",
                json!({"target_type": target, "target_id": id, "lang": lang,
                    "fields": fields, "published": true}),
            )
            .await;
        }
    }
}

/// The words beside the tick, as they stand in the page's HTML.
fn beside_the_tick(page: &str) -> &str {
    let tick = &page[page
        .find("name=\"agree\"")
        .unwrap_or_else(|| panic!("no tick in {page}"))..];
    let tick = &tick[tick.find("<span>").unwrap() + "<span>".len()..];
    &tick[..tick.find("</span>").unwrap()]
}

/// The checkout form at `prefix` ("" is the base language), filled in and
/// ticked: the address it posts to, the fields, the sentence it showed.
async fn ticked(t: &T, prefix: &str) -> (String, Vec<(&'static str, String)>, String) {
    let at = form_address(t, &format!("{prefix}/checkout?items=case:1")).await;
    let (status, page) = private(t, &at).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    let action = after(
        &page,
        "class=\"lead shop-checkout\" method=\"post\" action=\"",
    )
    .replace("&#x2f;", "/");
    let fields = vec![
        ("website", String::new()),
        ("items", "case:1".to_owned()),
        ("key", after(&page, "name=\"key\" value=\"").to_owned()),
        (
            "quoted",
            after(&page, "name=\"quoted\" value=\"").to_owned(),
        ),
        ("name", "خریدار آزمایشی".to_owned()),
        ("mobile", "09121234567".to_owned()),
        ("province", "فارس".to_owned()),
        ("city", "شیراز".to_owned()),
        ("address", "خیابان نمونه".to_owned()),
        (
            "delivery",
            after(&page, "name=\"delivery\" value=\"").to_owned(),
        ),
        ("payment_method", "card".to_owned()),
        ("agree", "1".to_owned()),
    ];
    let shown = beside_the_tick(&page).to_owned();
    (action, fields, shown)
}

/// An order sent from a second-language page stores the sentence of that page,
/// not the base language's.
#[tokio::test]
async fn an_order_from_a_second_language_page_stores_that_page_s_sentence() {
    let t = setup(true).await;
    with_second_languages(&t, "fa", &["ar", "en"]).await;
    let (_, _, base) = ticked(&t, "").await;
    for (n, lang) in ["ar", "en"].into_iter().enumerate() {
        let (action, fields, shown) = ticked(&t, &format!("/{lang}")).await;
        assert!(
            action.starts_with(&format!("/{lang}/checkout/")),
            "{action}"
        );
        assert_ne!(shown, base, "{lang}");
        let (status, _, body) = post(&t, &action, &fields).await;
        assert_eq!(status, StatusCode::SEE_OTHER, "{lang}: {body}");
        let stored: String = sqlx::query_scalar(
            "SELECT json_extract(data, '$.agreed_to') FROM shop_shop_order
             ORDER BY json_extract(data, '$.number') DESC LIMIT 1",
        )
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
        assert_eq!(order_rows(&t).await.len(), n + 1, "{lang}");
        assert_eq!(stored, shown, "{lang}");
    }
}

/// An order the owner makes by command comes from no page: it stores the
/// sentence of the site's base language, whatever the command named.
#[tokio::test]
async fn an_order_made_by_hand_stores_the_site_s_sentence() {
    for lang in ["ar", "en", "pt"] {
        let t = setup(true).await;
        command(
            &t,
            "settings.update",
            json!({"group": "languages", "version": 0, "value": {"base": lang, "enabled": []}}),
        )
        .await;
        let (_, _, shown) = ticked(&t, "").await;
        let delivery: String = sqlx::query_scalar("SELECT id FROM shop_shop_delivery_method")
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
        run(
            &t,
            "shop_order.create",
            json!({"items": "case:1", "delivery": delivery, "payment_method": "card",
                "name": "خریدار نمونه", "mobile": "09120000000", "province": "فارس",
                "city": "شیراز", "address": "نشانی نمونه", "agree": "1",
                "agreed_to": "typed"}),
        )
        .await;
        assert_eq!(
            order_rows(&t).await[0]["agreed_to"],
            shown.as_str(),
            "{lang}"
        );
    }
}
