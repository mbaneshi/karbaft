//! Colleagues through the real server: the owner adds people, switches them
//! off and gives them new sign-in links; an assistant can do none of it.

use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{self, Actor, create_user},
    bot_link,
    capability::{Capabilities, CapabilityError, SmsProvider},
    clock::SystemClock,
    config::Config,
    ctx::Ctx,
    module::Module,
    phone_signin, staff,
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

const PHONE: &str = "09121234567";
const OTHER_PHONE: &str = "09351234567";
const COMMANDS: [&str; 5] = [
    "users.list",
    "users.add",
    "users.set_role",
    "users.set_active",
    "users.sign_in_link",
];

/// A password made once per test run, so no literal secret sits in the tests.
fn test_password() -> String {
    static PASSWORD: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PASSWORD
        .get_or_init(|| {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            format!("pw-{}-{nanos}", std::process::id())
        })
        .clone()
}

#[derive(Default)]
struct Sms(Mutex<Vec<String>>);

#[async_trait]
impl SmsProvider for Sms {
    fn id(&self) -> &'static str {
        "test"
    }
    async fn send(&self, _to: &str, text: &str) -> Result<String, CapabilityError> {
        self.0.lock().unwrap().push(text.to_owned());
        Ok("m".to_owned())
    }
}

struct T {
    app: Router,
    state: AppState,
    sms: Arc<Sms>,
    owner_id: String,
    owner: String,
    _dir: tempfile::TempDir,
}

struct Answer {
    status: StatusCode,
    body: Value,
    cookie: Option<String>,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let modules: Vec<Box<dyn Module>> = karb_modules::all();
    let sms = Arc::new(Sms::default());
    let caps = Capabilities::default().with_sms(sms.clone());
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    let owner = create_user(&state.pool, "owner", &test_password(), "admin")
        .await
        .unwrap();
    let mut t = T {
        app,
        state,
        sms,
        owner_id: owner.sub,
        owner: String::new(),
        _dir: dir,
    };
    t.owner = login(&t, "owner", &test_password()).await.cookie.unwrap();
    t
}

async fn send(t: &T, method: &str, uri: &str, cookie: Option<&str>, body: Value) -> Answer {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .extension(axum::extract::ConnectInfo(SocketAddr::from((
            [203, 0, 113, 7],
            4000,
        ))));
    if let Some(cookie) = cookie {
        req = req.header(header::COOKIE, cookie);
    }
    let res = t
        .app
        .clone()
        .oneshot(req.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let cookie = res
        .headers()
        .get(header::SET_COOKIE)
        .map(|v| v.to_str().unwrap().split(';').next().unwrap().to_owned());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    Answer {
        status,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        cookie,
    }
}

async fn login(t: &T, username: &str, password: &str) -> Answer {
    let body = json!({"username": username, "password": password});
    send(t, "POST", "/v1/auth/login", None, body).await
}

async fn run(t: &T, cookie: &str, name: &str, input: Value) -> Answer {
    let uri = format!("/v1/commands/{name}");
    send(t, "POST", &uri, Some(cookie), input).await
}

async fn me(t: &T, cookie: &str) -> StatusCode {
    send(t, "GET", "/v1/auth/me", Some(cookie), Value::Null)
        .await
        .status
}

/// Adds a colleague as the owner and redeems their link: `(id, cookie)`.
async fn colleague(t: &T, username: &str, phone: &str, role: &str) -> (String, String) {
    let mut input = json!({"username": username, "phone": phone, "role": role});
    if role == "admin" {
        input["password"] = json!(test_password());
    }
    let added = run(t, &t.owner, "users.add", input).await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.body);
    let body = json!({"token": added.body["token"], "password": test_password()});
    let redeemed = send(t, "POST", "/v1/auth/setup", None, body).await;
    assert!(redeemed.status.is_success(), "{}", redeemed.body);
    let id = added.body["id"].as_str().unwrap().to_owned();
    (id, redeemed.cookie.expect("the link signs in"))
}

async fn switch(t: &T, cookie: &str, id: &str, active: bool) -> Answer {
    let input = json!({"id": id, "active": active});
    run(t, cookie, "users.set_active", input).await
}

async fn count(t: &T, sql: &'static str, id: &str) -> i64 {
    sqlx::query_scalar(sql)
        .bind(id)
        .fetch_one(&t.state.pool)
        .await
        .unwrap()
}

