//! A site's own copy of the three plan templates is given the same values:
//! each copy here prints every value by its name.

use axum::{
    Router,
    body::Body,
    http::{Request, header},
};
use http_body_util::BodyExt;
use karb_core::{
    capability::Capabilities,
    config::{Config, EndUsersConfig},
};
use karb_provider_zibal::{SANDBOX_MERCHANT, Zibal};
use karb_server::app::build_app_with;
use std::sync::Arc;
use std::time::Duration;
use tower::ServiceExt;

const PLANS: &str = "{{ site.name }}|{% for p in plans %}{{ p.slug }},{{ p.name }},\
{{ p.description }},{{ p.price }},{{ p.duration }},{{ p.quotas|join(';') }}{% endfor %}|\
{{ signed_in }}|{{ can_pay }}|{{ sign_in }}|{{ terms }}|{{ refund }}|\
{{ page is defined }}|{{ sent is defined }}";
const RECEIPT: &str = "{{ site.name }}|{% set r = receipt %}{{ r.id }}|{{ r.receipt_no }}|\
{{ r.plan_name }}|{{ r.amount }}|{{ r.status }}|{{ r.status_label }}|{{ r.at }}|\
{{ r.paid_at }}|{{ r.ref_number }}|{{ r.starts_at }}|{{ r.expires_at }}|{{ r.refund }}|\
{{ r.refunded_at }}|{{ r.quotas|join(';') }}|{{ message }}|{{ ok }}|{{ terms }}|\
{{ refund }}|{{ page is defined }}|{{ sent is defined }}";
const NOTICE: &str = "{{ site.name }}|{{ code }}|{{ title }}|{{ message }}|\
{{ page is defined }}|{{ sent is defined }}";

/// As the pages gave it before they became addresses of the plan part.
const GIVEN: &str = r#"GET /plans false: 200 no-store سایت من|pro,حرفه‌ای,برای تیم‌ها,۱۵۰٬۰۰۰ تومان,۳۰ روز,فضای ذخیره: ۱۰ گیگابایت|False|True|True|&#x2f;terms|None|False|False
GET /plans true: 200 no-store سایت من|pro,حرفه‌ای,برای تیم‌ها,۱۵۰٬۰۰۰ تومان,۳۰ روز,فضای ذخیره: ۱۰ گیگابایت|True|True|True|&#x2f;terms|None|False|False
POST /plans/pro/buy false: 401 no-store سایت من|plans.sign_in|ابتدا وارد شوید|برای خرید طرح ابتدا وارد حساب خود شوید.|False|False
POST /plans/none/buy true: 404 no-store سایت من|plans.not_found|این طرح در دسترس نیست|این طرح دیگر فروخته نمی‌شود یا وجود ندارد.|False|False
POST /plans/pro/buy true: 503 no-store سایت من|payment.unavailable|درگاه پرداخت در دسترس نیست|اکنون امکان پرداخت نیست؛ مبلغی کسر نشده است. کمی بعد دوباره امتحان کنید.|False|False
GET /plans/receipt/buy1?pay=ok true: 200 no-store سایت من|buy1|۷|حرفه‌ای|۱۵۰٬۰۰۰ تومان|refunded|بازپرداخت‌شده|۱۶ آذر ۱۴۰۵|۱۶ آذر ۱۴۰۵|۱۲۰۰۷|None|None|۵۰٬۰۰۰ تومان|۱۶ آذر ۱۴۰۵|فضای ذخیره: ۱۰ گیگابایت|پرداخت تأیید شد و خرید شما ثبت و فعال شد.|True|&#x2f;terms|None|False|False
GET /plans/receipt/buy1 false: 404 no-store سایت من|plans.receipt_not_found|رسید پیدا نشد|این رسید وجود ندارد یا برای حساب شما نیست.|False|False
GET /plans/receipt/none true: 404 no-store سایت من|plans.receipt_not_found|رسید پیدا نشد|این رسید وجود ندارد یا برای حساب شما نیست.|False|False
full: 429 no-store سایت من|plans.rate_limited|تلاش‌ها زیاد بود|تلاش‌ها زیاد بود؛ چند دقیقه بعد دوباره امتحان کنید.|False|False
"#;

const TOKEN: &str = "a-test-session";

