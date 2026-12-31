//! #192: dashboard sign-in with a phone code over `/v1/auth/code*`, and a
//! user adding a verified phone over `/v1/auth/phone*`. Limits: per phone
//! 3 codes per 15 minutes and 10 a day, one per 60 s, per address 10 an
//! hour, a per-site daily cap; no account enumeration; operators need the
//! code and the password; Bale gets the code too when the user linked it.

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
    bot_link,
    capability::{Capabilities, CapabilityError, FakeMessenger, SmsProvider},
    clock::SystemClock,
    config::{AuthConfig, Config},
    module::Module,
    phone_signin,
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

const PHONE: &str = "09121234567";

#[derive(Default)]
struct Sms {
    sent: Mutex<Vec<(String, String)>>,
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
}

struct T {
    app: Router,
    state: AppState,
    sms: Arc<Sms>,
    bale: Arc<FakeMessenger>,
    _dir: tempfile::TempDir,
}

async fn setup_with(per_day: u32) -> T {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        auth: AuthConfig {
            sign_in_codes_per_day: per_day,
        },
        ..Config::minimal(dir.path())
    };
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let sms = Arc::new(Sms::default());
    let bale = Arc::new(FakeMessenger::default());
    let caps = Capabilities::default()
        .with_sms(sms.clone())
        .with_messenger(bale.clone());
    let (app, state) = build_app_with(config, modules, caps).await.unwrap();
    create_user(&state.pool, "owner", "owner-pass-1", "admin")
        .await
        .unwrap();
    phone_signin::set_phone(&state.pool, "owner", PHONE)
        .await
        .unwrap();
    T {
        app,
        state,
        sms,
        bale,
        _dir: dir,
    }
}

async fn setup() -> T {
    setup_with(100).await
}

struct Res {
    status: StatusCode,
    headers: axum::http::HeaderMap,
    body: Value,
}

impl Res {
    fn cookie(&self) -> Option<String> {
        self.headers
            .get(header::SET_COOKIE)
            .map(|v| v.to_str().unwrap().split(';').next().unwrap().to_owned())
    }
    fn code(&self) -> &str {
        self.body["code"].as_str().unwrap_or("")
    }
}

