//! #91: end-user SMS-code sign-in over HTTP. Abuse limits (per phone, per
//! address, site-wide, wrong codes), isolation from admin auth in both
//! directions, sign-out, export, erasure, the operator list (masked), and
//! the `/u/` pages being absent unless configured.

use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{Capabilities, CapabilityError, SmsProvider},
    config::{Config, EndUsersConfig},
    end_user,
    module::Module,
    sdk::{AppMount, ModuleBuilder},
};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

const PHONE: &str = "09121234567";

/// Records messages; can be switched to fail like a provider outage.
#[derive(Default)]
struct Sms {
    sent: Mutex<Vec<(String, String)>>,
    /// `(to, code)` of messages that came in through `send_code`.
    codes: Mutex<Vec<(String, String)>>,
    down: AtomicBool,
}

#[async_trait]
impl SmsProvider for Sms {
    fn id(&self) -> &'static str {
        "test"
    }
    async fn send(&self, to: &str, text: &str) -> Result<String, CapabilityError> {
        if self.down.load(Ordering::SeqCst) {
            return Err(CapabilityError::Unavailable("down".into()));
        }
        let mut s = self.sent.lock().unwrap();
        s.push((to.to_owned(), text.to_owned()));
        Ok(format!("m{}", s.len()))
    }
    async fn send_code(&self, to: &str, code: &str, text: &str) -> Result<String, CapabilityError> {
        let id = self.send(to, text).await?;
        self.codes
            .lock()
            .unwrap()
            .push((to.to_owned(), code.to_owned()));
        Ok(id)
    }
}

struct T {
    app: Router,
    state: AppState,
    sms: Arc<Sms>,
    _dir: tempfile::TempDir,
}

/// A module with an app mount: with its `[apps]` key, members keep files.
struct Tool;

impl Module for Tool {
    fn manifest(&self) -> &'static str {
        "id = \"tool\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.app_mount(AppMount { prefix: "tool" });
    }
}

async fn setup_with(end_users: Option<EndUsersConfig>) -> T {
    setup_in(tempfile::tempdir().unwrap(), end_users).await
}

/// [`setup_with`] on a data dir that may already hold a theme.
async fn setup_in(dir: tempfile::TempDir, end_users: Option<EndUsersConfig>) -> T {
    let config = Config {
        end_users,
        apps: [("tool".to_owned(), dir.path().join("app"))].into(),
        ..Config::minimal(dir.path())
    };
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule), Box::new(Tool)];
    let sms = Arc::new(Sms::default());
    let caps = Capabilities::default().with_sms(sms.clone());
    let (app, state) = build_app_with(config, modules, caps).await.unwrap();
    T {
        app,
        state,
        sms,
        _dir: dir,
    }
}

async fn setup() -> T {
    setup_with(Some(EndUsersConfig::default())).await
}

fn enc(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

struct Res {
    status: StatusCode,
    headers: axum::http::HeaderMap,
    body: String,
}

impl Res {
    fn cookie(&self) -> Option<String> {
        self.headers
            .get(header::SET_COOKIE)
            .map(|v| v.to_str().unwrap().split(';').next().unwrap().to_owned())
    }
    fn location(&self) -> Option<&str> {
        self.headers
            .get(header::LOCATION)
            .map(|v| v.to_str().unwrap())
    }
}

async fn call(
    t: &T,
    method: &str,
    uri: &str,
    from: &str,
    cookie: Option<&str>,
    form: &[(&str, &str)],
) -> Res {
    let peer: SocketAddr = format!("{from}:40000").parse().unwrap();
    let mut b = Request::builder()
        .method(method)
        .uri(uri)
        .extension(ConnectInfo(peer));
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    let body = if method == "POST" {
        b = b.header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
        form.iter()
            .map(|(k, v)| format!("{k}={}", enc(v)))
            .collect::<Vec<_>>()
            .join("&")
    } else {
        String::new()
    };
    let res = t
        .app
        .clone()
        .oneshot(b.body(Body::from(body)).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    Res {
        status,
        headers,
        body: String::from_utf8_lossy(&bytes).into_owned(),
    }
}

async fn ask_code(t: &T, from: &str, phone: &str) -> Res {
    call(t, "POST", "/u/sign-in", from, None, &[("phone", phone)]).await
}

fn last_code(t: &T) -> String {
    let sent = t.sms.sent.lock().unwrap();
    let text = &sent.last().expect("an sms").1;
    text.chars().filter(char::is_ascii_digit).collect()
}

async fn verify(t: &T, from: &str, phone: &str, code: &str) -> Res {
    call(
        t,
        "POST",
        "/u/verify",
        from,
        None,
        &[("phone", phone), ("code", code), ("next", "/files/x")],
    )
    .await
}

/// A full sign-in; returns the `karb_member=...` cookie pair.
async fn sign_in(t: &T, from: &str, phone: &str) -> String {
    let r = ask_code(t, from, phone).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let r = verify(t, from, phone, &last_code(t)).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    assert_eq!(r.location(), Some("/files/x"));
    let c = r.cookie().unwrap();
    assert!(c.starts_with("karb_member="));
    c
}

async fn admin_cookie(t: &T) -> String {
    create_user(&t.state.pool, "owner", "pw-123456", "admin")
        .await
        .unwrap();
    let res = t
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": "owner", "password": "pw-123456"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(res.status().is_success());
    res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

fn json_of(r: &Res) -> Value {
    serde_json::from_str(&r.body).unwrap_or(Value::Null)
}

#[tokio::test]
async fn sign_in_page_is_rtl_on_the_theme_and_absent_unless_configured() {
    let t = setup().await;
    let r = call(&t, "GET", "/u/sign-in", "198.51.100.1", None, &[]).await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.contains("dir=\"rtl\"") && r.body.contains("var(--color-"));
    assert!(r.body.contains("name=\"phone\"") && r.body.contains("/u/sign-in"));
    assert_eq!(r.headers[header::CACHE_CONTROL], "no-store");

    let off = setup_with(None).await;
    for (m, uri) in [
        ("GET", "/u/sign-in"),
        ("POST", "/u/sign-in"),
        ("POST", "/u/verify"),
        ("GET", "/u/account"),
        ("GET", "/u/me"),
    ] {
        let r = call(&off, m, uri, "198.51.100.1", None, &[("phone", PHONE)]).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{m} {uri}");
    }
    assert!(off.sms.sent.lock().unwrap().is_empty());
    // The operator's list says why it is empty: sign-in is off.
    let admin = admin_cookie(&off).await;
    let r = call(
        &off,
        "GET",
        "/v1/end-users",
        "198.51.100.1",
        Some(&admin),
        &[],
    )
    .await;
    assert_eq!(json_of(&r)["sign_in"]["enabled"], false);
}

#[tokio::test]
async fn a_code_by_sms_signs_in_and_names_the_subject() {
    let t = setup().await;
    let r = ask_code(&t, "198.51.100.1", "+98 912 123 4567").await;
    assert_eq!(r.status, StatusCode::OK);
    // The text shows only the last four digits (the number rides along in
    // a hidden field of the person's own, uncached page).
    assert!(r.body.contains("•••4567"));
    assert_eq!(r.body.matches("09121234567").count(), 1);
    {
        let sent = t.sms.sent.lock().unwrap();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].0, PHONE);
    }
    assert_eq!(last_code(&t).len(), 6);
    // The code went out through the one-time-code route, with the same text.
    assert_eq!(
        *t.sms.codes.lock().unwrap(),
        vec![(PHONE.to_owned(), last_code(&t))]
    );
    let r = verify(&t, "198.51.100.1", PHONE, &last_code(&t)).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    let set = r.headers[header::SET_COOKIE].to_str().unwrap().to_owned();
    assert!(
        set.contains("HttpOnly") && set.contains("SameSite=Lax"),
        "{set}"
    );
    let cookie = r.cookie().unwrap();

    let me = call(&t, "GET", "/u/me", "198.51.100.1", Some(&cookie), &[]).await;
    assert_eq!(me.status, StatusCode::OK);
    let subject = json_of(&me)["subject_id"].as_str().unwrap().to_owned();
    // The subject is a random id: it never carries the phone (a short
    // substring like "912" can occur in random hex by chance).
    assert!(!subject.is_empty() && !subject.contains("9121234567"));

    let acct = call(&t, "GET", "/u/account", "198.51.100.1", Some(&cookie), &[]).await;
    assert_eq!(acct.status, StatusCode::OK);
    assert!(acct.body.contains("•••4567"));
    assert!(acct.body.contains("۱۴۰"), "Jalali year: {}", acct.body);

    // Nobody signed in: 401 and a redirect to the sign-in page.
    let anon = call(&t, "GET", "/u/me", "198.51.100.1", None, &[]).await;
    assert_eq!(anon.status, StatusCode::UNAUTHORIZED);
    let anon = call(&t, "GET", "/u/account", "198.51.100.1", None, &[]).await;
    assert_eq!(anon.location(), Some("/u/sign-in"));
}