async fn site() -> (Router, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let theme = dir.path().join("themes/active");
    std::fs::create_dir_all(&theme).unwrap();
    for (name, text) in [("plans", PLANS), ("receipt", RECEIPT), ("notice", NOTICE)] {
        std::fs::write(theme.join(format!("{name}.html")), text).unwrap();
    }
    // Nothing listens there: a checkout finds the gateway unavailable.
    let base = "http://127.0.0.1:9".parse().unwrap();
    let zibal = Zibal::new(SANDBOX_MERCHANT.into(), base, Duration::from_secs(1)).unwrap();
    let caps = Capabilities::default().with_payments(Arc::new(zibal));
    let mut config = Config::minimal(dir.path());
    config.end_users = Some(EndUsersConfig::default());
    let (app, state) = build_app_with(config, Vec::new(), caps).await.unwrap();
    let at = "2026-12-07T09:00:00.000Z";
    for sql in [
        "INSERT INTO plan (id, slug, name, description, price_rial, duration_days, quotas,
             created_at, updated_at)
         VALUES ('p1', 'pro', 'حرفه‌ای', 'برای تیم‌ها', 1500000, 30,
             '{\"storage_bytes\":10000000000}', ?1, ?1)",
        "INSERT INTO payment_intent (id, at, amount_rial, ref, provider, state)
         VALUES ('i1', ?1, 1500000, 'r1', 'zibal', 'verified')",
        "INSERT INTO plan_purchase (id, at, subject_id, plan_id, plan_name, amount_rial,
             duration_days, quotas, intent_id, receipt_no, paid_at, ref_number,
             refund_rial, refunded_at)
         VALUES ('buy1', ?1, 's1', 'p1', 'حرفه‌ای', 1500000, 30,
             '{\"storage_bytes\":10000000000}', 'i1', 7, ?1, '12007', 500000, ?1)",
        "INSERT INTO site_page (id, version, data, search_key, created_at, updated_at)
         VALUES ('t1', 1, '{\"slug\":\"terms\",\"title\":\"t\",\"published\":true}', '', ?1, ?1)",
        "INSERT INTO end_user (id, phone, created_at, last_seen_at)
         VALUES ('s1', '09120000001', ?1, ?1)",
    ] {
        sqlx::query(sql)
            .bind(at)
            .execute(&state.pool)
            .await
            .unwrap();
    }
    sqlx::query(
        "INSERT INTO end_user_session (token_hash, end_user_id, created_at, expires_at)
         VALUES (?, 's1', ?, '2099-01-01T00:00:00.000Z')",
    )
    .bind(karb_core::sdk::Secret::hash_of(TOKEN))
    .bind(at)
    .execute(&state.pool)
    .await
    .unwrap();
    (app, dir)
}

/// Status, what is said of keeping it, where it leads, and the page.
async fn ask(app: &Router, method: &str, uri: &str, signed_in: bool) -> String {
    let mut b = Request::builder()
        .method(method)
        .uri(uri)
        .header("sec-fetch-site", "same-origin");
    if signed_in {
        b = b.header(header::COOKIE, format!("karb_member={TOKEN}"));
    }
    let res = app
        .clone()
        .oneshot(b.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status().as_u16();
    let said = |name| {
        let value = res.headers().get(name).and_then(|v| v.to_str().ok());
        value.unwrap_or("").to_owned()
    };
    let kept = said(header::CACHE_CONTROL);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let body = String::from_utf8_lossy(&body).into_owned();
    format!("{status} {kept} {body}")
}

#[tokio::test]
async fn a_sites_own_copies_are_given_what_they_were_given() {
    let (app, _dir) = site().await;
    let asked = [
        ("GET", "/plans", false),
        ("GET", "/plans", true),
        ("POST", "/plans/pro/buy", false),
        ("POST", "/plans/none/buy", true),
        ("POST", "/plans/pro/buy", true),
        ("GET", "/plans/receipt/buy1?pay=ok", true),
        ("GET", "/plans/receipt/buy1", false),
        ("GET", "/plans/receipt/none", true),
    ];
    let mut got = String::new();
    for (method, uri, signed_in) in asked {
        let answer = ask(&app, method, uri, signed_in).await;
        got.push_str(&format!("{method} {uri} {signed_in}: {answer}\n"));
    }
    // Ten buys in ten minutes, then the eleventh is told to wait.
    for _ in 0..8 {
        ask(&app, "POST", "/plans/none/buy", true).await;
    }
    let full = ask(&app, "POST", "/plans/pro/buy", true).await;
    got.push_str(&format!("full: {full}\n"));
    assert_eq!(got, GIVEN);
    // The wait said is the real one, not a fixed ten minutes.
    let again = Request::builder()
        .method("POST")
        .uri("/plans/pro/buy")
        .header("sec-fetch-site", "same-origin")
        .header(header::COOKIE, format!("karb_member={TOKEN}"))
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(again).await.unwrap();
    let wait = res.headers()[header::RETRY_AFTER].to_str().unwrap();
    let wait: u64 = wait.parse().unwrap();
    assert!((1..=600).contains(&wait), "{wait}");
}