async fn call(
    t: &T,
    method: &str,
    uri: &str,
    from: &str,
    cookie: Option<&str>,
    body: Value,
) -> Res {
    let peer: SocketAddr = format!("{from}:40000").parse().unwrap();
    let mut b = Request::builder()
        .method(method)
        .uri(uri)
        .extension(ConnectInfo(peer))
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    let res = t
        .app
        .clone()
        .oneshot(b.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    Res {
        status,
        headers,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    }
}

/// Asks for a code, then lets the background delivery finish.
async fn ask(t: &T, from: &str, phone: &str) -> Res {
    let r = call(
        t,
        "POST",
        "/v1/auth/code",
        from,
        None,
        json!({"phone": phone}),
    )
    .await;
    settle().await;
    r
}

async fn settle() {
    tokio::time::sleep(std::time::Duration::from_millis(150)).await;
}

async fn verify(t: &T, from: &str, phone: &str, code: &str, password: Option<&str>) -> Res {
    let mut body = json!({"phone": phone, "code": code});
    if let Some(p) = password {
        body["password"] = json!(p);
    }
    call(t, "POST", "/v1/auth/code/verify", from, None, body).await
}

fn last_code(t: &T) -> String {
    let sent = t.sms.sent.lock().unwrap();
    let text = &sent.last().expect("an sms").1;
    text.chars().filter(char::is_ascii_digit).take(6).collect()
}

fn sms_count(t: &T) -> usize {
    t.sms.sent.lock().unwrap().len()
}

/// Moves the per-phone resend gap out of the way.
fn other_ip(n: u32) -> String {
    format!("10.0.{}.{}", n / 250, n % 250 + 1)
}

#[tokio::test]
async fn a_code_by_sms_signs_in() {
    let t = setup().await;
    let r = ask(&t, "10.0.0.1", "۰۹۱۲۱۲۳۴۵۶۷").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(r.body["resend_after"], 60);
    assert_eq!(sms_count(&t), 1);
    let (to, text) = t.sms.sent.lock().unwrap()[0].clone();
    assert_eq!(to, PHONE);
    assert!(text.contains("کد ورود"), "{text}");
    let r = verify(&t, "10.0.0.1", PHONE, &last_code(&t), None).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{}", r.body);
    let cookie = r.cookie().expect("a session");
    assert!(cookie.starts_with("karb_session="));
    let me = call(
        &t,
        "GET",
        "/v1/auth/me",
        "10.0.0.1",
        Some(&cookie),
        Value::Null,
    )
    .await;
    assert_eq!(me.status, StatusCode::OK);
    assert_eq!(me.body["username"], "owner");
    assert_eq!(me.body["phone"], "•••4567");
}

#[tokio::test]
async fn an_unknown_number_looks_the_same_and_gets_no_sms() {
    let t = setup().await;
    let known = ask(&t, "10.0.0.1", PHONE).await;
    let unknown = ask(&t, "10.0.0.2", "09351112233").await;
    assert_eq!(known.status, unknown.status);
    assert_eq!(known.body, unknown.body);
    assert_eq!(sms_count(&t), 1, "only the known number got a text");
    let r = verify(&t, "10.0.0.2", "09351112233", "123456", None).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert_eq!(r.code(), "auth.code_invalid");
    let bad = ask(&t, "10.0.0.3", "02112345678").await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(bad.code(), "auth.invalid_phone");
}

#[tokio::test]
async fn wrong_codes_count_down_then_burn() {
    let t = setup().await;
    ask(&t, "10.0.0.1", PHONE).await;
    let right = last_code(&t);
    let wrong = format!("{:06}", (right.parse::<u32>().unwrap() + 1) % 1_000_000);
    for left in (1..5).rev() {
        let r = verify(&t, "10.0.0.1", PHONE, &wrong, None).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST);
        assert_eq!(r.code(), "auth.code_wrong");
        assert_eq!(r.body["left"], left);
    }
    let r = verify(&t, "10.0.0.1", PHONE, &wrong, None).await;
    assert_eq!(r.code(), "auth.code_burnt");
    let r = verify(&t, "10.0.0.1", PHONE, &right, None).await;
    assert_eq!(r.code(), "auth.code_invalid");
    assert!(r.cookie().is_none());
}

#[tokio::test]
async fn per_phone_limits_resend_gap_and_window() {
    let t = setup().await;
    assert_eq!(ask(&t, "10.0.0.1", PHONE).await.status, StatusCode::OK);
    // A second ask within 60 s: refused, same for an unknown number.
    let r = ask(&t, "10.0.0.2", PHONE).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(r.code(), "auth.too_many_codes");
    assert!(r.headers.get(header::RETRY_AFTER).is_some());
    ask(&t, "10.0.0.3", "09351112233").await;
    let u = ask(&t, "10.0.0.4", "09351112233").await;
    assert_eq!(u.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(sms_count(&t), 1);
}

#[tokio::test]
async fn per_phone_three_per_fifteen_minutes() {
    let t = setup().await;
    let limits = &t.state.phone_codes;
    let now = karb_core::clock::Clock::now(&SystemClock);
    // Three codes already went out to this phone in the window.
    for i in 1..=3 {
        limits.count_sent(PHONE, now - chrono::Duration::minutes(i * 2));
    }
    let r = ask(&t, "10.0.0.9", PHONE).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS, "{}", r.body);
    assert_eq!(sms_count(&t), 0);
}

#[tokio::test]
async fn per_address_ten_an_hour() {
    let t = setup().await;
    for n in 0..10 {
        let r = ask(&t, "10.9.9.9", &format!("0935111{:04}", n)).await;
        assert_eq!(r.status, StatusCode::OK, "{n}: {}", r.body);
    }
    let r = ask(&t, "10.9.9.9", PHONE).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(sms_count(&t), 0);
}

