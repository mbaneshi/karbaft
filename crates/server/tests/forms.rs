#![cfg(feature = "leads")]

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{Capabilities, FakeMessenger},
    config::Config,
    module::Module,
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::Arc;
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
    admin: String,
    _dir: tempfile::TempDir,
}

async fn login(app: &Router, username: &str) -> String {
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": username, "password": "pw-123456"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(res.status().is_success(), "login {username}");
    res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

/// A published home page with the contact form; `link` sets the owner chat.
async fn setup(link: bool) -> T {
    setup_with(link, false).await
}

async fn setup_with(link: bool, trust_proxy: bool) -> T {
    // A form's own list of fields is only read in this release
    // (`only_read.rs`); these tests are of what it does once it is written.
    karb_core::site::node::write_look_in_tests();
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        trust_proxy,
        ..Config::minimal(dir.path())
    };
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    let (app, state) = build_app_with(config, modules, caps).await.unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let admin = login(&app, "admin").await;
    let home = json!({"slug": "home", "title": "خانه", "published": true,
    "doc": {"sections": [{"blocks": [
        {"id": "contact", "type": "form", "props": {"title": "درخواست مشاوره", "target": "lead"}}
    ]}]}});
    // The quick sign-up strip: the compact variant, which asks for consent.
    let start = json!({"slug": "start", "title": "شروع", "published": true,
    "doc": {"sections": [{"blocks": [
        {"id": "start", "type": "form", "variant": "compact", "props": {"target": "lead"}}
    ]}]}});
    for page in [home, start] {
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/entities/page")
                    .header(header::COOKIE, &admin)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(json!({"data": page}).to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert!(res.status().is_success(), "create page: {}", res.status());
    }
    if link {
        sqlx::query(
            r#"INSERT INTO settings ("group", value, version) VALUES ('notify', '{"bale_chat_id":"777"}', 1)"#,
        )
        .execute(&state.pool)
        .await
        .unwrap();
    }
    T {
        app,
        state,
        admin,
        _dir: dir,
    }
}

fn enc(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn form(fields: &[(&str, &str)]) -> String {
    fields
        .iter()
        .map(|(k, v)| format!("{k}={}", enc(v)))
        .collect::<Vec<_>>()
        .join("&")
}

async fn submit_from(
    t: &T,
    uri: &str,
    fields: &[(&str, &str)],
    ip: &str,
) -> (StatusCode, Option<String>, String) {
    let peer: SocketAddr = format!("{ip}:40000").parse().unwrap();
    let res = t
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(uri)
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .extension(ConnectInfo(peer))
                .body(Body::from(form(fields)))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let location = res
        .headers()
        .get(header::LOCATION)
        .map(|v| v.to_str().unwrap().to_owned());
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, location, String::from_utf8(body.to_vec()).unwrap())
}

async fn submit(t: &T, fields: &[(&str, &str)]) -> (StatusCode, Option<String>, String) {
    submit_from(t, "/f/home/contact", fields, "203.0.113.7").await
}

/// Posts to the compact sign-up strip on `/start`.
async fn submit_start(t: &T, fields: &[(&str, &str)]) -> (StatusCode, Option<String>, String) {
    submit_from(t, "/f/start/start", fields, "203.0.113.7").await
}

const CONSENT_ERROR: &str = "برای ثبت درخواست، این گزینه را تیک بزنید.";

const GOOD: &[(&str, &str)] = &[
    ("name", "مریم"),
    ("phone", "۰۹۱۲ ۳۴۵ ۶۷۸۹"),
    ("message", "سلام"),
    ("website", ""),
];

async fn leads(t: &T) -> Vec<Value> {
    let rows: Vec<String> = sqlx::query_scalar("SELECT data FROM leads_lead")
        .fetch_all(&t.state.pool)
        .await
        .unwrap();
    rows.iter()
        .map(|r| serde_json::from_str(r).unwrap())
        .collect()
}

async fn outbox(t: &T) -> Vec<(String, String)> {
    sqlx::query_as("SELECT recipient, body FROM outbox")
        .fetch_all(&t.state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn submit_creates_lead_and_redirects() {
    let t = setup(true).await;
    let (status, location, _) = submit(&t, GOOD).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(location.as_deref(), Some("/?sent=1#contact"));
    let leads = leads(&t).await;
    assert_eq!(leads.len(), 1);
    assert_eq!(leads[0]["phone"], "09123456789");
    assert_eq!(leads[0]["name"], "مریم");
    assert_eq!(leads[0]["page"], "home");
    assert_eq!(leads[0]["status"], "new");
    let rows = outbox(&t).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, "777");
    assert!(rows[0].1.contains("سرنخ تازه"), "{}", rows[0].1);
    assert!(rows[0].1.contains("09123456789"));
    let kind: String =
        sqlx::query_scalar("SELECT actor_kind FROM event_log WHERE event = 'lead.created'")
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
    assert_eq!(kind, "visitor");
    // The redirect target shows the thank-you message.
    let res = t
        .app
        .clone()
        .oneshot(Request::get("/?sent=1").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    assert!(String::from_utf8_lossy(&body).contains("پیام شما رسید"));
}

#[tokio::test]
async fn bad_phone_rerenders_with_error() {
    let t = setup(true).await;
    let (status, _, body) = submit(
        &t,
        &[
            ("name", "مریم"),
            ("phone", "02112345678"),
            ("message", "سلام"),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("شمارهٔ موبایل درست نیست."));
    assert!(body.contains("value=\"مریم\""));
    assert!(body.contains("value=\"02112345678\""));
    assert!(body.contains("سلام</textarea>"));
    assert_form_markup(&body);
    assert!(body.contains(r#"name="name" value="مریم" maxlength="80""#));
    // The re-render focuses the first invalid field (autofocus; a URL
    // fragment would cancel it) and ties the error to it.
    assert!(body.contains(r##"id="contact""##), "{body}");
    assert!(body.contains(r##"action="/f/home/contact""##), "{body}");
    assert!(body.contains(r#"aria-invalid="true""#), "{body}");
    assert!(body.contains(" autofocus"), "{body}");
    assert!(leads(&t).await.is_empty());
}

#[tokio::test]
async fn empty_name_rerenders_with_persian_error() {
    let t = setup(true).await;
    let (status, _, body) = submit(&t, &[("name", "  "), ("phone", "09123456789")]).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("این خانه نباید خالی باشد."), "{body}");
    assert!(leads(&t).await.is_empty());
}

#[tokio::test]
async fn empty_message_is_fine() {
    let t = setup(false).await;
    let (status, _, _) = submit(&t, &[("name", "علی"), ("phone", "09123456789")]).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(leads(&t).await[0]["message"], "");
}

#[tokio::test]
async fn honeypot_pretends_success() {
    let t = setup(true).await;
    let mut fields = GOOD.to_vec();
    fields.retain(|(k, _)| *k != "website");
    fields.push(("website", "http://spam.example"));
    let (status, location, _) = submit(&t, &fields).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(location.as_deref(), Some("/?sent=1#contact"));
    assert!(leads(&t).await.is_empty());
    assert!(outbox(&t).await.is_empty());
}

#[tokio::test]
async fn sixth_submission_is_429() {
    let t = setup(false).await;
    // Invalid submissions count too.
    for i in 0..5 {
        let fields: &[(&str, &str)] = if i % 2 == 0 {
            GOOD
        } else {
            &[("name", "x"), ("phone", "bad")]
        };
        let (status, _, _) = submit(&t, fields).await;
        assert_ne!(status, StatusCode::TOO_MANY_REQUESTS, "submission {i}");
    }
    let (status, _, body) = submit(&t, GOOD).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert!(body.contains("dir=\"rtl\""));
    assert!(body.contains("intake.rate_limited"));
    assert_eq!(leads(&t).await.len(), 3);
    // Another address is not affected.
    let (status, _, _) = submit_from(&t, "/f/home/contact", GOOD, "198.51.100.9").await;
    assert_eq!(status, StatusCode::SEE_OTHER);
}

#[tokio::test]
async fn forwarded_for_is_ignored_without_trust_proxy() {
    let t = setup(false).await;
    for i in 0..6 {
        let peer: SocketAddr = "203.0.113.7:1".parse().unwrap();
        let res = t
            .app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/f/home/contact")
                    .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                    .header("x-forwarded-for", format!("10.0.0.{i}"))
                    .extension(ConnectInfo(peer))
                    .body(Body::from(form(GOOD)))
                    .unwrap(),
            )
            .await
            .unwrap();
        let expect = if i < 5 {
            StatusCode::SEE_OTHER
        } else {
            StatusCode::TOO_MANY_REQUESTS
        };
        assert_eq!(res.status(), expect, "submission {i}");
    }
}

#[tokio::test]
async fn no_chat_linked_still_succeeds() {
    let t = setup(false).await;
    let (status, _, _) = submit(&t, GOOD).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(leads(&t).await.len(), 1);
    assert!(outbox(&t).await.is_empty());
}

#[tokio::test]
async fn unknown_block_is_404() {
    let t = setup(true).await;
    for uri in ["/f/home/nope", "/f/missing/contact"] {
        let (status, _, body) = submit_from(&t, uri, GOOD, "203.0.113.7").await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert!(body.contains("intake.closed"), "{uri}");
        assert!(body.contains("dir=\"rtl\""));
    }
    assert!(leads(&t).await.is_empty());
}

#[tokio::test]
async fn oversized_body_is_rejected() {
    let t = setup(false).await;
    let big = "a".repeat(20 * 1024);
    let (status, _, _) = submit(
        &t,
        &[("name", "علی"), ("phone", "09123456789"), ("message", &big)],
    )
    .await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(leads(&t).await.is_empty());
}

#[tokio::test]
async fn visitor_cannot_set_status() {
    let t = setup(false).await;
    let mut fields = GOOD.to_vec();
    fields.push(("status", "won"));
    fields.push(("page", "elsewhere"));
    let (status, _, _) = submit(&t, &fields).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let leads = leads(&t).await;
    assert_eq!(leads[0]["status"], "new");
    assert_eq!(leads[0]["page"], "home");
}

#[tokio::test]
async fn lead_list_admin_only() {
    let t = setup(false).await;
    sqlx::query("INSERT INTO roles (id, name, perms) VALUES ('r-none', 'norole', '[]')")
        .execute(&t.state.pool)
        .await
        .unwrap();
    create_user(&t.state.pool, "nobody", "pw-123456", "norole")
        .await
        .unwrap();
    let nobody = login(&t.app, "nobody").await;
    for (cookie, expect) in [(&nobody, StatusCode::FORBIDDEN), (&t.admin, StatusCode::OK)] {
        let res = t
            .app
            .clone()
            .oneshot(
                Request::get("/v1/entities/lead")
                    .header(header::COOKIE, cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), expect);
    }
}

#[tokio::test]
async fn trust_proxy_keys_by_the_last_forwarded_hop() {
    let t = setup_with(false, true).await;
    let post = |xff: String| {
        let peer: SocketAddr = "10.0.0.1:1".parse().unwrap();
        t.app.clone().oneshot(
            Request::builder()
                .method("POST")
                .uri("/f/home/contact")
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .header("x-forwarded-for", xff)
                .extension(ConnectInfo(peer))
                .body(Body::from(form(GOOD)))
                .unwrap(),
        )
    };
    // The client spoofs the first entry; the proxy's appended hop is the key.
    for i in 0..5 {
        let res = post(format!("1.2.3.{i}, 203.0.113.50")).await.unwrap();
        assert_eq!(res.status(), StatusCode::SEE_OTHER, "submission {i}");
    }
    let res = post("9.9.9.9, 203.0.113.50".into()).await.unwrap();
    assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
    // A different client behind the same proxy is not affected.
    let res = post("203.0.113.51".into()).await.unwrap();
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
}

/// The form block's markup: each field exactly once (a duplicated input is
/// submitted twice), no stray characters between tags, and the `maxlength`
/// limits that stop an oversized paste in the browser before the body cap.
fn assert_form_markup(page: &str) {
    let start = page.find("<form").expect("form rendered");
    let end = page[start..].find("</form>").expect("form closed") + start;
    let form = &page[start..end];
    for field in ["name", "phone", "message", "website"] {
        let needle = format!("name=\"{field}\"");
        assert_eq!(form.matches(&needle).count(), 1, "{needle} in {form}");
    }
    assert!(!form.contains(">|<"), "stray `|` in {form}");
    assert_eq!(form.matches("<label>").count(), 3, "{form}");
    for (field, max) in [("name", 80), ("phone", 20), ("message", 2000)] {
        let needle = format!("name=\"{field}\"");
        let tag_start = form.find(&needle).unwrap();
        let tag_end = form[tag_start..].find('>').unwrap() + tag_start;
        let tag = &form[tag_start..tag_end];
        assert!(
            tag.contains(&format!("maxlength=\"{max}\"")),
            "{field}: {tag}"
        );
    }
}

#[tokio::test]
async fn form_block_has_each_field_once() {
    let t = setup(false).await;
    let res = t
        .app
        .clone()
        .oneshot(Request::get("/home").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    assert_form_markup(std::str::from_utf8(&body).unwrap());
}

/// H0-2 (K6): a lead's personal values never enter the event log, and the
/// phone is stored canonical whatever form the visitor typed it in.
#[tokio::test]
async fn lead_events_carry_no_personal_values() {
    let t = setup(true).await;
    let (status, _, _) = submit(
        &t,
        &[
            ("name", "مریم"),
            ("phone", "+98 912 345 6789"),
            ("message", "سلام، لطفاً تماس بگیرید"),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(leads(&t).await[0]["phone"], "09123456789");
    let rows: Vec<(Option<String>, Option<String>)> =
        sqlx::query_as("SELECT before, after FROM event_log WHERE entity_type = 'lead'")
            .fetch_all(&t.state.pool)
            .await
            .unwrap();
    assert_eq!(rows.len(), 1);
    for p in [&rows[0].0, &rows[0].1].into_iter().flatten() {
        assert_eq!(p, "{}");
    }
    let changed: Option<String> =
        sqlx::query_scalar("SELECT changed FROM event_log WHERE event = 'lead.created'")
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
    assert_eq!(
        changed.as_deref(),
        Some(r#"["consent","message","name","page","phone","status"]"#),
        "H0-3: names only"
    );
    let all: Vec<String> = sqlx::query_scalar(
        "SELECT coalesce(before,'') || coalesce(after,'') || coalesce(changed,'') FROM event_log",
    )
    .fetch_all(&t.state.pool)
    .await
    .unwrap();
    for text in all {
        for secret in ["مریم", "9123456789", "سلام"] {
            assert!(
                !text.contains(secret),
                "{secret} leaked into the event log: {text}"
            );
        }
    }
}

/// H0-4: the owner can erase a lead on request; the log keeps that it
/// happened, never who it was. Agents are never offered the command.
#[tokio::test]
async fn an_admin_erases_a_lead_and_agents_cannot() {
    let t = setup(false).await;
    submit(&t, &[("name", "مریم"), ("phone", "09123456789")]).await;
    let id: String = sqlx::query_scalar("SELECT id FROM leads_lead")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    let res = t
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/commands/lead.erase")
                .header(header::COOKIE, &t.admin)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "id": id }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(res.status().is_success(), "erase: {}", res.status());
    assert!(leads(&t).await.is_empty());
    let (before, after): (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT before, after FROM event_log WHERE event = 'lead.erased' AND entity_id = ?",
    )
    .bind(&id)
    .fetch_one(&t.state.pool)
    .await
    .unwrap();
    assert_eq!((before, after), (None, None));

    let admin = karb_core::auth::Actor {
        perms: vec!["*:*".into()],
        ..karb_core::auth::Actor::system()
    };
    let agent = karb_core::auth::Actor {
        kind: karb_core::auth::ActorKind::Agent,
        ..admin.clone()
    };
    let names = |v: Value| -> Vec<String> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|c| c["name"].as_str().unwrap().to_owned())
            .collect()
    };
    assert!(names(t.state.commands.list_for(&admin)).contains(&"lead.erase".to_owned()));
    assert!(!names(t.state.commands.list_for(&agent)).contains(&"lead.erase".to_owned()));
}

/// The compact variant shows the consent wording, so it may not be sent
/// without the tick; what the visitor typed is kept for the second try.
#[tokio::test]
async fn compact_without_consent_rerenders_and_stores_nothing() {
    let t = setup(false).await;
    let (status, _, body) = submit_start(&t, &[("name", "مریم"), ("phone", "09123456789")]).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains(CONSENT_ERROR), "{body}");
    assert!(body.contains("value=\"مریم\""), "the typed name is kept");
    assert!(
        body.contains("value=\"09123456789\""),
        "the typed mobile is kept"
    );
    assert!(leads(&t).await.is_empty());
}

#[tokio::test]
async fn compact_with_consent_stores_the_lead() {
    let t = setup(false).await;
    let (status, location, _) = submit_start(
        &t,
        &[
            ("name", "مریم"),
            ("phone", "۰۹۱۲ ۳۴۵ ۶۷۸۹"),
            ("consent", "1"),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(location.as_deref(), Some("/start?sent=1#start"));
    let leads = leads(&t).await;
    assert_eq!(leads.len(), 1);
    assert_eq!(leads[0]["phone"], "09123456789");
    assert_eq!(leads[0]["consent"], true);
    assert_eq!(leads[0]["message"], "");
    assert_eq!(leads[0]["page"], "start");
}

/// The compact form has no message field, so its thank-you says "request".
#[tokio::test]
async fn compact_form_thanks_for_a_request_not_a_message() {
    let t = setup(false).await;
    let res = t
        .app
        .clone()
        .oneshot(Request::get("/start?sent=1").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let page = std::str::from_utf8(&body).unwrap();
    assert!(
        page.contains("درخواست شما رسید؛ به‌زودی تماس می‌گیریم."),
        "{page}"
    );
    assert!(!page.contains("پیام شما رسید"), "{page}");
}

/// The default variant never showed the wording, so a posted `consent`
/// proves nothing and is not recorded.
#[tokio::test]
async fn default_form_ignores_a_posted_consent() {
    let t = setup(false).await;
    let mut fields = GOOD.to_vec();
    fields.push(("consent", "1"));
    let (status, _, _) = submit(&t, &fields).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(leads(&t).await[0]["consent"], false);
}

#[tokio::test]
async fn compact_form_markup() {
    let t = setup(false).await;
    let res = t
        .app
        .clone()
        .oneshot(Request::get("/start").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let page = std::str::from_utf8(&body).unwrap();
    let start = page.find("<form").expect("form rendered");
    let end = page[start..].find("</form>").expect("form closed") + start;
    let form = &page[start..end];
    assert!(form.contains("lead-compact"), "{form}");
    for field in ["name", "phone", "consent", "website"] {
        let needle = format!("name=\"{field}\"");
        assert_eq!(form.matches(&needle).count(), 1, "{needle} in {form}");
    }
    assert!(!form.contains("name=\"message\""), "{form}");
    let tick = form.find("name=\"consent\"").unwrap();
    let tag_start = form[..tick].rfind('<').unwrap();
    let tag_end = form[tick..].find('>').unwrap() + tick;
    let tag = &form[tag_start..tag_end];
    assert!(tag.contains("type=\"checkbox\""), "{tag}");
    assert!(tag.contains("required"), "{tag}");
    // This site has no privacy page: the consent line links to nothing.
    assert!(!form.contains("href=\"/privacy\""), "{form}");
}

/// A page whose form lists its own fields, in `variant`.
fn listed_page(variant: Option<&str>, fields: Value, id: &str) -> Value {
    json!({"slug": id, "title": "درخواست", "published": true,
    "doc": {"sections": [{"blocks": [
        {"id": "ask", "type": "form", "variant": variant,
         "props": {"target": "lead", "fields": fields}}
    ]}]}})
}

#[tokio::test]
async fn a_form_lists_its_fields_and_always_asks_for_consent() {
    let t = setup(false).await;
    let bar = json!([{"field": "phone", "width": "share"}, {"field": "name", "width": "share"},
                     {"field": "submit", "width": "share"}]);
    let (status, body) = save_page(&t, listed_page(Some("compact"), bar, "bar")).await;
    assert!(status.is_success(), "{body}");
    let page = get_page(&t, "/bar").await;
    let form = &page[page.find("<form").unwrap()..page.find("</form>").unwrap()];
    let at = |needle: &str| {
        assert_eq!(form.matches(needle).count(), 1, "{needle} in {form}");
        form.find(needle).unwrap()
    };
    let order = [
        at("name=\"website\""),
        at("name=\"phone\""),
        at("name=\"name\""),
        at("type=\"submit\""),
        at("name=\"consent\""),
    ];
    assert!(order.is_sorted(), "{order:?} in {form}");
    assert!(!form.contains("name=\"message\""), "{form}");
    assert!(page.contains("form.lead.lead-fields{"), "its own rules");
    assert!(!get_page(&t, "/start").await.contains("lead-fields"));

    // The server asks what it always asked, whatever the page lists.
    let send = |fields: Vec<(&'static str, &'static str)>| {
        let t = &t;
        async move { submit_from(t, "/f/bar/ask", &fields, "203.0.113.9").await }
    };
    let (status, _, body) = send(vec![("name", "مریم"), ("phone", "09123456789")]).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains(CONSENT_ERROR), "{body}");
    let (status, _, body) = send(vec![("name", ""), ("phone", "12"), ("consent", "1")]).await;
    assert_eq!(status, StatusCode::OK);
    // The first wrong field in the page's own order takes the focus.
    assert_eq!(body.matches(" autofocus").count(), 1, "{body}");
    let phone = &body[body.find("name=\"phone\"").unwrap()..];
    assert!(phone[..phone.find('>').unwrap()].contains("autofocus"));
    assert!(leads(&t).await.is_empty());
    let good = [("name", "مریم"), ("phone", "09123456789"), ("consent", "1")];
    let mut trap = good.to_vec();
    trap.push(("website", "x"));
    assert_eq!(send(trap).await.0, StatusCode::SEE_OTHER);
    assert!(leads(&t).await.is_empty(), "the trap files nothing");
    let mut more = good.to_vec();
    more.push(("status", "won"));
    assert_eq!(send(more).await.0, StatusCode::SEE_OTHER);
    let stored = leads(&t).await;
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0]["consent"], true);
    assert_ne!(stored[0]["status"], "won");
}

#[tokio::test]
async fn a_field_list_holds_the_name_and_the_phone_once_and_only_known_fields() {
    let t = setup(false).await;
    let name = json!({"field": "name"});
    let phone = json!({"field": "phone"});
    for (i, (variant, fields, code)) in [
        (Some("compact"), json!([name]), "form.fields_missing"),
        (
            Some("compact"),
            json!([phone, {"field": "message"}]),
            "form.fields_missing",
        ),
        (
            Some("compact"),
            json!([name, phone, name]),
            "form.fields_twice",
        ),
        (None, json!([name, phone]), "form.fields_variant"),
        (
            Some("compact"),
            json!([name, phone, {"field": "consent"}]),
            "",
        ),
        (
            Some("compact"),
            json!([name, phone, {"field": "website"}]),
            "",
        ),
        (
            Some("compact"),
            json!([name, phone, {"field": "status"}]),
            "",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let page = listed_page(variant, fields.clone(), &format!("l{i}"));
        let (status, body) = save_page(&t, page).await;
        assert!(status.is_client_error(), "{fields}: {status}");
        assert!(body.to_string().contains(code), "{fields}: {body}");
    }
    let stacked = json!([name, phone, {"field": "message"}]);
    let (status, body) = save_page(&t, listed_page(Some("compact"), stacked, "ok")).await;
    assert!(status.is_success(), "{body}");
    let page = get_page(&t, "/ok").await;
    let form = &page[page.find("<form").unwrap()..page.find("</form>").unwrap()];
    assert!(form.contains("name=\"message\""), "asked when listed");
    let (tick, button) = (form.find("name=\"consent\""), form.find("type=\"submit\""));
    assert!(tick < button, "an unlisted button ends the form: {form}");
}

async fn get_page(t: &T, path: &str) -> String {
    let get = Request::get(path).body(Body::empty()).unwrap();
    let res = t.app.clone().oneshot(get).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{path}");
    let body = res.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(body.to_vec()).unwrap()
}

/// A page whose form asks its own questions, as the surveyor's does.
fn survey_page(questions: Value, id: &str) -> Value {
    json!({"slug": id, "title": "بازدید", "published": true,
    "doc": {"sections": [{"blocks": [
        {"id": "ask", "type": "form", "props": {"target": "lead", "questions": questions}}
    ]}]}})
}

async fn survey(t: &T, questions: Value, id: &str) -> (StatusCode, Value) {
    save_page(t, survey_page(questions, id)).await
}

async fn save_page(t: &T, page: Value) -> (StatusCode, Value) {
    let res = t
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/entities/page")
                .header(header::COOKIE, &t.admin)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({"data": page}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn asked() -> Value {
    json!([
        {"label": "متراژ زمین", "required": true},
        {"label": "نوع سند", "kind": "choice", "options": "تک‌برگ\n\n قولنامه‌ای "}
    ])
}

#[tokio::test]
async fn a_forms_own_questions_are_stored_with_their_wording() {
    let t = setup(true).await;
    let (status, page) = survey(&t, asked(), "bazdid-zamin").await;
    assert!(status.is_success(), "{page}");
    let uri = "/f/bazdid-zamin/ask";
    let base = [("name", "مریم"), ("phone", "09123456789")];

    // The mark the form carries for its question list, as a browser would send it.
    let mark = mark_of(&t, "/bazdid-zamin").await;
    let mut base = base.to_vec();
    base.push(("qv", &mark));

    // A required question left empty, and a choice that is not on the list.
    let mut bad = base.to_vec();
    bad.extend([("q0", ""), ("q1", "دفترچه‌ای")]);
    let (status, location, body) = submit_from(&t, uri, &bad, "203.0.113.20").await;
    assert_eq!((status, location), (StatusCode::OK, None), "{body}");
    assert!(
        body.contains("name=\"q0\"") && body.contains("field-error"),
        "{body}"
    );
    // The page's own question takes the focus: a refused form lands on it.
    assert!(
        body.contains(r#"aria-describedby="ask-q0-error" autofocus>"#),
        "{body}"
    );
    assert_eq!(body.matches(" autofocus").count(), 1, "{body}");
    assert!(leads(&t).await.is_empty());

    // A choice that is not in the list (the owner edited it while the page was
    // open) is named as that, and nothing is guessed. Blank lines are left out.
    let (_, _, body) = submit_from(&t, uri, &bad, "203.0.113.20").await;
    assert!(
        body.contains("<option value=\"قولنامه‌ای\">قولنامه‌ای</option>"),
        "{body}"
    );
    assert!(
        body.contains("یکی از گزینه‌های فهرست را انتخاب کنید."),
        "{body}"
    );

    // What the visitor posts as `answers` is not read.
    let mut good = base.to_vec();
    good.extend([("q0", "۲۰۰ متر"), ("q1", "قولنامه‌ای"), ("answers", "x")]);
    let (status, _, body) = submit_from(&t, uri, &good, "203.0.113.20").await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    let all = leads(&t).await;
    assert_eq!(
        all[0]["answers"],
        json!([{"label": "متراژ زمین", "value": "۲۰۰ متر"}, {"label": "نوع سند", "value": "قولنامه‌ای"}])
    );

    // The owner edits the list between the page being shown and it being sent:
    // what the visitor picked is gone, and the one now in its place is not
    // stored for them.
    let mut edited = asked();
    edited[1]["options"] = json!("تک‌برگ\nدفترچه‌ای");
    let id = page["id"].as_str().unwrap();
    let res = t
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/v1/entities/page/{id}"))
                .header(header::COOKIE, &t.admin)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"data": survey_page(edited, "bazdid-zamin"), "version": page["version"]})
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(res.status().is_success());
    let (status, _, body) = submit_from(&t, uri, &good, "203.0.113.20").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains("پرسش‌های این فرم عوض شده است"), "{body}");
    // The form-wide message takes the focus, so it is in view.
    assert!(
        body.contains(r#"role="alert" tabindex="-1" autofocus>پرسش‌های"#),
        "{body}"
    );
    assert!(body.contains("value=\"مریم\""), "{body}");
    assert_eq!(leads(&t).await.len(), all.len());
}

/// The `qv` value of the form on a public page.
async fn mark_of(t: &T, path: &str) -> String {
    let res = t
        .app
        .clone()
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let html = String::from_utf8(bytes.to_vec()).unwrap();
    let (_, rest) = html.split_once("name=\"qv\" value=\"").expect("no qv");
    rest.split('"').next().unwrap().to_owned()
}

/// An answer is only filed under the question the visitor saw: after the owner
/// swaps two written questions, the open form is shown again.
#[tokio::test]
async fn swapped_written_questions_store_nothing() {
    let t = setup(true).await;
    let two = json!([{"label": "متراژ"}, {"label": "نشانی ملک"}]);
    let (status, page) = survey(&t, two.clone(), "jabeja").await;
    assert!(status.is_success(), "{page}");
    let mark = mark_of(&t, "/jabeja").await;
    let swapped = json!([two[1], two[0]]);
    let id = page["id"].as_str().unwrap();
    let res = t
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/v1/entities/page/{id}"))
                .header(header::COOKIE, &t.admin)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"data": survey_page(swapped, "jabeja"), "version": page["version"]})
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(res.status().is_success());
    let posted = [
        ("name", "مریم"),
        ("phone", "09123456789"),
        ("qv", mark.as_str()),
        ("q0", "۳۰۰ متر"),
    ];
    let (status, _, body) = submit_from(&t, "/f/jabeja/ask", &posted, "203.0.113.21").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(leads(&t).await.is_empty());
}

#[tokio::test]
async fn a_choice_needs_two_to_eight_answers_and_a_question_needs_words() {
    let t = setup(false).await;
    let nine = (1..=9)
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    for (i, q) in [
        json!([{"label": "کدام؟", "kind": "choice", "options": "یک\n \n"}]),
        json!([{"label": "کدام؟", "kind": "choice", "options": nine}]),
        json!([{"label": "   "}]),
        json!([{"label": "شمارهـ‌ی کارت"}]),
    ]
    .into_iter()
    .enumerate()
    {
        let (status, _) = survey(&t, q.clone(), &format!("n{i}")).await;
        assert!(status.is_client_error(), "{q}: {status}");
    }
}

#[tokio::test]
async fn a_form_may_not_ask_for_an_identity_number_or_a_document() {
    let t = setup(false).await;
    for (i, q) in [
        json!([{"label": "کد ملی شما"}]),
        json!([{"label": "شمارهٔ كارت"}]),
        json!([{"label": "چه دارید؟", "kind": "choice", "options": "مدارك ملک"}]),
    ]
    .into_iter()
    .enumerate()
    {
        let (status, _) = survey(&t, q.clone(), &format!("p{i}")).await;
        assert!(status.is_client_error(), "{q}: {status}");
    }
    // A kind of deed is not a document asked for.
    assert!(
        survey(&t, json!([{"label": "نوع سند"}]), "ok")
            .await
            .0
            .is_success()
    );
}

/// A visitor's send while the database has no turn to give (#608): the form
/// comes back with what was typed, one sentence for the whole form, and 503;
/// nothing is stored; the same send works once the turn is free.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_form_sent_while_the_database_is_busy_comes_back_filled_with_a_sentence_and_503() {
    let t = setup(false).await;
    karb_core::db::tune_write_queue(&t.state.pool, std::time::Duration::from_millis(200), false);
    let held = karb_core::db::begin_write(&t.state.pool).await.unwrap();
    let (status, _, body) = submit(&t, GOOD).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert!(body.contains("سایت الان کمی شلوغ است"), "{body}");
    assert!(
        body.contains("مریم"),
        "what was typed is still in the form: {body}"
    );
    held.commit().await.unwrap();
    assert!(leads(&t).await.is_empty(), "nothing stored");
    let (status, _, body) = submit(&t, GOOD).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    assert_eq!(leads(&t).await.len(), 1);
}

/// The whole `<form>` of the page at `path`.
async fn form_of(t: &T, path: &str) -> String {
    let page = get_page(t, path).await;
    let from = page.find("<form").expect("a form");
    let to = page[from..].find("</form>").expect("its end") + from + "</form>".len();
    page[from..to].to_owned()
}

/// A form saved before the field list existed has no `fields`: it is drawn
/// byte for byte as the release before drew it. The two files were written
/// by this same test on the commit before the list (c5a379876); a change of
/// the form on purpose refreshes them with `UPDATE_GOLDEN=1` and says so.
#[tokio::test]
async fn a_form_without_a_field_list_is_drawn_as_before() {
    let t = setup(false).await;
    for (path, file) in [("/", "form_default.html"), ("/start", "form_compact.html")] {
        let body = form_of(&t, path).await;
        let at = format!(
            "{}/tests/fixtures/golden/{file}",
            env!("CARGO_MANIFEST_DIR")
        );
        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::write(&at, &body).unwrap();
        }
        let want = std::fs::read_to_string(&at).expect("the golden file");
        assert_eq!(body, want, "{file}: a form without a field list changed");
        let page = get_page(&t, path).await;
        assert!(!page.contains("lead-fields"), "{path} carries the rules");
    }
}

/// The consent tick and the link to the privacy notice are the server's, not
/// the list's: a form that lists its fields carries the same line as one that
/// does not, with the link once the notice is published and without it before.
#[tokio::test]
async fn the_consent_line_and_the_privacy_link_stay_whatever_a_form_lists() {
    let t = setup(false).await;
    let stacked = json!([{"field": "name"}, {"field": "phone"}, {"field": "message"}]);
    let (status, body) = save_page(&t, listed_page(Some("compact"), stacked, "listed")).await;
    assert!(status.is_success(), "{body}");
    let line = |form: &str| {
        let from = form
            .find("<label class=\"consent\">")
            .expect("a consent line");
        let to = form[from..].find("</label>").unwrap() + from;
        form[from..to].to_owned()
    };
    let mut lines = vec![];
    for linked in [false, true] {
        if linked {
            let notice = json!({"slug": "privacy", "title": "حریم خصوصی", "published": true,
                "doc": {"sections": [{"blocks": [
                    {"id": "p", "type": "text", "props": {"markdown": "متن"}}]}]}});
            let (status, body) = save_page(&t, notice).await;
            assert!(status.is_success(), "{body}");
        }
        let plain = line(&form_of(&t, "/start").await);
        let listed = line(&form_of(&t, "/listed").await);
        assert_eq!(plain, listed, "the consent line differs");
        assert_eq!(plain.matches("type=\"checkbox\"").count(), 1, "{plain}");
        assert!(plain.contains("name=\"consent\"") && plain.contains("required"));
        assert_eq!(plain.contains("href=\"/privacy\""), linked, "{plain}");
        lines.push(plain);
    }
    assert_ne!(lines[0], lines[1], "publishing the notice adds its link");
}