#[tokio::test]
async fn an_end_user_session_never_opens_the_dashboard_or_the_admin_api() {
    let t = setup().await;
    let member = sign_in(&t, "198.51.100.1", PHONE).await;
    let token = member.split_once('=').unwrap().1.to_owned();
    // Neither the member cookie nor its token under the admin cookie name.
    for cookie in [member.clone(), format!("karb_session={token}")] {
        for uri in [
            "/v1/auth/me",
            "/v1/end-users",
            "/v1/reads/kernel.wallet",
            "/v1/site/info",
        ] {
            let r = call(&t, "GET", uri, "198.51.100.1", Some(&cookie), &[]).await;
            assert_eq!(r.status, StatusCode::UNAUTHORIZED, "{cookie} {uri}");
        }
    }
    // And an admin session is no end-user subject.
    let admin = admin_cookie(&t).await;
    let r = call(&t, "GET", "/u/me", "198.51.100.1", Some(&admin), &[]).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    let admin_token = admin.split_once('=').unwrap().1;
    let r = call(
        &t,
        "GET",
        "/u/me",
        "198.51.100.1",
        Some(&format!("karb_member={admin_token}")),
        &[],
    )
    .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn codes_are_throttled_per_phone() {
    let t = setup().await;
    // The resend gap: a second request within a minute sends nothing new.
    assert_eq!(
        ask_code(&t, "198.51.100.1", PHONE).await.status,
        StatusCode::OK
    );
    let r = ask_code(&t, "198.51.100.2", PHONE).await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.contains("صبر کنید"));
    assert_eq!(t.sms.sent.lock().unwrap().len(), 1);
    // Five codes an hour per phone, from any address: clear the resend gap
    // between requests by dropping the live code.
    for i in 0..4 {
        sqlx::query("DELETE FROM end_user_code")
            .execute(&t.state.pool)
            .await
            .unwrap();
        let r = ask_code(&t, &format!("198.51.100.{}", 10 + i), PHONE).await;
        assert_eq!(r.status, StatusCode::OK, "code {}", i + 2);
    }
    sqlx::query("DELETE FROM end_user_code")
        .execute(&t.state.pool)
        .await
        .unwrap();
    let r = ask_code(&t, "198.51.100.50", PHONE).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    assert!(r.headers.contains_key(header::RETRY_AFTER));
    assert_eq!(t.sms.sent.lock().unwrap().len(), 5);
    // Another phone still gets one.
    assert_eq!(
        ask_code(&t, "198.51.100.50", "09351112233").await.status,
        StatusCode::OK
    );
}

#[tokio::test]
async fn codes_are_throttled_per_address_and_site_wide() {
    let t = setup().await;
    for i in 0..10 {
        let r = ask_code(&t, "203.0.113.7", &format!("0912000{i:04}")).await;
        assert_eq!(r.status, StatusCode::OK, "phone {i}");
    }
    let r = ask_code(&t, "203.0.113.7", "09129999999").await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(t.sms.sent.lock().unwrap().len(), 10);

    let capped = setup_with(Some(EndUsersConfig { codes_per_hour: 3 })).await;
    for i in 0..3 {
        let r = ask_code(
            &capped,
            &format!("203.0.113.{}", 20 + i),
            &format!("0935000{i:04}"),
        )
        .await;
        assert_eq!(r.status, StatusCode::OK);
    }
    let r = ask_code(&capped, "203.0.113.99", "09350009999").await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(capped.sms.sent.lock().unwrap().len(), 3);
}

#[tokio::test]
async fn wrong_codes_burn_the_code_and_are_throttled_per_address() {
    let t = setup().await;
    ask_code(&t, "198.51.100.1", PHONE).await;
    let right = last_code(&t);
    let bad = format!("{:06}", (right.parse::<u32>().unwrap() + 1) % 1_000_000);
    for _ in 0..4 {
        let r = verify(&t, "198.51.100.1", PHONE, &bad).await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(r.body.contains("کد درست نیست"));
    }
    let r = verify(&t, "198.51.100.1", PHONE, &bad).await;
    assert!(r.body.contains("باطل شد"));
    // Burnt: the right code no longer works.
    let r = verify(&t, "198.51.100.1", PHONE, &right).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(r.cookie().is_none());

    // 20 wrong codes from one address block it, across phones.
    for i in 0..14 {
        let r = verify(&t, "198.51.100.1", &format!("0935000{i:04}"), "000000").await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{i}");
    }
    let r = verify(&t, "198.51.100.1", "09350001111", "000000").await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    // Another address is unaffected.
    sqlx::query("DELETE FROM end_user_code")
        .execute(&t.state.pool)
        .await
        .unwrap();
    sign_in(&t, "198.51.100.2", PHONE).await;
}