#[tokio::test]
async fn the_site_daily_cap_holds_for_everyone() {
    let t = setup_with(1).await;
    create_user(&t.state.pool, "editor", "editor-pass-1", "admin")
        .await
        .unwrap();
    phone_signin::set_phone(&t.state.pool, "editor", "09351112233")
        .await
        .unwrap();
    assert_eq!(ask(&t, &other_ip(1), PHONE).await.status, StatusCode::OK);
    let r = ask(&t, &other_ip(2), "09351112233").await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    let u = ask(&t, &other_ip(3), "09191112233").await;
    assert_eq!(
        u.status,
        StatusCode::TOO_MANY_REQUESTS,
        "unknown numbers too"
    );
    assert_eq!(sms_count(&t), 1);
}

#[tokio::test]
async fn bale_gets_the_code_too_when_linked() {
    let t = setup().await;
    let owner: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'owner'")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    let issued = karb_core::bot_link::issue_code(&t.state.pool, &SystemClock, &owner, "kb")
        .await
        .unwrap();
    karb_core::bot_link::redeem(&t.state.pool, &SystemClock, &issued.code, "bale:4242")
        .await
        .unwrap();
    // SMS down: the Bale copy alone is enough.
    t.sms.down.store(true, Ordering::SeqCst);
    let r = ask(&t, "10.0.0.1", PHONE).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let (chat, text) = t.bale.sent.lock().unwrap().last().cloned().expect("bale");
    assert_eq!(chat, "4242");
    let code: String = text.chars().filter(char::is_ascii_digit).take(6).collect();
    let r = verify(&t, "10.0.0.1", PHONE, &code, None).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{}", r.body);
}

#[tokio::test]
async fn operators_need_the_code_and_the_password() {
    let t = setup().await;
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES ('r-op', 'operator', '[\"fleet:accept\"]')",
    )
    .execute(&t.state.pool)
    .await
    .unwrap();
    create_user(&t.state.pool, "op", "op-password-1", "operator")
        .await
        .unwrap();
    phone_signin::set_phone(&t.state.pool, "op", "09351112233")
        .await
        .unwrap();
    ask(&t, "10.0.0.1", "09351112233").await;
    let code = last_code(&t);
    let r = verify(&t, "10.0.0.1", "09351112233", &code, None).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED, "{}", r.body);
    assert_eq!(r.code(), "auth.password_required");
    assert!(r.cookie().is_none());
    let r = verify(&t, "10.0.0.1", "09351112233", &code, Some("wrong-pass")).await;
    assert_eq!(r.code(), "auth.password_wrong");
    assert_eq!(r.body["left"], 4);
    let r = verify(&t, "10.0.0.1", "09351112233", &code, Some("op-password-1")).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{}", r.body);
    assert!(r.cookie().is_some());
}