/// Runs the subscription pass and the jobs it schedules.
async fn settle(t: &T) {
    let ctx = Ctx::system(Actor::job(&["subscription:system"]));
    t.state
        .commands
        .run(&ctx, "subscription.scan", json!({}))
        .await
        .unwrap();
    t.state.jobs.run_due().await.unwrap();
}

#[tokio::test]
async fn an_added_colleague_signs_in_with_the_link_and_has_only_their_role() {
    let t = setup().await;
    let (id, cookie) = colleague(&t, "nevisande", PHONE, "writer").await;
    let got = send(&t, "GET", "/v1/auth/me", Some(&cookie), Value::Null).await;
    let mut expected: Vec<&str> = karb_server::colleagues::WRITER.to_vec();
    expected.sort_unstable();
    let mut perms: Vec<&str> = got.body["perms"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    perms.sort_unstable();
    assert_eq!(perms, expected);
    for name in COMMANDS {
        let refused = run(&t, &cookie, name, json!({})).await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN, "{name}");
    }
    let listed = run(&t, &t.owner, "users.list", json!({})).await;
    assert_eq!(listed.body[1]["id"], json!(id));
    assert_eq!(listed.body[1]["role"], "writer");
    // Neither the name nor the number reaches the event log.
    let logged: Vec<String> =
        sqlx::query_scalar("SELECT coalesce(before, '') || coalesce(after, '') FROM event_log")
            .fetch_all(&t.state.pool)
            .await
            .unwrap();
    let logged = logged.join("\n");
    assert!(!logged.contains("nevisande") && !logged.contains("9121234567"));
    // The same name or number is not added twice, and there is no such role.
    for (username, phone, role) in [
        ("nevisande", OTHER_PHONE, "writer"),
        ("digar", PHONE, "writer"),
        ("digar", OTHER_PHONE, "nobody"),
    ] {
        let input = json!({"username": username, "phone": phone, "role": role});
        let got = run(&t, &t.owner, "users.add", input).await;
        assert_eq!(got.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", got.body);
    }
}

#[tokio::test]
async fn switching_off_ends_everything_signed_in_as_them() {
    let t = setup().await;
    settle(&t).await;
    let (id, cookie) = colleague(&t, "hamkar", PHONE, "admin").await;
    // A chat link, a waiting chat code, a phone code and an assistant's key.
    let clock = SystemClock;
    let code = bot_link::issue_code(&t.state.pool, &clock, &id, "site").await;
    let chat = bot_link::redeem(&t.state.pool, &clock, &code.unwrap().code, "chat:1")
        .await
        .unwrap();
    bot_link::issue_code(&t.state.pool, &clock, &id, "site")
        .await
        .unwrap();
    phone_signin::request_sign_in(&t.state.pool, PHONE, chrono::Utc::now())
        .await
        .unwrap()
        .expect("a known number gets a code");
    #[cfg(feature = "mcp")]
    let key = assistant_key(&t, &cookie).await;

    let off = switch(&t, &t.owner, &id, false).await;
    assert_eq!(off.status, StatusCode::OK, "{}", off.body);

    assert_eq!(me(&t, &cookie).await, StatusCode::UNAUTHORIZED);
    assert!(
        bot_link::resolve(&t.state.pool, &clock, &chat.token)
            .await
            .unwrap()
            .is_none()
    );
    #[cfg(feature = "mcp")]
    assert_eq!(door(&t, &key).await, StatusCode::UNAUTHORIZED);
    assert!(
        auth::user_by_id(&t.state.pool, &id)
            .await
            .unwrap()
            .is_none()
    );
    for sql in [
        "SELECT COUNT(*) FROM sessions WHERE user_id = ?",
        "SELECT COUNT(*) FROM setup_link WHERE user_id = ?",
        "SELECT COUNT(*) FROM user_code WHERE user_id = ?",
        "SELECT COUNT(*) FROM chat_link_code WHERE user_id = ?",
    ] {
        assert_eq!(count(&t, sql, &id).await, 0, "{sql}");
    }
    // Their password now answers like an unknown name's.
    let theirs = login(&t, "hamkar", &test_password()).await;
    let unknown = login(&t, "nobody", &test_password()).await;
    assert_eq!(theirs.status, unknown.status);
    assert_eq!(theirs.body["type"], unknown.body["type"]);
    assert!(theirs.cookie.is_none());
    // Their number gets the same answer and no code.
    assert!(
        phone_signin::request_sign_in(&t.state.pool, PHONE, chrono::Utc::now())
            .await
            .unwrap()
            .is_none()
    );
    assert!(t.sms.0.lock().unwrap().is_empty());

    // Switched on again: they sign in anew, and the old key stays dead.
    settle(&t).await;
    let on = json!({"id": id, "active": true, "password": test_password()});
    let on = run(&t, &t.owner, "users.set_active", on).await;
    assert_eq!(on.status, StatusCode::OK, "{}", on.body);
    assert_eq!(me(&t, &cookie).await, StatusCode::UNAUTHORIZED);
    #[cfg(feature = "mcp")]
    assert_eq!(door(&t, &key).await, StatusCode::UNAUTHORIZED);
    let back = login(&t, "hamkar", &test_password()).await;
    assert_eq!(back.status, StatusCode::NO_CONTENT);
}

#[cfg(feature = "mcp")]
async fn door(t: &T, key: &str) -> StatusCode {
    let req = Request::post("/v1/mcp")
        .header(header::AUTHORIZATION, format!("Bearer {key}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}).to_string(),
        ))
        .unwrap();
    t.app.clone().oneshot(req).await.unwrap().status()
}

/// A key the signed-in colleague makes, which opens the assistant's door.
#[cfg(feature = "mcp")]
async fn assistant_key(t: &T, cookie: &str) -> String {
    let made = run(t, cookie, "mcp.key.create", json!({"label": "desk"})).await;
    assert_eq!(made.status, StatusCode::OK, "{}", made.body);
    let key = made.body["key"].as_str().expect("a key").to_owned();
    assert_eq!(door(t, &key).await, StatusCode::OK);
    key
}

#[tokio::test]
async fn switching_off_kills_an_unused_link() {
    let t = setup().await;
    let input = json!({"username": "tazevared", "phone": PHONE, "role": "writer"});
    let added = run(&t, &t.owner, "users.add", input).await;
    let id = added.body["id"].as_str().unwrap().to_owned();
    switch(&t, &t.owner, &id, false).await;
    let body = json!({"token": added.body["token"], "password": test_password()});
    let got = send(&t, "POST", "/v1/auth/setup", None, body).await;
    assert!(!got.status.is_success() && got.cookie.is_none());
    let link = run(&t, &t.owner, "users.sign_in_link", json!({"id": id})).await;
    assert_eq!(link.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn a_new_link_ends_what_was_signed_in_and_works_once() {
    let t = setup().await;
    let (id, cookie) = colleague(&t, "hamkar", PHONE, "writer").await;
    let link = run(&t, &t.owner, "users.sign_in_link", json!({"id": id})).await;
    assert_eq!(link.status, StatusCode::OK, "{}", link.body);
    assert_eq!(me(&t, &cookie).await, StatusCode::UNAUTHORIZED);
    let body = json!({"token": link.body["token"], "password": test_password()});
    let first = send(&t, "POST", "/v1/auth/setup", None, body.clone()).await;
    assert!(first.status.is_success());
    let second = send(&t, "POST", "/v1/auth/setup", None, body).await;
    assert!(!second.status.is_success());
}

#[tokio::test]
async fn nobody_changes_their_own_access_and_an_owner_always_remains() {
    let t = setup().await;
    for (name, input) in [
        (
            "users.set_active",
            json!({"id": t.owner_id, "active": false}),
        ),
        (
            "users.set_role",
            json!({"id": t.owner_id, "role": "writer"}),
        ),
        ("users.sign_in_link", json!({"id": t.owner_id})),
    ] {
        let got = run(&t, &t.owner, name, input).await;
        assert_eq!(got.status, StatusCode::UNPROCESSABLE_ENTITY, "{name}");
    }
    // Two owners demote, and switch off, each other at the same moment.
    let (second_id, second) = colleague(&t, "dovom", PHONE, "admin").await;
    for (name, first_input, second_input) in [
        (
            "users.set_role",
            json!({"id": second_id, "role": "writer"}),
            json!({"id": t.owner_id, "role": "writer"}),
        ),
        (
            "users.set_active",
            json!({"id": second_id, "active": false}),
            json!({"id": t.owner_id, "active": false}),
        ),
    ] {
        let (a, b) = tokio::join!(
            run(&t, &t.owner, name, first_input),
            run(&t, &second, name, second_input)
        );
        assert!(
            a.status.is_success() != b.status.is_success(),
            "{name}: {} {}",
            a.status,
            b.status
        );
        let owners: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM users u JOIN user_roles ur ON ur.user_id = u.id
             JOIN roles r ON r.id = ur.role_id WHERE r.name = 'admin' AND u.active = 1",
        )
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
        assert_eq!(owners, 1, "{name}");
        // Put both back for the next round.
        sqlx::query("UPDATE users SET active = 1")
            .execute(&t.state.pool)
            .await
            .unwrap();
        sqlx::query("UPDATE user_roles SET role_id = (SELECT id FROM roles WHERE name = 'admin')")
            .execute(&t.state.pool)
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn an_assistant_never_manages_colleagues() {
    let t = setup().await;
    let owner = auth::user_by_id(&t.state.pool, &t.owner_id)
        .await
        .unwrap()
        .unwrap();
    let agent = Actor::agent_for(&owner);
    let listed = t.state.commands.list_for(&agent).to_string();
    let ctx = Ctx::system(agent);
    for name in COMMANDS {
        assert!(!listed.contains(name), "{name} is offered to an assistant");
        // Refused outright: not run, not dry run, not left for approval.
        let ran = t.state.commands.run(&ctx, name, json!({})).await;
        let dry = t.state.commands.dry_run(&ctx, name, json!({})).await;
        for refused in [
            ran.err().map(|e| e.to_string()),
            dry.err().map(|e| e.to_string()),
        ] {
            let why = refused.expect("refused");
            assert!(why.starts_with("forbidden:"), "{name}: {why}");
        }
    }
}

#[tokio::test]
async fn a_ready_role_cannot_hold_the_owners_grants() {
    let t = setup().await;
    for perm in ["*:*", "page:*", "staff:manage", "changeset:decide"] {
        let got = staff::ensure_role(&t.state.pool, "writer", &[perm.to_owned()]).await;
        assert!(got.is_err(), "{perm}");
    }
    let got = staff::ensure_role(&t.state.pool, "admin", &[]).await;
    assert!(got.is_err());
}

/// The owner alerts as the settings hold them.
async fn alert_number(t: &T) -> Value {
    send(t, "GET", "/v1/settings/notify", Some(&t.owner), Value::Null)
        .await
        .body["value"]["sms_phone"]
        .clone()
}

#[tokio::test]
async fn switching_off_shows_who_gets_the_alerts_and_changes_them_only_on_request() {
    let t = setup().await;
    let body = json!({"value": {"bale_chat_id": null, "sms_phone": PHONE}, "version": 0});
    let set = send(&t, "PUT", "/v1/settings/notify", Some(&t.owner), body).await;
    assert_eq!(set.status, StatusCode::OK, "{}", set.body);
    let (first, _) = colleague(&t, "avval", PHONE, "writer").await;
    let (second, _) = colleague(&t, "dovom", OTHER_PHONE, "writer").await;

    let uri = format!("/v1/colleagues/{first}/alerts");
    let seen = send(&t, "GET", &uri, Some(&t.owner), Value::Null).await;
    assert_eq!(seen.body["sms_phone"], PHONE);
    assert_eq!(seen.body["theirs_sms"], true);
    let uri = format!("/v1/colleagues/{second}/alerts");
    let seen = send(&t, "GET", &uri, Some(&t.owner), Value::Null).await;
    assert_eq!(seen.body["theirs_sms"], false);

    // Left alone: the number stays, and the log says so.
    let uri = format!("/v1/colleagues/{second}/off");
    let off = send(&t, "POST", &uri, Some(&t.owner), json!({"alerts": null})).await;
    assert_eq!(off.body["alerts_changed"], false, "{}", off.body);
    assert_eq!(alert_number(&t).await, PHONE);

    // A number that is not one changes nothing, and the person stays on.
    let uri = format!("/v1/colleagues/{first}/off");
    let bad = json!({"alerts": {"sms_phone": "123", "stop_bale": false}});
    let off = send(&t, "POST", &uri, Some(&t.owner), bad).await;
    assert_eq!(off.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", off.body);
    assert!(
        auth::user_by_id(&t.state.pool, &first)
            .await
            .unwrap()
            .is_some()
    );

    let new = json!({"alerts": {"sms_phone": "09191234567", "stop_bale": false}});
    let off = send(&t, "POST", &uri, Some(&t.owner), new).await;
    assert_eq!(off.body["alerts_changed"], true, "{}", off.body);
    assert_eq!(alert_number(&t).await, "09191234567");
    assert!(
        auth::user_by_id(&t.state.pool, &first)
            .await
            .unwrap()
            .is_none()
    );
    let logged: Vec<String> = sqlx::query_scalar(
        "SELECT after FROM event_log WHERE event = 'user.alerts_reviewed' ORDER BY seq",
    )
    .fetch_all(&t.state.pool)
    .await
    .unwrap();
    assert_eq!(logged.len(), 2);
    assert!(logged[0].contains("false") && logged[1].contains("true"));
}

/// What switching off has to do together: the person off, the alerts moved
/// and the review logged.
async fn done_of(t: &T, id: &str) -> [bool; 3] {
    let on = auth::user_by_id(&t.state.pool, id).await.unwrap().is_some();
    let alerts =
        "SELECT json_extract(value, '$.sms_phone') FROM settings WHERE \"group\" = 'notify'";
    let number: String = sqlx::query_scalar(alerts)
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    let reviewed = "SELECT COUNT(*) FROM event_log WHERE event = 'user.alerts_reviewed'";
    let reviewed: i64 = sqlx::query_scalar(reviewed)
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    [!on, number != PHONE, reviewed == 1]
}

/// A site whose alerts go to a colleague who is still on; their id.
async fn alerted_colleague(t: &T) -> String {
    let body = json!({"value": {"bale_chat_id": null, "sms_phone": PHONE}, "version": 0});
    let set = send(t, "PUT", "/v1/settings/notify", Some(&t.owner), body).await;
    assert_eq!(set.status, StatusCode::OK, "{}", set.body);
    colleague(t, "avval", PHONE, "writer").await.0
}

fn off_and_move() -> Value {
    json!({"alerts": {"sms_phone": "09191234567", "stop_bale": false}})
}

/// Another writer stands in the queue right behind the first write, and the
/// caller goes away while it writes.
#[tokio::test]
async fn a_caller_gone_half_way_leaves_nothing_half_done() {
    let t = setup().await;
    let id = alerted_colleague(&t).await;
    let uri = format!("/v1/colleagues/{id}/off");
    let before = karb_core::db::begin_write_in(&t.state.pool).await.unwrap();
    {
        let call = send(&t, "POST", &uri, Some(&t.owner), off_and_move());
        let others = async {
            // The call is in the queue by now; this one is behind it.
            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
            let behind = karb_core::db::begin_write_in(&t.state.pool);
            let (behind, ()) = tokio::join!(behind, async {
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                before.rollback().await.unwrap();
            });
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            behind.unwrap()
        };
        let behind = tokio::select! {
            biased;
            behind = others => behind,
            answer = async { let a = call.await; std::future::pending::<()>().await; a } => {
                panic!("{}", answer.status)
            }
        };
        behind.rollback().await.unwrap();
    }
    for _ in 0..100 {
        if done_of(&t, &id).await == [true; 3] {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert_eq!(done_of(&t, &id).await, [true; 3], "off, moved, logged");
}

/// The alerts are changed by somebody else in between: refused, and the
/// person is still on.
#[tokio::test]
async fn a_refused_change_of_the_alerts_switches_nobody_off() {
    let t = setup().await;
    let id = alerted_colleague(&t).await;
    let uri = format!("/v1/colleagues/{id}/off");
    let mut other = karb_core::db::begin_write_in(&t.state.pool).await.unwrap();
    let call = send(&t, "POST", &uri, Some(&t.owner), off_and_move());
    let change = async {
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        sqlx::query("UPDATE settings SET version = version + 1 WHERE \"group\" = 'notify'")
            .execute(&mut *other)
            .await
            .unwrap();
        other.commit().await.unwrap();
    };
    let (answer, ()) = tokio::join!(call, change);
    assert_eq!(answer.status, StatusCode::CONFLICT, "{}", answer.body);
    assert_eq!(done_of(&t, &id).await, [false; 3]);
}

/// One gate a site: with its places taken, adding a colleague waits like a
/// sign-in does, and past the wait the manager hears "busy", not a fault.
#[tokio::test]
async fn adding_a_colleague_takes_a_place_at_the_sites_one_password_gate() {
    let t = setup().await;
    let gate = t.state.passwords.semaphore();
    let places = gate.available_permits() as u32;
    let held = gate.acquire_many_owned(places).await.unwrap();
    let input = json!({"username": "monshi", "phone": PHONE, "role": "writer"});
    let waited = run(&t, &t.owner, "users.add", input.clone()).await;
    assert_eq!(
        waited.status,
        StatusCode::SERVICE_UNAVAILABLE,
        "{}",
        waited.body
    );
    assert_eq!(waited.body["code"], "server.busy");
    drop(held);
    let added = run(&t, &t.owner, "users.add", input).await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.body);
}
