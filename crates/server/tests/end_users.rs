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
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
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
    let dir = tempfile::tempdir().unwrap();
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
            "/v1/wallet",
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
    assert!(!r.body.contains("0935") && !r.body.contains("1112233"));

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
    let key = karb_core::storage::BlobKey::object(id).unwrap();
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
            karb_core::storage::Kind::File,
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
    let swept = end_user::sweep(&t.state.pool, later).await.unwrap();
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

/// The sign-in page links the privacy notice only once it is published.
#[tokio::test]
async fn the_sign_in_page_links_privacy_only_once_published() {
    let t = setup().await;
    let link = "href=\"/privacy\"";
    let page = call(&t, "GET", "/u/sign-in", "10.0.0.1", None, &[]).await;
    assert!(!page.body.contains(link), "{}", page.body);
    let admin = admin_cookie(&t).await;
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
    let page = call(&t, "GET", "/u/sign-in", "10.0.0.1", None, &[]).await;
    assert!(page.body.contains(link), "{}", page.body);
}