#[tokio::test]
async fn a_user_adds_a_phone_with_a_code() {
    let t = setup().await;
    create_user(&t.state.pool, "editor", "editor-pass-1", "admin")
        .await
        .unwrap();
    let r = call(
        &t,
        "POST",
        "/v1/auth/login",
        "10.0.0.1",
        None,
        json!({"username": "editor", "password": "editor-pass-1"}),
    )
    .await;
    let cookie = r.cookie().unwrap();
    // Not signed in: refused.
    let r = call(
        &t,
        "POST",
        "/v1/auth/phone",
        "10.0.0.1",
        None,
        json!({"phone": "09351112233"}),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    // The owner's number is taken.
    let r = call(
        &t,
        "POST",
        "/v1/auth/phone",
        "10.0.0.1",
        Some(&cookie),
        json!({"phone": PHONE, "password": "editor-pass-1"}),
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.code(), "auth.phone_taken");
    let r = call(
        &t,
        "POST",
        "/v1/auth/phone",
        "10.0.0.1",
        Some(&cookie),
        json!({"phone": "09351112233", "password": "editor-pass-1"}),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    settle().await;
    let code = last_code(&t);
    let r = call(
        &t,
        "POST",
        "/v1/auth/phone/verify",
        "10.0.0.1",
        Some(&cookie),
        json!({"phone": "09351112233", "code": code}),
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{}", r.body);
    let me = call(
        &t,
        "GET",
        "/v1/auth/me",
        "10.0.0.1",
        Some(&cookie),
        Value::Null,
    )
    .await;
    assert_eq!(me.body["phone"], "•••2233");
    // The verify code shares the per-phone budget: no new code within 60 s.
    let r = ask(&t, "10.0.0.2", "09351112233").await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    // The number now signs the editor in.
    let now = chrono::Utc::now();
    let r = phone_signin::request_sign_in(&t.state.pool, "09351112233", now)
        .await
        .unwrap()
        .expect("known now");
    let r = verify(&t, "10.0.0.2", "09351112233", &r.code, None).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{}", r.body);
}

#[tokio::test]
async fn nothing_sent_means_the_code_is_dropped() {
    let t = setup().await;
    t.sms.down.store(true, Ordering::SeqCst);
    let r = ask(&t, "10.0.0.1", PHONE).await;
    // Same answer as ever: no hint whether the number has an account.
    assert_eq!(r.status, StatusCode::OK);
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM user_code")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}

/// The sign-in screen asks which ways in the site offers, before anyone is
/// signed in: a code only where a provider can send one.
#[tokio::test]
async fn the_sign_in_methods_say_whether_a_code_can_be_sent() {
    let t = setup().await;
    let r = call(&t, "GET", "/v1/auth/methods", "10.0.0.1", None, json!({})).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body, json!({"code": true}));

    // A site with no SMS and no Bale provider.
    let dir = tempfile::tempdir().unwrap();
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let (app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    let bare = T {
        app,
        state,
        sms: Arc::new(Sms::default()),
        bale: Arc::new(FakeMessenger::default()),
        _dir: dir,
    };
    let r = call(
        &bare,
        "GET",
        "/v1/auth/methods",
        "10.0.0.1",
        None,
        json!({}),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body, json!({"code": false}));
}

/// A colleague signed in by password.
async fn colleague(t: &T, name: &str) -> String {
    create_user(&t.state.pool, name, "their-pass-1", "admin")
        .await
        .unwrap();
    let body = json!({"username": name, "password": "their-pass-1"});
    let r = call(t, "POST", "/v1/auth/login", "10.0.0.1", None, body).await;
    r.cookie().unwrap()
}

#[tokio::test]
async fn a_session_alone_cannot_change_the_phone() {
    let t = setup().await;
    let r = ask(&t, "10.0.0.1", PHONE).await;
    assert_eq!(r.status, StatusCode::OK);
    let r = verify(&t, "10.0.0.1", PHONE, &last_code(&t), None).await;
    let cookie = r.cookie().unwrap();
    let sent = sms_count(&t);
    let ask_new = async |from: &str, body: Value| {
        let r = call(&t, "POST", "/v1/auth/phone", from, Some(&cookie), body).await;
        settle().await;
        r
    };
    let r = ask_new("10.0.0.2", json!({"phone": "09351112233"})).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN, "{}", r.body);
    assert_eq!(r.code(), "auth.proof_required");
    let wrong = json!({"phone": "09351112233", "password": "not-theirs-1"});
    let r = ask_new("10.0.0.2", wrong).await;
    assert_eq!(r.code(), "auth.wrong_password");
    let guess = json!({"phone": "09351112233", "current_code": "000000"});
    let r = ask_new("10.0.0.2", guess).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST, "{}", r.body);
    assert_eq!(sms_count(&t), sent, "nothing went out");
}

#[tokio::test]
async fn the_password_changes_the_phone_and_the_old_one_is_told() {
    let t = setup().await;
    let cookie = colleague(&t, "editor").await;
    phone_signin::set_phone(&t.state.pool, "editor", "09361112233")
        .await
        .unwrap();
    let body = json!({"phone": "09351112233", "password": "their-pass-1"});
    let r = call(
        &t,
        "POST",
        "/v1/auth/phone",
        "10.0.0.1",
        Some(&cookie),
        body,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    settle().await;
    let body = json!({"phone": "09351112233", "code": last_code(&t)});
    let r = call(
        &t,
        "POST",
        "/v1/auth/phone/verify",
        "10.0.0.1",
        Some(&cookie),
        body,
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{}", r.body);
    let text: String =
        sqlx::query_scalar("SELECT body FROM outbox WHERE recipient = '09361112233'")
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
    assert!(text.contains("عوض شد"), "{text}");
}

#[tokio::test]
async fn a_code_on_the_old_phone_changes_it_without_a_password() {
    let t = setup().await;
    let cookie = colleague(&t, "editor").await;
    phone_signin::set_phone(&t.state.pool, "editor", "09361112233")
        .await
        .unwrap();
    let post = async |uri: &str, body: Value| {
        let r = call(&t, "POST", uri, "10.0.0.1", Some(&cookie), body).await;
        settle().await;
        r
    };
    let r = post("/v1/auth/phone/current", json!({})).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(t.sms.sent.lock().unwrap().last().unwrap().0, "09361112233");
    let old = last_code(&t);
    let body = json!({"phone": "09351112233", "current_code": old});
    let r = post("/v1/auth/phone", body).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let new = last_code(&t);
    // The old phone's code is used up.
    let body = json!({"phone": "09371112233", "current_code": old});
    let r = post("/v1/auth/phone", body).await;
    assert_eq!(r.code(), "auth.code_invalid");
    let body = json!({"phone": "09351112233", "code": new});
    let r = post("/v1/auth/phone/verify", body).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{}", r.body);
    assert_eq!(told(&t).await, ["09361112233"]);
}

#[tokio::test]
async fn nobody_makes_their_own_sign_in_link() {
    let t = setup().await;
    let cookie = colleague(&t, "editor").await;
    let me = call(
        &t,
        "GET",
        "/v1/auth/me",
        "10.0.0.1",
        Some(&cookie),
        Value::Null,
    )
    .await;
    let body = json!({"id": me.body["sub"]});
    let r = call(
        &t,
        "POST",
        "/v1/commands/users.sign_in_link",
        "10.0.0.1",
        Some(&cookie),
        body,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", r.body);
    assert!(r.body.to_string().contains("\"self\""), "{}", r.body);
}

const OLD: &str = "09361112233";

/// An account with a phone, signed in by password.
async fn with_phone(t: &T) -> String {
    let cookie = colleague(t, "editor").await;
    phone_signin::set_phone(&t.state.pool, "editor", OLD)
        .await
        .unwrap();
    cookie
}

async fn post(t: &T, cookie: &str, uri: &str, body: Value) -> Res {
    let r = call(t, "POST", uri, "10.0.0.1", Some(cookie), body).await;
    settle().await;
    r
}

/// Asks for a new number with the password; returns its code.
async fn ask_new(t: &T, cookie: &str, phone: &str) -> String {
    let body = json!({"phone": phone, "password": "their-pass-1"});
    let r = post(t, cookie, "/v1/auth/phone", body).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    last_code(t)
}

async fn confirm(t: &T, cookie: &str, phone: &str, code: &str) -> Res {
    let body = json!({"phone": phone, "code": code});
    post(t, cookie, "/v1/auth/phone/verify", body).await
}

async fn signed_in(t: &T, cookie: &str) -> bool {
    let r = call(
        t,
        "GET",
        "/v1/auth/me",
        "10.0.0.1",
        Some(cookie),
        Value::Null,
    )
    .await;
    r.status == StatusCode::OK
}

async fn told(t: &T) -> Vec<String> {
    sqlx::query_scalar("SELECT recipient FROM outbox WHERE channel = 'sms' ORDER BY created_at, id")
        .fetch_all(&t.state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_change_ends_open_codes_other_sessions_and_chat_links() {
    let t = setup().await;
    let cookie = with_phone(&t).await;
    let body = json!({"username": "editor", "password": "their-pass-1"});
    let other = call(&t, "POST", "/v1/auth/login", "10.0.0.2", None, body)
        .await
        .cookie()
        .unwrap();
    let sub: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'editor'")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    let link = bot_link::issue_code(&t.state.pool, &SystemClock, &sub, "site")
        .await
        .unwrap();
    bot_link::redeem(&t.state.pool, &SystemClock, &link.code, "bale:42")
        .await
        .unwrap();
    assert_eq!(ask(&t, "10.0.0.3", OLD).await.status, StatusCode::OK);
    let sign_in = last_code(&t);
    let new = ask_new(&t, &cookie, "09351112233").await;
    let r = confirm(&t, &cookie, "09351112233", &new).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{}", r.body);
    let r = verify(&t, "10.0.0.3", OLD, &sign_in, None).await;
    assert_eq!(r.code(), "auth.code_invalid", "{}", r.body);
    assert!(signed_in(&t, &cookie).await, "this session stays");
    assert!(!signed_in(&t, &other).await);
    let links: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM chat_link WHERE revoked_at IS NULL")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(links, 0);
}

#[tokio::test]
async fn a_new_password_and_signing_out_elsewhere_end_open_codes() {
    let t = setup().await;
    let cookie = with_phone(&t).await;
    for (n, (uri, body)) in [
        (
            "/v1/auth/password",
            json!({"current": "their-pass-1", "new": "their-pass-2"}),
        ),
        ("/v1/auth/sessions/revoke", json!({})),
    ]
    .into_iter()
    .enumerate()
    {
        let at = chrono::Utc::now();
        let r = phone_signin::request_sign_in(&t.state.pool, OLD, at)
            .await
            .unwrap()
            .unwrap();
        let done = post(&t, &cookie, uri, body).await;
        assert!(done.status.is_success(), "{uri}: {}", done.body);
        let r = verify(&t, &other_ip(n as u32), OLD, &r.code, None).await;
        assert_eq!(r.code(), "auth.code_invalid", "{uri}");
    }
}

#[tokio::test]
async fn the_old_phone_is_told_through_the_outbox() {
    let t = setup().await;
    let cookie = with_phone(&t).await;
    let new = ask_new(&t, &cookie, "09351112233").await;
    assert!(told(&t).await.is_empty());
    let r = confirm(&t, &cookie, "09351112233", &new).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{}", r.body);
    assert_eq!(told(&t).await, [OLD]);
}

#[tokio::test]
async fn a_refused_number_leaves_the_old_phones_code() {
    let t = setup().await;
    let cookie = with_phone(&t).await;
    let r = post(&t, &cookie, "/v1/auth/phone/current", json!({})).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let old = last_code(&t);
    let with_code = async |phone: &str| {
        let body = json!({"phone": phone, "current_code": old});
        post(&t, &cookie, "/v1/auth/phone", body).await
    };
    // Another account's number, then one that has to wait.
    let r = with_code(PHONE).await;
    assert_eq!(r.code(), "auth.phone_taken", "{}", r.body);
    let r = with_code(OLD).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS, "{}", r.body);
    let r = with_code("09351112233").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
}

#[tokio::test]
async fn wrong_passwords_are_counted() {
    let t = setup().await;
    let cookie = with_phone(&t).await;
    let try_with = async |password: &str| {
        let body = json!({"phone": "09351112233", "password": password});
        post(&t, &cookie, "/v1/auth/phone", body).await
    };
    for _ in 0..10 {
        let r = try_with("not-theirs-1").await;
        assert_eq!(r.code(), "auth.wrong_password", "{}", r.body);
    }
    let r = try_with("their-pass-1").await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS, "{}", r.body);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_burst_of_passwords_is_counted_too() {
    let t = Arc::new(setup().await);
    let cookie = with_phone(&t).await;
    let mut all = tokio::task::JoinSet::new();
    for _ in 0..40 {
        let (t, cookie) = (t.clone(), cookie.clone());
        all.spawn(async move {
            let body = json!({"phone": "09351112233", "password": "not-theirs-1"});
            let uri = "/v1/auth/phone";
            call(&t, "POST", uri, "10.0.0.1", Some(&cookie), body).await
        });
    }
    let judged = all
        .join_all()
        .await
        .iter()
        .filter(|r| r.code() == "auth.wrong_password")
        .count();
    assert!(judged <= 10, "{judged}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn of_two_changes_at_once_every_number_left_is_told() {
    let t = setup().await;
    let cookie = with_phone(&t).await;
    let (a, b) = ("09351112233", "09371112233");
    let a_code = ask_new(&t, &cookie, a).await;
    let b_code = ask_new(&t, &cookie, b).await;
    let (x, y) = tokio::join!(
        confirm(&t, &cookie, a, &a_code),
        confirm(&t, &cookie, b, &b_code)
    );
    let set = [x.status, y.status]
        .iter()
        .filter(|s| **s == StatusCode::NO_CONTENT)
        .count();
    // The numbers that were held and left: one for each change made.
    assert_eq!(set, told(&t).await.len(), "{} / {}", x.body, y.body);
    assert!(set >= 1);
    assert!(set == 1 || told(&t).await[1] != OLD, "{:?}", told(&t).await);
}

// ------------------------------------- the same proof at two more doors

async fn owner_cookie(t: &T) -> String {
    let body = json!({"username": "owner", "password": "owner-pass-1"});
    let r = call(t, "POST", "/v1/auth/login", "10.0.0.9", None, body).await;
    r.cookie().expect("a session")
}

async fn roles(t: &T) {
    karb_core::staff::ensure_role(&t.state.pool, "desk", &["content:read".to_owned()])
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES ('r-lead', 'lead', '[\"staff:manage\"]')",
    )
    .execute(&t.state.pool)
    .await
    .unwrap();
}

async fn command(t: &T, cookie: &str, name: &str, input: Value) -> Res {
    let uri = format!("/v1/commands/{name}");
    call(t, "POST", &uri, "10.0.0.9", Some(cookie), input).await
}

async fn role_of(t: &T, username: &str) -> Option<String> {
    sqlx::query_scalar(
        "SELECT r.name FROM users u JOIN user_roles ur ON ur.user_id = u.id
           JOIN roles r ON r.id = ur.role_id WHERE u.username = ?",
    )
    .bind(username)
    .fetch_optional(&t.state.pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn linking_a_chat_asks_for_proof() {
    let t = setup().await;
    let owner = owner_cookie(&t).await;
    let link = |body: Value| {
        call(
            &t,
            "POST",
            "/v1/bot/link-codes",
            "10.0.0.9",
            Some(&owner),
            body,
        )
    };
    let r = link(json!({})).await;
    assert_eq!(
        (r.status, r.code()),
        (StatusCode::FORBIDDEN, "auth.proof_required"),
        "{}",
        r.body
    );
    let r = link(json!({"password": "not-it-at-all"})).await;
    assert!(r.status.is_client_error(), "{}", r.body);
    let r = link(json!({"password": "owner-pass-1"})).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    call(
        &t,
        "POST",
        "/v1/auth/phone/current",
        "10.0.0.9",
        Some(&owner),
        json!({}),
    )
    .await;
    settle().await;
    let code = last_code(&t);
    let r = link(json!({"current_code": code})).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let r = link(json!({"current_code": code})).await;
    assert!(r.status.is_client_error(), "a code works once: {}", r.body);
}

#[tokio::test]
async fn giving_management_asks_for_proof() {
    let t = setup().await;
    roles(&t).await;
    let owner = owner_cookie(&t).await;
    for (name, phone, role) in [
        ("boss", "09121110001", "admin"),
        ("chief", "09121110002", "lead"),
    ] {
        let input = json!({"username": name, "phone": phone, "role": role});
        let r = command(&t, &owner, "users.add", input).await;
        assert_eq!(r.code(), "auth.proof_required", "{}", r.body);
        assert_eq!(role_of(&t, name).await, None);
        let input =
            json!({"username": name, "phone": phone, "role": role, "password": "owner-pass-1"});
        let r = command(&t, &owner, "users.add", input).await;
        assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    }
    // An ordinary colleague is added as before.
    let input = json!({"username": "sara", "phone": "09121110003", "role": "desk"});
    let r = command(&t, &owner, "users.add", input).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let id = r.body["id"].as_str().unwrap().to_owned();
    for role in ["admin", "lead"] {
        let r = command(
            &t,
            &owner,
            "users.set_role",
            json!({"id": id, "role": role}),
        )
        .await;
        assert_eq!(r.code(), "auth.proof_required", "{}", r.body);
        assert_eq!(role_of(&t, "sara").await.as_deref(), Some("desk"));
    }
    let input = json!({"id": id, "role": "admin", "password": "owner-pass-1"});
    let r = command(&t, &owner, "users.set_role", input).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    // Who has the right already gains nothing: no question.
    for role in ["lead", "desk"] {
        let r = command(
            &t,
            &owner,
            "users.set_role",
            json!({"id": id, "role": role}),
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "{role}: {}", r.body);
    }
}

#[tokio::test]
async fn an_agent_and_a_key_do_neither() {
    let t = setup().await;
    let ctx = karb_core::ctx::Ctx {
        lang: None,
        actor: karb_core::auth::Actor::agent_for(&karb_core::auth::Actor {
            perms: vec!["*:*".to_owned()],
            ..karb_core::auth::Actor::system()
        }),
        clock: t.state.clock.clone(),
        ids: t.state.ids.clone(),
        cause: None,
    };
    let input = json!({"username": "boss", "phone": "09121110001", "role": "admin"});
    assert!(
        t.state
            .commands
            .run(&ctx, "users.add", input)
            .await
            .is_err()
    );
    let req = Request::builder()
        .method("POST")
        .uri("/v1/bot/link-codes")
        .extension(ConnectInfo("10.0.0.9:40000".parse::<SocketAddr>().unwrap()))
        .header(header::AUTHORIZATION, "Bearer anything")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({"password": "owner-pass-1"}).to_string()))
        .unwrap();
    let r = t.app.clone().oneshot(req).await.unwrap();
    assert_eq!(r.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_link_and_a_return_for_a_manager_ask_for_proof() {
    let t = setup().await;
    roles(&t).await;
    let owner = owner_cookie(&t).await;
    let mut ids = Vec::new();
    for (name, phone, role) in [
        ("chief", "09121110002", "lead"),
        ("sara", "09121110003", "desk"),
    ] {
        let input =
            json!({"username": name, "phone": phone, "role": role, "password": "owner-pass-1"});
        let r = command(&t, &owner, "users.add", input).await;
        assert_eq!(r.status, StatusCode::OK, "{}", r.body);
        ids.push(r.body["id"].as_str().unwrap().to_owned());
    }
    let (chief, sara) = (ids[0].clone(), ids[1].clone());
    for id in [&chief, &sara] {
        let r = command(
            &t,
            &owner,
            "users.set_active",
            json!({"id": id, "active": false}),
        )
        .await;
        assert_eq!(r.status, StatusCode::OK, "off asks nothing: {}", r.body);
    }
    let on = |id: &str| json!({"id": id, "active": true});
    let r = command(&t, &owner, "users.set_active", on(&chief)).await;
    assert_eq!(r.code(), "auth.proof_required", "{}", r.body);
    let r = command(&t, &owner, "users.set_active", on(&sara)).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let mut input = on(&chief);
    input["password"] = json!("owner-pass-1");
    let r = command(&t, &owner, "users.set_active", input).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);

    let r = command(&t, &owner, "users.sign_in_link", json!({"id": chief})).await;
    assert_eq!(r.code(), "auth.proof_required", "{}", r.body);
    let input = json!({"id": chief, "password": "owner-pass-1"});
    let r = command(&t, &owner, "users.sign_in_link", input).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let r = command(&t, &owner, "users.sign_in_link", json!({"id": sara})).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
}