#[tokio::test]
async fn a_failed_sms_leaves_no_live_code_and_the_honeypot_sends_nothing() {
    let t = setup().await;
    t.sms.down.store(true, Ordering::SeqCst);
    let r = ask_code(&t, "198.51.100.1", PHONE).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    let codes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM end_user_code")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(codes, 0);
    t.sms.down.store(false, Ordering::SeqCst);
    // No resend gap after a failure.
    assert_eq!(
        ask_code(&t, "198.51.100.1", PHONE).await.status,
        StatusCode::OK
    );

    let r = call(
        &t,
        "POST",
        "/u/sign-in",
        "198.51.100.3",
        None,
        &[("phone", "09350000000"), ("website", "spam")],
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(t.sms.sent.lock().unwrap().len(), 1);

    let r = ask_code(&t, "198.51.100.3", "02112345678").await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn cross_origin_posts_are_refused_and_next_stays_on_site() {
    let t = setup().await;
    let res = t
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/u/sign-in")
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .header("sec-fetch-site", "cross-site")
                .body(Body::from(format!("phone={PHONE}")))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
    assert!(t.sms.sent.lock().unwrap().is_empty());

    ask_code(&t, "198.51.100.1", PHONE).await;
    let r = call(
        &t,
        "POST",
        "/u/verify",
        "198.51.100.1",
        None,
        &[
            ("phone", PHONE),
            ("code", &last_code(&t)),
            ("next", "//evil.example/"),
        ],
    )
    .await;
    assert_eq!(r.location(), Some("/u/account"));
}

#[tokio::test]
async fn sign_out_export_and_erase() {
    let t = setup().await;
    let a = sign_in(&t, "198.51.100.1", PHONE).await;
    sqlx::query("DELETE FROM end_user_code")
        .execute(&t.state.pool)
        .await
        .unwrap();
    let b = sign_in(&t, "198.51.100.1", PHONE).await;

    let r = call(&t, "POST", "/u/sign-out", "198.51.100.1", Some(&a), &[]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert!(
        r.headers[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .contains("Max-Age=0")
    );
    let r = call(&t, "GET", "/u/me", "198.51.100.1", Some(&a), &[]).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);

    let r = call(
        &t,
        "GET",
        "/u/account/export",
        "198.51.100.1",
        Some(&b),
        &[],
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(
        r.headers[header::CONTENT_DISPOSITION]
            .to_str()
            .unwrap()
            .contains("attachment")
    );
    let data = json_of(&r);
    assert_eq!(data["phone"], PHONE);
    assert_eq!(data["sessions"].as_array().unwrap().len(), 1);

    // Erase needs the confirmation box.
    let r = call(
        &t,
        "POST",
        "/u/account/erase",
        "198.51.100.1",
        Some(&b),
        &[],
    )
    .await;
    assert_eq!(r.location(), Some("/u/account?erase_error=1"));
    let r = call(
        &t,
        "POST",
        "/u/account/erase",
        "198.51.100.1",
        Some(&b),
        &[("confirm", "yes")],
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(
        r.headers[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .contains("Max-Age=0")
    );
    let r = call(&t, "GET", "/u/me", "198.51.100.1", Some(&b), &[]).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM end_user")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
    let events: Vec<String> = sqlx::query_scalar(
        "SELECT event FROM event_log WHERE entity_type = 'end_user' ORDER BY seq",
    )
    .fetch_all(&t.state.pool)
    .await
    .unwrap();
    assert_eq!(
        events,
        ["end_user.created", "end_user.exported", "end_user.erased"]
    );
}

/// `answer` without the texts that are wholly an id or a time.
fn without_ids_and_times(answer: &Value) -> Value {
    let id = |s: &str| s.len() == 36 && s.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-');
    let time = |s: &str| chrono::DateTime::parse_from_rfc3339(s).is_ok();
    match answer {
        Value::String(s) if id(s) || time(s) => Value::Null,
        Value::Array(a) => a.iter().map(without_ids_and_times).collect(),
        Value::Object(o) => o
            .iter()
            .map(|(k, v)| (k.clone(), without_ids_and_times(v)))
            .collect::<serde_json::Map<_, _>>()
            .into(),
        other => other.clone(),
    }
}

#[tokio::test]
async fn the_operator_list_masks_phones_and_refuses_agents() {
    let t = setup().await;
    sign_in(&t, "198.51.100.1", PHONE).await;
    sign_in(&t, "198.51.100.1", "09351112233").await;
    let admin = admin_cookie(&t).await;

    let r = call(
        &t,
        "GET",
        "/v1/end-users",
        "198.51.100.1",
        Some(&admin),
        &[],
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let page = json_of(&r);
    assert_eq!(page["total"], 2);
    assert_eq!(page["rows"].as_array().unwrap().len(), 2);
    assert_eq!(
        page["rows"][0]["cells"]["phone"],
        json!({"state": "masked"})
    );
    assert!(!r.body.contains("1234567") && !r.body.contains("1112233"));

    let r = call(
        &t,
        "GET",
        "/v1/end-users?phone=%2B989351112233",
        "198.51.100.1",
        Some(&admin),
        &[],
    )
    .await;
    let page = json_of(&r);
    assert_eq!(page["rows"].as_array().unwrap().len(), 1);
    let id = page["rows"][0]["key"].as_str().unwrap().to_owned();
    assert_eq!(page["sign_in"], json!({"enabled": true, "sms": true}));

    // The last four digits find the account; the phone stays masked.
    let r = call(
        &t,
        "GET",
        "/v1/end-users?phone=2233",
        "198.51.100.1",
        Some(&admin),
        &[],
    )
    .await;
    let page = json_of(&r);
    assert_eq!(page["rows"].as_array().unwrap().len(), 1);
    assert_eq!(page["rows"][0]["key"], id.as_str());
    assert_eq!(
        page["rows"][0]["cells"]["phone"],
        json!({"state": "masked"})
    );
    // The number nowhere; then its beginning, outside the ids and times, which
    // can hold any four digits by chance.
    assert!(
        !r.body.contains("1112233") && !without_ids_and_times(&page).to_string().contains("0935"),
        "a phone in the list: {}",
        r.body
    );

    // Paging.
    let r = call(
        &t,
        "GET",
        "/v1/end-users?limit=1",
        "198.51.100.1",
        Some(&admin),
        &[],
    )
    .await;
    let page = json_of(&r);
    assert!(page["next"].is_string());

    // Erase by the operator (same-origin guard: no Origin header here).
    let r = call(
        &t,
        "POST",
        &format!("/v1/end-users/{id}/erase"),
        "198.51.100.1",
        Some(&admin),
        &[],
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let r = call(
        &t,
        "POST",
        &format!("/v1/end-users/{id}/erase"),
        "198.51.100.1",
        Some(&admin),
        &[],
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    // An agent account is refused whatever its permissions.
    sqlx::query("UPDATE users SET kind = 'agent' WHERE username = 'owner'")
        .execute(&t.state.pool)
        .await
        .unwrap();
    let r = call(
        &t,
        "GET",
        "/v1/end-users",
        "198.51.100.1",
        Some(&admin),
        &[],
    )
    .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
}

/// `kernel.members` beside the old list: the same accounts, the same right,
/// for a person only, and no number in any form.
#[tokio::test]
async fn the_kernels_member_read_is_the_old_list_without_the_numbers() {
    let t = setup().await;
    sign_in(&t, "198.51.100.1", PHONE).await;
    sign_in(&t, "198.51.100.1", "09351112233").await;
    let admin = admin_cookie(&t).await;
    let get = async |uri: &str| call(&t, "GET", uri, "198.51.100.1", Some(&admin), &[]).await;
    for query in ["", "?limit=1", "?phone=2233", "?phone=%2B989351112233"] {
        let old = json_of(&get(&format!("/v1/end-users{query}")).await);
        let r = get(&format!("/v1/reads/kernel.members{query}")).await;
        assert_eq!(r.status, StatusCode::OK, "{query}: {}", r.body);
        let new = json_of(&r);
        assert_eq!(new["page"]["total"], old["total"], "{query}");
        assert_eq!(new["page"]["next"], old["next"], "{query}");
        let old: Vec<Value> = old["rows"].as_array().unwrap().clone();
        let of = |row: &Value| {
            let cell = |name: &str| row["cells"][name]["value"].clone();
            json!({"id": row["key"], "created_at": cell("created_at"),
                "last_seen_at": cell("last_seen_at"), "sessions": cell("sessions")})
        };
        let old: Vec<Value> = old.iter().map(of).collect();
        assert_eq!(new["members"], json!(old), "{query}");
        assert!(!r.body.contains("1234567") && !r.body.contains("1112233"));
    }
    let r = get("/v1/reads/kernel.members?limit=x").await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", r.body);

    let nobody = call(
        &t,
        "GET",
        "/v1/reads/kernel.members",
        "198.51.100.1",
        None,
        &[],
    )
    .await;
    assert_eq!(nobody.status, StatusCode::UNAUTHORIZED);
    sqlx::query("UPDATE users SET kind = 'agent' WHERE username = 'owner'")
        .execute(&t.state.pool)
        .await
        .unwrap();
    let r = get("/v1/reads/kernel.members").await;
    assert_eq!(r.status, StatusCode::FORBIDDEN, "{}", r.body);
}

// ---- a member's files on erasure and retention ---------------------------

async fn put_file(t: &T, member: &str) -> String {
    let res = t
        .app
        .clone()
        .oneshot(
            Request::post("/v1/storage/small?filename=a.txt")
                .header(header::COOKIE, member)
                .header(header::CONTENT_TYPE, "text/plain")
                .body(Body::from("abc"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let v: Value = serde_json::from_slice(&body).unwrap();
    v["id"].as_str().unwrap().to_owned()
}

async fn count(t: &T, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql)
        .fetch_one(&t.state.pool)
        .await
        .unwrap()
}

const LIVE_FILES: &str = "SELECT COUNT(*) FROM storage_object WHERE state != 'deleted'";
const ACCOUNTS: &str = "SELECT COUNT(*) FROM end_user";

fn blob_path(t: &T, id: &str) -> std::path::PathBuf {
    let key = karb_files::BlobKey::object(id).unwrap();
    t.state.files.local.as_ref().unwrap().object_path(&key)
}

async fn erase_own(t: &T, member: &str) -> Res {
    let form = [("confirm", "yes")];
    call(
        t,
        "POST",
        "/u/account/erase",
        "198.51.100.1",
        Some(member),
        &form,
    )
    .await
}

async fn operator_erase(t: &T, admin: &str, id: &str) -> Res {
    let uri = format!("/v1/end-users/{id}/erase");
    call(t, "POST", &uri, "198.51.100.1", Some(admin), &[]).await
}

async fn subject(t: &T, member: &str) -> String {
    let r = call(t, "GET", "/u/me", "198.51.100.1", Some(member), &[]).await;
    json_of(&r)["subject_id"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn erase_removes_files() {
    let t = setup().await;
    let a = sign_in(&t, "198.51.100.1", PHONE).await;
    let b = sign_in(&t, "198.51.100.1", "09351112233").await;
    let admin = admin_cookie(&t).await;
    let (fa, fb) = (put_file(&t, &a).await, put_file(&t, &b).await);
    let bob = subject(&t, &b).await;

    assert!(blob_path(&t, &fa).exists());
    assert_eq!(erase_own(&t, &a).await.status, StatusCode::OK);
    assert!(!blob_path(&t, &fa).exists());
    assert!(blob_path(&t, &fb).exists(), "another member's file stays");
    assert_eq!(count(&t, LIVE_FILES).await, 1);

    let r = operator_erase(&t, &admin, &bob).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert!(!blob_path(&t, &fb).exists());
    assert_eq!(count(&t, LIVE_FILES).await, 0);
    assert_eq!(count(&t, ACCOUNTS).await, 0);
}

#[tokio::test]
async fn erasing_a_subject_with_no_account_touches_no_files() {
    let t = setup().await;
    let admin = admin_cookie(&t).await;
    let ctx = karb_core::ctx::Ctx {
        actor: karb_core::auth::Actor::system(),
        clock: t.state.clock.clone(),
        ids: t.state.ids.clone(),
        cause: None,
        lang: None,
    };
    t.state
        .files
        .storage
        .put_small(
            &ctx,
            "site",
            karb_files::Kind::File,
            "a",
            "text/plain",
            b"a".to_vec(),
        )
        .await
        .unwrap();
    let r = operator_erase(&t, &admin, "site").await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert_eq!(count(&t, LIVE_FILES).await, 1);
}

#[tokio::test]
async fn a_file_that_will_not_delete_keeps_the_account() {
    let t = setup().await;
    let a = sign_in(&t, "198.51.100.1", PHONE).await;
    let admin = admin_cookie(&t).await;
    let id = put_file(&t, &a).await;
    let alice = subject(&t, &a).await;
    // A directory where the object was: removing it fails.
    let path = blob_path(&t, &id);
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();

    let r = erase_own(&t, &a).await;
    assert_eq!(r.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(r.cookie().is_none(), "still signed in, to try again");
    let r = operator_erase(&t, &admin, &alice).await;
    assert_eq!(r.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(count(&t, ACCOUNTS).await, 1);
}

#[tokio::test]
async fn a_file_that_lands_during_erasure_is_removed_too() {
    let t = setup().await;
    let a = sign_in(&t, "198.51.100.1", PHONE).await;
    // Stands in for an upload finishing after the first pass over the files.
    sqlx::query(
        "CREATE TRIGGER late_upload AFTER DELETE ON end_user BEGIN
           INSERT INTO storage_object (id, subject_id, kind, blob_key, filename, content_type,
                                       declared_bytes, size_bytes, state, created_at)
           VALUES ('late', OLD.id, 'file', 'o/late', 'a', 'text/plain', 1, 1, 'ready',
                   OLD.created_at);
         END",
    )
    .execute(&t.state.pool)
    .await
    .unwrap();
    assert_eq!(erase_own(&t, &a).await.status, StatusCode::OK);
    assert_eq!(count(&t, LIVE_FILES).await, 0);
}

#[tokio::test]
async fn inactive_member_with_files_is_kept() {
    let t = setup().await;
    let a = sign_in(&t, "198.51.100.1", PHONE).await;
    sign_in(&t, "198.51.100.1", "09351112233").await;
    put_file(&t, &a).await;
    let alice = subject(&t, &a).await;
    let later = t.state.clock.now() + chrono::Duration::days(end_user::INACTIVE_DAYS + 1);
    let swept = end_user::sweep(&t.state.pool, &[], later).await.unwrap();
    assert_eq!(swept.accounts, 1);
    let left: Vec<String> = sqlx::query_scalar("SELECT id FROM end_user")
        .fetch_all(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(left, [alice]);
}

#[tokio::test]
async fn a_file_already_gone_does_not_stop_erasure() {
    let t = setup().await;
    let a = sign_in(&t, "198.51.100.1", PHONE).await;
    put_file(&t, &a).await;
    put_file(&t, &a).await;
    // Deleting one marks the other gone, as a concurrent delete would.
    sqlx::query(
        "CREATE TRIGGER gone AFTER UPDATE OF state ON storage_object
         WHEN NEW.state = 'deleted' BEGIN
           UPDATE storage_object SET state = 'deleted' WHERE state != 'deleted';
         END",
    )
    .execute(&t.state.pool)
    .await
    .unwrap();
    assert_eq!(erase_own(&t, &a).await.status, StatusCode::OK);
    assert_eq!(count(&t, ACCOUNTS).await, 0);
}

// ---- #448: the pages in the site's language ---------------------------------

/// An obviously made-up number for the language tests.
const FAKE: &str = "09120000000";

/// The lines of the page's own part (inside `<div class="member">`, after its
/// style), trimmed, without the empty ones.
fn member_lines(body: &str) -> Vec<String> {
    let from = body
        .find("<div class=\"member\">")
        .expect("the member part");
    let to = body[from..].find("</main>").expect("the end of main") + from;
    body[from..to]
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect()
}

fn title_of(body: &str) -> &str {
    let from = body.find("<title>").expect("a title") + "<title>".len();
    let to = body[from..].find("</title>").expect("the title's end") + from;
    &body[from..to]
}

/// A code that is not the one just sent.
fn other_code(t: &T) -> String {
    format!(
        "{:06}",
        (last_code(t).parse::<u32>().unwrap() + 1) % 1_000_000
    )
}

/// The words of a Persian site, as they were before the pages learnt other
/// languages: every step, line for line.
#[tokio::test]
async fn a_persian_site_keeps_its_words_on_every_step() {
    let t = setup().await;
    publish_privacy(&t).await;
    let name = t.state.live.site().name.clone();
    let ip = "198.51.100.1";

    // The number step.
    let r = call(&t, "GET", "/u/sign-in?next=/files/x", ip, None, &[]).await;
    assert!(r.body.contains("<html lang=\"fa\" dir=\"rtl\""));
    assert_eq!(title_of(&r.body), format!("ورود · {name}"));
    assert_eq!(
        member_lines(&r.body),
        [
            "<div class=\"member\">",
            "<h1>ورود</h1>",
            "<p class=\"muted\">شمارهٔ موبایلتان را بنویسید؛ یک کد ۶ رقمی با پیامک برایتان می‌فرستیم. اگر حساب نداشته باشید، با همین کار ساخته می‌شود.</p>",
            "<form class=\"lead\" method=\"post\" action=\"/u/sign-in\">",
            "<div class=\"hp\" aria-hidden=\"true\"><input type=\"text\" name=\"website\" value=\"\" tabindex=\"-1\" autocomplete=\"off\"></div>",
            "<input type=\"hidden\" name=\"next\" value=\"&#x2f;files&#x2f;x\">",
            "<label>شمارهٔ موبایل<input type=\"tel\" name=\"phone\" inputmode=\"tel\" dir=\"ltr\" maxlength=\"20\" required autocomplete=\"tel\" placeholder=\"09xxxxxxxxx\" autofocus></label>",
            "<button type=\"submit\">فرستادن کد</button>",
            "</form>",
            "<p class=\"muted\">با ورود، <a href=\"/privacy\">شیوهٔ نگه‌داری اطلاعات</a> را می‌پذیرید.</p>",
            "</div>",
        ]
    );

    // A number that is not one.
    let r = ask_code(&t, ip, "02112345678").await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(r.body.contains(
        "<p class=\"error\" role=\"alert\" id=\"member-error\">شمارهٔ موبایل درست نیست. یک شمارهٔ موبایل ایرانی بنویسید، مثل ۰۹۱۲۱۲۳۴۵۶۷.</p>"
    ));
    assert!(
        r.body
            .contains(" aria-invalid=\"true\" aria-describedby=\"member-error\"></label>")
    );

    // The code step.
    let r = call(
        &t,
        "POST",
        "/u/sign-in",
        ip,
        None,
        &[("phone", FAKE), ("next", "/files/x")],
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(title_of(&r.body), format!("ورود · {name}"));
    assert_eq!(
        member_lines(&r.body),
        [
            "<div class=\"member\">",
            "<h1>کد را وارد کنید</h1>",
            "<p>کد به شماره‌ای که به <span class=\"ltr\">•••0000</span> ختم می‌شود فرستاده شد و ۳ دقیقه اعتبار دارد.</p>",
            "<form class=\"lead\" method=\"post\" action=\"/u/verify\">",
            "<input type=\"hidden\" name=\"phone\" value=\"09120000000\">",
            "<input type=\"hidden\" name=\"next\" value=\"&#x2f;files&#x2f;x\">",
            "<label>کد ورود<input class=\"code-input\" type=\"text\" name=\"code\" inputmode=\"numeric\" autocomplete=\"one-time-code\" maxlength=\"6\" required autofocus></label>",
            "<button type=\"submit\">ورود</button>",
            "</form>",
            "<p class=\"muted\"><a href=\"/u/sign-in?next=%2Ffiles%2Fx\">شماره را عوض کنید یا کد تازه بگیرید</a></p>",
            "</div>",
        ]
    );
    let code = last_code(&t);
    let text = t.sms.sent.lock().unwrap().last().unwrap().1.clone();
    assert!(text == format!("کد ورود شما به {name}: {code}\nاین کد را به کسی ندهید."));

    // Asked again too soon, then a wrong code.
    let r = ask_code(&t, ip, FAKE).await;
    let notice = member_lines(&r.body)
        .into_iter()
        .find(|l| l.starts_with("<p class=\"notice\""))
        .expect("a notice");
    let secs = notice
        .strip_prefix("<p class=\"notice\" role=\"status\">کد قبلی هنوز معتبر است. برای کد تازه ")
        .and_then(|l| l.strip_suffix(" ثانیهٔ دیگر صبر کنید.</p>"))
        .expect("the words of the notice");
    assert!(!secs.is_empty() && secs.chars().all(|c| ('۰'..='۹').contains(&c)));
    let r = verify(&t, ip, FAKE, &other_code(&t)).await;
    assert!(r.body.contains(
        "<p class=\"error\" role=\"alert\" id=\"member-error\">کد درست نیست. ۴ بار دیگر می‌توانید امتحان کنید.</p>"
    ));

    // The account.
    let member = sign_in(&t, ip, FAKE).await;
    let r = call(&t, "GET", "/u/account", ip, Some(&member), &[]).await;
    assert_eq!(title_of(&r.body), format!("حساب کاربری · {name}"));
    let today = t
        .state
        .clock
        .now()
        .with_timezone(&t.state.config.tz())
        .date_naive();
    let (y, m, d) = {
        use chrono::Datelike;
        karb_core::jalali::to_jalali(today.year(), today.month(), today.day())
    };
    let since = karb_core::jalali::persian_digits(&format!(
        "{d} {} {y}",
        karb_core::jalali::MONTHS[(m - 1) as usize]
    ));
    assert_eq!(
        member_lines(&r.body),
        [
            "<div class=\"member\">".to_owned(),
            "<h1>حساب کاربری</h1>".to_owned(),
            "<dl>".to_owned(),
            "<dt>شمارهٔ موبایل</dt><dd><span class=\"ltr\">•••0000</span></dd>".to_owned(),
            format!("<dt>عضو از</dt><dd>{since}</dd>"),
            "<dt>ورودهای فعال</dt><dd>۱</dd>".to_owned(),
            "</dl>".to_owned(),
            "<div class=\"actions\">".to_owned(),
            "<a class=\"btn secondary\" href=\"/u/account/export\" download>دریافت اطلاعات من</a>".to_owned(),
            "<form method=\"post\" action=\"/u/sign-out\"><button type=\"submit\" class=\"secondary\">خروج</button></form>".to_owned(),
            "</div>".to_owned(),
            "<details>".to_owned(),
            "<summary>پاک کردن حساب</summary>".to_owned(),
            "<form class=\"lead\" method=\"post\" action=\"/u/account/erase\">".to_owned(),
            "<p>حساب و همهٔ ورودهای شما پاک می‌شود و برنمی‌گردد. ممکن است تا ۳۰ روز در نسخه‌های پشتیبان بماند.</p>".to_owned(),
            "<label class=\"check\"><input type=\"checkbox\" name=\"confirm\" value=\"yes\" required>می‌خواهم حسابم پاک شود.</label>".to_owned(),
            "<button type=\"submit\" class=\"danger\">پاک کردن حساب</button>".to_owned(),
            "</form>".to_owned(),
            "</details>".to_owned(),
            "</div>".to_owned(),
        ]
    );
    let r = call(
        &t,
        "GET",
        "/u/account?erase_error=1",
        ip,
        Some(&member),
        &[],
    )
    .await;
    assert!(r.body.contains(
        "<p class=\"error\" role=\"alert\" tabindex=\"-1\" autofocus>برای پاک کردن حساب، گزینهٔ تأیید را بزنید.</p>"
    ));

    // Erased.
    let r = erase_own(&t, &member).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(title_of(&r.body), format!("حساب کاربری · {name}"));
    assert_eq!(
        member_lines(&r.body),
        [
            "<div class=\"member\">",
            "<h1>حساب پاک شد</h1>",
            "<p>حساب شما و ورودهایش پاک شد. هر وقت بخواهید می‌توانید دوباره وارد شوید.</p>",
            "<p><a href=\"/\">بازگشت به صفحهٔ اصلی</a></p>",
            "</div>",
        ]
    );

    // The remaining messages: a burnt code, no live code, too many requests,
    // and a message that could not go out.
    let t = setup_with(Some(EndUsersConfig { codes_per_hour: 2 })).await;
    ask_code(&t, ip, FAKE).await;
    let bad = other_code(&t);
    for _ in 0..4 {
        verify(&t, ip, FAKE, &bad).await;
    }
    let r = verify(&t, ip, FAKE, &bad).await;
    assert!(r.body.contains(
        "<p class=\"error\" role=\"alert\" id=\"member-error\">کد چند بار اشتباه وارد شد و باطل شد. یک کد تازه بگیرید.</p>"
    ));
    let r = verify(&t, ip, FAKE, &bad).await;
    assert!(r.body.contains(
        "<p class=\"error\" role=\"alert\" id=\"member-error\">این کد دیگر معتبر نیست. یک کد تازه بگیرید.</p>"
    ));
    t.sms.down.store(true, Ordering::SeqCst);
    let r = ask_code(&t, ip, "09120000001").await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(r.body.contains(
        "<p class=\"error\" role=\"alert\" id=\"member-error\">فرستادن پیامک الان ممکن نشد. چند دقیقهٔ دیگر دوباره امتحان کنید.</p>"
    ));
    let r = ask_code(&t, ip, "09120000002").await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    assert!(r.body.contains(
        "<p class=\"error\" role=\"alert\" id=\"member-error\">درخواست‌ها بیش از حد بود. کمی بعد دوباره امتحان کنید.</p>"
    ));
}

/// Makes `code` the site's base language and gives the site a name in it.
async fn speak(t: &T, code: &str, name: &str) {
    let owner = karb_core::ctx::Ctx::system(karb_core::auth::Actor {
        sub: "owner".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: karb_core::auth::ActorKind::Human,
    });
    for (group, value) in [
        ("languages", json!({"base": code, "enabled": []})),
        (
            "site",
            json!({"name": name, "tagline": "", "primary_color": "#16235A", "show_tagline": true}),
        ),
    ] {
        t.state
            .commands
            .run(
                &owner,
                "settings.update",
                json!({"group": group, "version": 0, "value": value}),
            )
            .await
            .unwrap_or_else(|e| panic!("{group}: {e:?}"));
    }
    // The running copy of the site settings follows on an event.
    for _ in 0..500 {
        if t.state.live.site().name == name {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("the site's new name did not reach the running copy");
}

/// The page's own part and its title, as one text.
fn own_text(body: &str) -> String {
    format!("{}\n{}", title_of(body), member_lines(body).join("\n"))
}

/// `(key, fa, ar, en)` for every `member_*` key of the wording table.
fn member_wording() -> Vec<(String, &'static str, &'static str, &'static str)> {
    use karb_core::text::Lang;
    use karb_server::wording::t;
    let keys: Vec<String> = include_str!("../../words/src/wording.rs")
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("\"member_"))
        .filter_map(|l| l.split_once("\" =>"))
        .map(|(k, _)| format!("member_{k}"))
        .collect();
    assert!(keys.len() >= 28, "{keys:?}");
    keys.into_iter()
        .map(|k| {
            let (fa, ar, en) = (t(Lang::Fa, &k), t(Lang::Ar, &k), t(Lang::En, &k));
            (k, fa, ar, en)
        })
        .collect()
}

/// The pieces of a wording between its `{marks}` and line breaks.
fn pieces(text: &str) -> Vec<String> {
    let mut out = vec![];
    for line in text.lines() {
        let mut rest = line;
        while let Some((before, after)) = rest.split_once('{') {
            out.push(before.trim().to_owned());
            rest = after.split_once('}').map_or("", |(_, r)| r);
        }
        out.push(rest.trim().to_owned());
    }
    out.retain(|p| p.chars().count() >= 4);
    out
}

/// No Persian wording of these pages is on a page in another language.
fn assert_no_persian_wording(body: &str, what: &str) {
    let table = member_wording();
    let text = own_text(body);
    for (key, fa, _, _) in &table {
        for piece in pieces(fa) {
            // A word Arabic shares with Persian is not a Persian sentence.
            if table.iter().any(|(_, _, ar, _)| ar.contains(&piece)) {
                continue;
            }
            assert!(!text.contains(&piece), "{what}: {key} is in Persian");
        }
    }
    assert!(
        !text.chars().any(|c| ('۰'..='۹').contains(&c)),
        "{what}: a Persian digit"
    );
}

fn error_of(body: &str) -> String {
    member_lines(body)
        .into_iter()
        .find(|l| l.starts_with("<p class=\"error\" role=\"alert\""))
        .and_then(|l| {
            let text = l.split_once('>')?.1.strip_suffix("</p>")?;
            Some(text.to_owned())
        })
        .unwrap_or_default()
}

/// What a site in one language says on these pages.
struct Words {
    lang: &'static str,
    dir: &'static str,
    site: &'static str,
    sign_in: &'static str,
    signed_in: &'static str,
    phone_step: [&'static str; 4],
    code_step: [&'static str; 4],
    signed_in_step: [&'static str; 8],
    erased_step: [&'static str; 3],
    sms: [&'static str; 2],
    wait: &'static str,
    wait_end: &'static str,
    bad_number: &'static str,
    wrong_code: &'static str,
    burnt: &'static str,
    expired: &'static str,
    too_many: &'static str,
    sms_failed: &'static str,
    confirm: &'static str,
}

const ENGLISH: Words = Words {
    lang: "en",
    dir: "ltr",
    site: "The Workshop",
    sign_in: "Sign in",
    signed_in: "Your account",
    phone_step: [
        "<p class=\"muted\">Enter your mobile number; we will send you a 6-digit code by text message. If you do not have an account, this creates one.</p>",
        "<label>Mobile number<input type=\"tel\" name=\"phone\" inputmode=\"tel\" dir=\"ltr\" maxlength=\"20\" required autocomplete=\"tel\" placeholder=\"09xxxxxxxxx\" autofocus></label>",
        "<button type=\"submit\">Send code</button>",
        "<p class=\"muted\">By signing in, you accept <a href=\"/privacy\">how we keep your information</a>.</p>",
    ],
    code_step: [
        "<h1>Enter the code</h1>",
        "<p>The code was sent to the number ending in <span class=\"ltr\">•••0000</span> and is valid for 3 minutes.</p>",
        "<label>Sign-in code<input class=\"code-input\" type=\"text\" name=\"code\" inputmode=\"numeric\" autocomplete=\"one-time-code\" maxlength=\"6\" required autofocus></label>",
        ">Change the number or get a new code</a></p>",
    ],
    signed_in_step: [
        "<dt>Mobile number</dt><dd><span class=\"ltr\">•••0000</span></dd>",
        "<dt>Member since</dt><dd>",
        "<dt>Active sign-ins</dt><dd>1</dd>",
        "download>Download my data</a>",
        "<button type=\"submit\" class=\"secondary\">Sign out</button>",
        "<summary>Erase my account</summary>",
        "<p>Your account and all your sign-ins will be erased and cannot be brought back. It may stay in backups for up to 30 days.</p>",
        "<label class=\"check\"><input type=\"checkbox\" name=\"confirm\" value=\"yes\" required>I want my account erased.</label>",
    ],
    erased_step: [
        "<h1>Account erased</h1>",
        "<p>Your account and its sign-ins were erased. You can sign in again whenever you like.</p>",
        "<p><a href=\"/\">Back to the home page</a></p>",
    ],
    sms: [
        "Your sign-in code for The Workshop: ",
        "\nDo not give this code to anyone.",
    ],
    wait: "The last code is still valid. You can get a new one in ",
    wait_end: " sec.</p>",
    bad_number: "That mobile number is not valid. Enter an Iranian mobile number, like 09121234567.",
    wrong_code: "That code is not right. Tries left: 4.",
    burnt: "The code was entered incorrectly too many times and has been cancelled. Get a new code.",
    expired: "This code is no longer valid. Get a new code.",
    too_many: "Too many requests. Try again shortly.",
    sms_failed: "The text message could not be sent right now. Try again in a few minutes.",
    confirm: "To erase your account, tick the confirmation box.",
};

const ARABIC: Words = Words {
    lang: "ar",
    dir: "rtl",
    site: "الورشة",
    sign_in: "تسجيل الدخول",
    signed_in: "الحساب",
    phone_step: [
        "<p class=\"muted\">اكتب رقم جوالك؛ سنرسل إليك رمزًا من 6 أرقام برسالة نصية. إن لم يكن لديك حساب فسيُنشأ بهذه الخطوة.</p>",
        "<label>رقم الجوال<input type=\"tel\" name=\"phone\" inputmode=\"tel\" dir=\"ltr\" maxlength=\"20\" required autocomplete=\"tel\" placeholder=\"09xxxxxxxxx\" autofocus></label>",
        "<button type=\"submit\">إرسال الرمز</button>",
        "<p class=\"muted\">بتسجيل الدخول فإنك توافق على <a href=\"/privacy\">طريقة حفظ المعلومات</a>.</p>",
    ],
    code_step: [
        "<h1>أدخل الرمز</h1>",
        "<p>أُرسل الرمز إلى الرقم المنتهي بـ <span class=\"ltr\">•••0000</span> وهو صالح لمدة 3 دقائق.</p>",
        "<label>رمز الدخول<input class=\"code-input\" type=\"text\" name=\"code\" inputmode=\"numeric\" autocomplete=\"one-time-code\" maxlength=\"6\" required autofocus></label>",
        ">غيّر الرقم أو اطلب رمزًا جديدًا</a></p>",
    ],
    signed_in_step: [
        "<dt>رقم الجوال</dt><dd><span class=\"ltr\">•••0000</span></dd>",
        "<dt>عضو منذ</dt><dd>",
        "<dt>جلسات الدخول النشطة</dt><dd>1</dd>",
        "download>تنزيل بياناتي</a>",
        "<button type=\"submit\" class=\"secondary\">تسجيل الخروج</button>",
        "<summary>حذف الحساب</summary>",
        "<p>سيُحذف حسابك وكل جلسات دخولك ولا يمكن استرجاعها. قد يبقى في النسخ الاحتياطية حتى 30 يومًا.</p>",
        "<label class=\"check\"><input type=\"checkbox\" name=\"confirm\" value=\"yes\" required>أريد حذف حسابي.</label>",
    ],
    erased_step: [
        "<h1>حُذف الحساب</h1>",
        "<p>حُذف حسابك وجلسات دخوله. يمكنك تسجيل الدخول من جديد متى شئت.</p>",
        "<p><a href=\"/\">العودة إلى الصفحة الرئيسية</a></p>",
    ],
    sms: ["رمز دخولك إلى الورشة: ", "\nلا تعطِ هذا الرمز لأحد."],
    wait: "الرمز السابق ما زال صالحًا. مدة الانتظار لرمز جديد بالثواني: ",
    wait_end: ".</p>",
    bad_number: "رقم الجوال غير صحيح. اكتب رقم جوال إيرانيًا، مثل 09121234567.",
    wrong_code: "الرمز غير صحيح. المحاولات المتبقية: 4.",
    burnt: "أُدخل الرمز خطأً عدة مرات فأُلغي. اطلب رمزًا جديدًا.",
    expired: "هذا الرمز لم يعد صالحًا. اطلب رمزًا جديدًا.",
    too_many: "الطلبات كثيرة جدًا. أعد المحاولة بعد قليل.",
    sms_failed: "تعذّر إرسال الرسالة النصية الآن. أعد المحاولة بعد بضع دقائق.",
    confirm: "لحذف الحساب، ضع علامة على خيار التأكيد.",
};

/// One page of the flow: served fresh every time, in the site's language
/// and direction, with none of the Persian wording.
fn assert_page(r: &Res, w: &Words, title: &str, what: &str) {
    assert_eq!(r.headers[header::CACHE_CONTROL], "no-store", "{what}");
    assert_eq!(r.headers["x-robots-tag"], "noindex", "{what}");
    assert!(
        !member_lines(&r.body).join("\n").contains("<script"),
        "{what}: a script of its own"
    );
    let html = format!("<html lang=\"{}\" dir=\"{}\"", w.lang, w.dir);
    assert!(r.body.contains(&html), "{what}: lang and dir");
    assert!(
        title_of(&r.body) == format!("{title} · {}", w.site),
        "{what}: the title"
    );
    assert_no_persian_wording(&r.body, what);
    if w.lang == "en" {
        let text = own_text(&r.body);
        assert!(
            !text.chars().any(|c| ('\u{600}'..='\u{6ff}').contains(&c)),
            "{what}: not all of it is English"
        );
    }
}

fn assert_has(r: &Res, lines: &[&str], what: &str) {
    let text = member_lines(&r.body).join("\n");
    for line in lines {
        assert!(text.contains(line), "{what}: missing {line}");
    }
}

/// Every step and every message, on a site whose base language is `w.lang`.
async fn the_pages_speak(w: &Words) {
    let t = setup_with(Some(EndUsersConfig { codes_per_hour: 4 })).await;
    publish_privacy(&t).await;
    speak(&t, w.lang, w.site).await;
    let ip = "198.51.100.1";

    // The number step, and a number that is not one.
    let r = call(&t, "GET", "/u/sign-in", ip, None, &[]).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_page(&r, w, w.sign_in, "number step");
    assert_has(&r, &[&format!("<h1>{}</h1>", w.sign_in)], "number step");
    assert_has(&r, &w.phone_step, "number step");
    let r = ask_code(&t, ip, "02112345678").await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_page(&r, w, w.sign_in, "bad number");
    assert_eq!(error_of(&r.body), w.bad_number);
    assert!(t.sms.sent.lock().unwrap().is_empty());

    // The code step and the text message.
    let r = ask_code(&t, ip, FAKE).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_page(&r, w, w.sign_in, "code step");
    assert_has(&r, &w.code_step, "code step");
    assert_has(
        &r,
        &[&format!("<button type=\"submit\">{}</button>", w.sign_in)],
        "code step",
    );
    let code = last_code(&t);
    let text = t.sms.sent.lock().unwrap().last().unwrap().1.clone();
    assert!(text == format!("{}{code}{}", w.sms[0], w.sms[1]));

    // Asked again within the minute: the same step, with a notice.
    let r = ask_code(&t, ip, FAKE).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_page(&r, w, w.sign_in, "asked again");
    let notice = member_lines(&r.body)
        .into_iter()
        .find(|l| l.starts_with("<p class=\"notice\" role=\"status\">"))
        .expect("a notice");
    let secs = notice
        .strip_prefix(&format!("<p class=\"notice\" role=\"status\">{}", w.wait))
        .and_then(|l| l.strip_suffix(w.wait_end))
        .expect("the words of the notice");
    assert!(!secs.is_empty() && secs.chars().all(|c| c.is_ascii_digit()));
    assert_eq!(t.sms.sent.lock().unwrap().len(), 1);

    // A wrong code, then the account.
    let r = verify(&t, ip, FAKE, &other_code(&t)).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_page(&r, w, w.sign_in, "wrong code");
    assert_eq!(error_of(&r.body), w.wrong_code);
    let r = verify(&t, ip, FAKE, &code).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    let member = r.cookie().unwrap();
    let r = call(&t, "GET", "/u/account", ip, Some(&member), &[]).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_page(&r, w, w.signed_in, "account");
    assert_has(&r, &[&format!("<h1>{}</h1>", w.signed_in)], "account");
    assert_has(&r, &w.signed_in_step, "account");
    // The day the account was made: the plain day in the site's zone.
    let today = t
        .state
        .clock
        .now()
        .with_timezone(&t.state.config.tz())
        .format("%Y-%m-%d")
        .to_string();
    assert_has(
        &r,
        &[&format!("{}{today}</dd>", w.signed_in_step[1])],
        "account",
    );
    let r = call(
        &t,
        "GET",
        "/u/account?erase_error=1",
        ip,
        Some(&member),
        &[],
    )
    .await;
    assert_page(&r, w, w.signed_in, "erase not confirmed");
    assert_eq!(error_of(&r.body), w.confirm);

    // Erased.
    let r = erase_own(&t, &member).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_page(&r, w, w.signed_in, "erased");
    assert_has(&r, &w.erased_step, "erased");

    // A code past its time.
    let r = ask_code(&t, ip, "09120000001").await;
    assert_eq!(r.status, StatusCode::OK);
    sqlx::query("UPDATE end_user_code SET expires_at = '2000-01-01T00:00:00.000Z'")
        .execute(&t.state.pool)
        .await
        .unwrap();
    let r = verify(&t, ip, "09120000001", &last_code(&t)).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(r.cookie().is_none());
    assert_page(&r, w, w.sign_in, "expired code");
    assert_eq!(error_of(&r.body), w.expired);

    // A code burnt by wrong tries, then no live code left.
    let r = ask_code(&t, ip, "09120000001").await;
    assert_eq!(r.status, StatusCode::OK);
    let bad = other_code(&t);
    for _ in 0..4 {
        verify(&t, ip, "09120000001", &bad).await;
    }
    let r = verify(&t, ip, "09120000001", &bad).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_page(&r, w, w.sign_in, "burnt code");
    assert_eq!(error_of(&r.body), w.burnt);
    let r = verify(&t, ip, "09120000001", &bad).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_page(&r, w, w.sign_in, "no code left");
    assert_eq!(error_of(&r.body), w.expired);

    // A message that could not go out, then the site's hourly cap.
    t.sms.down.store(true, Ordering::SeqCst);
    let r = ask_code(&t, ip, "09120000002").await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_page(&r, w, w.sign_in, "message not sent");
    assert_eq!(error_of(&r.body), w.sms_failed);
    let r = ask_code(&t, ip, "09120000003").await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    assert!(r.headers.contains_key(header::RETRY_AFTER));
    assert_page(&r, w, w.sign_in, "too many requests");
    assert_eq!(error_of(&r.body), w.too_many);
}

#[tokio::test]
async fn an_english_site_speaks_english_on_every_step() {
    the_pages_speak(&ENGLISH).await;
}

#[tokio::test]
async fn an_arabic_site_speaks_arabic_on_every_step() {
    the_pages_speak(&ARABIC).await;
}

#[test]
fn every_member_wording_exists_in_three_languages() {
    for (key, fa, ar, en) in member_wording() {
        for text in [fa, ar, en] {
            assert!(!text.trim().is_empty() && text != "??", "{key}");
        }
    }
}

/// The pages are never cached and are not listed for search engines.
#[tokio::test]
async fn the_pages_are_never_cached_or_indexed_and_carry_no_script_of_their_own() {
    let t = setup().await;
    let ip = "198.51.100.1";
    let page = |r: &Res| {
        assert_eq!(r.headers[header::CACHE_CONTROL], "no-store");
        assert_eq!(r.headers["x-robots-tag"], "noindex");
        assert!(!member_lines(&r.body).join("\n").contains("<script"));
    };
    page(&call(&t, "GET", "/u/sign-in", ip, None, &[]).await);
    page(&ask_code(&t, ip, FAKE).await);
    let member = sign_in(&t, "198.51.100.2", "09120000001").await;
    page(&call(&t, "GET", "/u/account", ip, Some(&member), &[]).await);
    let r = call(&t, "GET", "/u/account/export", ip, Some(&member), &[]).await;
    assert_eq!(r.headers[header::CACHE_CONTROL], "no-store");
    let r = erase_own(&t, &member).await;
    assert_eq!(r.headers[header::CACHE_CONTROL], "no-store");
    let r = call(&t, "GET", "/sitemap.xml", ip, None, &[]).await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(!r.body.contains("/u/"), "{}", r.body);
}

/// The storefront theme package as a site's `themes/active`, put together
/// the way its `tools/build.py` does with no site overlay.
fn install_storefront(data_dir: &std::path::Path) {
    use std::path::{Path, PathBuf};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../themes");
    let (package, active) = (root.join("storefront"), data_dir.join("themes/active"));
    let strip = |text: &str| {
        // The stub's leading `{#- … -#}` comment is not part of the data.
        match (text.find("{#-"), text.find("-#}")) {
            (Some(a), Some(b)) if a < b => format!("{}{}", &text[..a], &text[b + 3..]),
            _ => text.to_owned(),
        }
        .trim()
        .to_owned()
    };
    let data = strip(&std::fs::read_to_string(package.join("site/data.html")).unwrap());
    let mut stack: Vec<PathBuf> = vec![package.clone()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            let rel = path.strip_prefix(&package).unwrap().to_path_buf();
            let top = rel.components().next().unwrap().as_os_str().to_owned();
            if ["tools", "css", "site", "README.md"]
                .iter()
                .any(|s| top == *s)
            {
                continue;
            }
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let to = active.join(&rel);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            match std::fs::read_to_string(&path) {
                Ok(text) if rel.extension().is_some_and(|e| e == "html") => {
                    std::fs::write(&to, text.replace("{#@site-data#}", &data)).unwrap();
                }
                _ => {
                    std::fs::copy(&path, &to).unwrap();
                }
            }
        }
    }
    let css = std::fs::read_to_string(package.join("css/look.css")).unwrap();
    let base = std::fs::read_to_string(root.join("default/base.html")).unwrap();
    let marker = "</style>\n{%- if theme.look %}";
    assert_eq!(base.matches(marker).count(), 1);
    let with = format!("</style>\n<style>{css}\n</style>\n{{%- if theme.look %}}");
    std::fs::write(active.join("base.html"), base.replace(marker, &with)).unwrap();
}

/// A storefront site has no `member.html` of its own: it gets the engine's,
/// inside the storefront's look, header and footer, in the site's language.
#[tokio::test]
async fn a_storefront_site_renders_the_sign_in_step() {
    let dir = tempfile::tempdir().unwrap();
    install_storefront(dir.path());
    let active = dir.path().join("themes/active");
    assert!(active.join("blocks/header.html").is_file());
    assert!(!active.join("member.html").exists());
    let t = setup_in(dir, Some(EndUsersConfig::default())).await;
    publish_privacy(&t).await;
    let ip = "198.51.100.1";

    let r = call(&t, "GET", "/u/sign-in", ip, None, &[]).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(r.headers[header::CACHE_CONTROL], "no-store");
    // The storefront's look and its header are around the page.
    assert!(r.body.contains("--orange-strong") && r.body.contains("nav-burger"));
    assert!(r.body.contains("<html lang=\"fa\" dir=\"rtl\""));
    assert_has(
        &r,
        &[
            "<h1>ورود</h1>",
            "<label>شمارهٔ موبایل<input type=\"tel\" name=\"phone\"",
            "<button type=\"submit\">فرستادن کد</button>",
        ],
        "storefront, Persian",
    );
    let r = ask_code(&t, ip, FAKE).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_has(&r, &["<h1>کد را وارد کنید</h1>"], "storefront, Persian");

    // The same site in English.
    speak(&t, "en", ENGLISH.site).await;
    let r = call(&t, "GET", "/u/sign-in", ip, None, &[]).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert!(r.body.contains("--orange-strong") && r.body.contains("nav-burger"));
    assert_page(&r, &ENGLISH, ENGLISH.sign_in, "storefront, English");
    assert_has(&r, &ENGLISH.phone_step, "storefront, English");
}

/// Sign-in switched on with no SMS provider: the page says in one sentence
/// that sign-in is not available yet, in the site's language, and offers no
/// form; a posted number is answered the same way.
#[tokio::test]
async fn without_a_provider_the_sign_in_page_says_it_is_not_available() {
    for (lang, words) in [
        ("fa", "ورود کاربران هنوز در این سایت فعال نشده است."),
        ("ar", "تسجيل الدخول غير متاح في هذا الموقع بعد."),
        ("en", "Sign-in is not available on this site yet."),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let config = Config {
            end_users: Some(EndUsersConfig::default()),
            ..Config::minimal(dir.path())
        };
        let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
        let (app, state) = build_app_with(config, modules, Capabilities::default())
            .await
            .unwrap();
        let t = T {
            app,
            state,
            sms: Arc::new(Sms::default()),
            _dir: dir,
        };
        speak(&t, lang, "Site").await;
        let ip = "198.51.100.9";
        let page = call(&t, "GET", "/u/sign-in", ip, None, &[]).await;
        let posted = ask_code(&t, ip, PHONE).await;
        assert_eq!(page.status, StatusCode::OK);
        assert_eq!(posted.status, StatusCode::SERVICE_UNAVAILABLE);
        for r in [page, posted] {
            assert!(r.body.contains(&format!("<p>{words}</p>")), "{lang}");
            assert!(!r.body.contains("action=\"/u/sign-in\""), "{lang}");
            assert!(!r.body.contains("name=\"phone\""), "{lang}");
        }
    }
}

/// Publishes the privacy page: the sign-in page names it from then on.
async fn publish_privacy(t: &T) {
    let admin = admin_cookie(t).await;
    let data = json!({"data": {"slug": "privacy", "title": "حریم خصوصی", "published": true,
                               "doc": {"sections": []}}});
    let res = t
        .app
        .clone()
        .oneshot(
            Request::post("/v1/entities/page")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, admin)
                .body(Body::from(data.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(res.status().is_success(), "{}", res.status());
}

/// The sign-in page links the privacy notice only once it is published.
#[tokio::test]
async fn the_sign_in_page_links_privacy_only_once_published() {
    let t = setup().await;
    let link = "href=\"/privacy\"";
    let page = call(&t, "GET", "/u/sign-in", "10.0.0.1", None, &[]).await;
    assert!(!page.body.contains(link), "{}", page.body);
    publish_privacy(&t).await;
    let page = call(&t, "GET", "/u/sign-in", "10.0.0.1", None, &[]).await;
    assert!(page.body.contains(link), "{}", page.body);
}
