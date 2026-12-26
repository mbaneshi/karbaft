//! H0-9 (K7): terminal outbox failures are visible and retryable.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, create_user},
    capability::{Capabilities, FakeMessenger},
    command::CommandError,
    config::Config,
    ctx::Ctx,
    module::Module,
    outbox, retention,
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

const BODY: &str = "سرنخ تازه از home\nنام: مریم\nتلفن: 09121234567\nسلام";

struct T {
    app: Router,
    state: AppState,
    fake: Arc<FakeMessenger>,
    caps: Capabilities,
    _dir: tempfile::TempDir,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let fake = Arc::new(FakeMessenger::default());
    let caps = Capabilities::default().with_messenger(fake.clone());
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps.clone())
        .await
        .unwrap();
    create_user(&state.pool, "owner", "pw-123456", "admin")
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES ('r-editor', 'editor', '[\"page:*\"]')",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    create_user(&state.pool, "editor", "pw-123456", "editor")
        .await
        .unwrap();
    T {
        app,
        state,
        fake,
        caps,
        _dir: dir,
    }
}

fn system() -> Ctx {
    Ctx::system(Actor::system())
}

/// Queues `BODY` for `recipient` and lets delivery fail for good.
async fn failed_message(t: &T, recipient: &str) -> String {
    let mut tx = t.state.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    let id = outbox::enqueue(&mut tx, &system(), "bale", recipient, BODY)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    // The provider echoes the recipient and a phone number in its error.
    *t.fake.fail_message.lock().unwrap() =
        Some(format!("chat {recipient} not found (owner 09351112233)"));
    sqlx::query("UPDATE outbox SET attempts = 5 WHERE id = ?")
        .bind(&id)
        .execute(&t.state.pool)
        .await
        .unwrap();
    t.fake.down.store(true, std::sync::atomic::Ordering::SeqCst);
    outbox::run_due(&t.state.pool, &t.caps, t.state.clock.as_ref(), 10)
        .await
        .unwrap();
    t.fake
        .down
        .store(false, std::sync::atomic::Ordering::SeqCst);
    let status: String = sqlx::query_scalar("SELECT status FROM outbox WHERE id = ?")
        .bind(&id)
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(status, "failed");
    id
}

async fn login(app: &Router, username: &str) -> String {
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": username, "password": "pw-123456"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: &str,
    body: Option<Value>,
) -> (StatusCode, String) {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::COOKIE, cookie);
    let req = match body {
        Some(b) => req
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

#[tokio::test]
async fn a_message_being_retried_is_reported_as_waiting_not_sent() {
    let t = setup().await;
    let owner = login(&t.app, "owner").await;
    let mut tx = t.state.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    outbox::enqueue(&mut tx, &system(), "bale", "777", BODY)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    // The alert target is down: the message stays queued for another try.
    t.fake.down.store(true, std::sync::atomic::Ordering::SeqCst);
    outbox::run_due(&t.state.pool, &t.caps, t.state.clock.as_ref(), 10)
        .await
        .unwrap();

    let get = |uri: &'static str| {
        let (app, owner) = (t.app.clone(), owner.clone());
        async move {
            let (status, text) = call(&app, "GET", uri, &owner, None).await;
            assert_eq!(status, StatusCode::OK, "{text}");
            serde_json::from_str::<Value>(&text).unwrap()
        }
    };
    let overview = get("/v1/overview").await;
    assert_eq!(overview["outbox"]["failed"], 0);
    assert_eq!(overview["outbox"]["pending"], 1);
    assert!(
        overview["outbox"]["waiting_since"].is_string(),
        "{overview}"
    );
    let list = get("/v1/outbox/failures").await;
    assert_eq!(list["total"], 0);
    assert_eq!(list["waiting"], 1);
    assert_eq!(list["waiting_since"], overview["outbox"]["waiting_since"]);
}

#[tokio::test]
async fn the_owner_sees_failures_without_personal_data() {
    let t = setup().await;
    let id = failed_message(&t, "5551234777").await;
    let owner = login(&t.app, "owner").await;
    let (status, text) = call(&t.app, "GET", "/v1/outbox/failures", &owner, None).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    for secret in ["مریم", "09121234567", "09351112233", "5551234777", "سلام"] {
        assert!(!text.contains(secret), "failures leak {secret}: {text}");
    }
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["total"], 1);
    let f = &v["items"][0];
    assert_eq!(f["id"], json!(id));
    assert_eq!(f["channel"], "bale");
    assert_eq!(f["recipient"], "…777");
    assert_eq!(f["attempts"], 6);
    assert_eq!(f["retryable"], true);
    assert!(f.get("body").is_none());
    let error = f["error"].as_str().unwrap();
    assert!(
        error.contains("[RECIPIENT]") && error.contains("[PHONE_1]"),
        "{error}"
    );
}

#[tokio::test]
async fn only_the_owner_may_list_or_retry() {
    let t = setup().await;
    let id = failed_message(&t, "777").await;
    let editor = login(&t.app, "editor").await;
    let (status, _) = call(&t.app, "GET", "/v1/outbox/failures", &editor, None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = call(
        &t.app,
        "POST",
        "/v1/commands/outbox.retry",
        &editor,
        Some(json!({"id": id})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn agents_never_get_the_retry() {
    let t = setup().await;
    let id = failed_message(&t, "777").await;
    let owner = karb_core::auth::session_user(
        &t.state.pool,
        &karb_core::auth::login(&t.state.pool, "owner", "pw-123456")
            .await
            .unwrap(),
    )
    .await
    .unwrap()
    .unwrap();
    let agent = Actor::agent_for(&owner);
    let listed = t.state.commands.list_for(&agent).to_string();
    assert!(!listed.contains("outbox.retry"), "{listed}");
    let r = t
        .state
        .commands
        .run(&Ctx::system(agent), "outbox.retry", json!({"id": id}))
        .await;
    assert!(matches!(r, Err(CommandError::Forbidden { .. })), "{r:?}");
}

#[tokio::test]
async fn retry_requeues_audits_and_delivers() {
    let t = setup().await;
    let id = failed_message(&t, "777").await;
    let owner = login(&t.app, "owner").await;
    let (status, text) = call(
        &t.app,
        "POST",
        "/v1/commands/outbox.retry",
        &owner,
        Some(json!({"id": id})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{text}");
    let (st, attempts, err): (String, i64, Option<String>) =
        sqlx::query_as("SELECT status, attempts, last_error FROM outbox WHERE id = ?")
            .bind(&id)
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
    assert_eq!((st.as_str(), attempts, err), ("pending", 0, None));
    let (event, command, kind, payload): (String, String, String, String) = sqlx::query_as(
        "SELECT event, command, actor_kind, coalesce(before,'') || coalesce(after,'')
         FROM event_log WHERE entity_type = 'outbox' AND entity_id = ?",
    )
    .bind(&id)
    .fetch_one(&t.state.pool)
    .await
    .unwrap();
    assert_eq!(
        (event.as_str(), command.as_str(), kind.as_str()),
        ("outbox.retried", "outbox.retry", "human")
    );
    assert!(
        !payload.contains("777") && !payload.contains("مریم"),
        "{payload}"
    );

    // Delivered by the next run; the list is empty again.
    *t.fake.fail_message.lock().unwrap() = None;
    let sent = outbox::run_due(&t.state.pool, &t.caps, t.state.clock.as_ref(), 10)
        .await
        .unwrap();
    assert_eq!(sent, 1);
    assert_eq!(
        t.fake.sent.lock().unwrap().as_slice(),
        [("777".to_owned(), BODY.to_owned())]
    );
    let (_, text) = call(&t.app, "GET", "/v1/outbox/failures", &owner, None).await;
    assert_eq!(serde_json::from_str::<Value>(&text).unwrap()["total"], 0);

    // A second retry of a message that is no longer failed is refused.
    let (status, text) = call(
        &t.app,
        "POST",
        "/v1/commands/outbox.retry",
        &owner,
        Some(json!({"id": id})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{text}");
    assert!(text.contains("outbox.not_failed"), "{text}");
}

#[tokio::test]
async fn a_failure_whose_text_retention_removed_is_not_retryable() {
    let t = setup().await;
    let id = failed_message(&t, "777").await;
    // Within the retry window the sweep keeps the text.
    let soon = t.state.clock.now() + chrono::Duration::days(outbox::RETRY_DAYS - 1);
    let r = retention::sweep(&t.state.pool, &[], Arc::new(Fixed(soon)))
        .await
        .unwrap();
    assert_eq!(r.outbox_bodies, 0);
    let later = t.state.clock.now() + chrono::Duration::days(outbox::RETRY_DAYS + 1);
    let r = retention::sweep(&t.state.pool, &[], Arc::new(Fixed(later)))
        .await
        .unwrap();
    assert_eq!(r.outbox_bodies, 1);
    let list = outbox::failures(&t.state.pool, t.state.clock.now(), 10)
        .await
        .unwrap();
    assert!(!list[0].retryable);
    let owner = login(&t.app, "owner").await;
    let (status, text) = call(
        &t.app,
        "POST",
        "/v1/commands/outbox.retry",
        &owner,
        Some(json!({"id": id})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{text}");
    assert!(text.contains("outbox.body_removed"), "{text}");
    let status: String = sqlx::query_scalar("SELECT status FROM outbox WHERE id = ?")
        .bind(&id)
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(status, "failed");
}

struct Fixed(chrono::DateTime<chrono::Utc>);
impl karb_core::clock::Clock for Fixed {
    fn now(&self) -> chrono::DateTime<chrono::Utc> {
        self.0
    }
}

/// A text the provider took and that did not reach the phone: listed as such,
/// without the number, not counted as failed, and no reason to call the site
/// unhealthy.
#[tokio::test]
async fn a_text_that_did_not_arrive_is_listed_and_is_no_failure() {
    let t = setup().await;
    let owner = login(&t.app, "owner").await;
    let now = karb_core::clock::to_db(t.state.clock.now());
    sqlx::query(
        "INSERT INTO outbox (id, channel, recipient, body, status, attempts, next_at, created_at,
                             sent_at, provider, provider_id, provider_code, delivery)
         VALUES ('u1', 'sms', '09121234567', 'متن', 'sent', 1, ?1, ?1, ?1, 'kavenegar', '9', '11',
                 'undelivered')",
    )
    .bind(&now)
    .execute(&t.state.pool)
    .await
    .unwrap();
    let (status, text) = call(&t.app, "GET", "/v1/outbox/failures", &owner, None).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!((&v["total"], &v["undelivered"]), (&json!(0), &json!(1)));
    let f = &v["items"][0];
    assert_eq!(
        (&f["undelivered"], &f["retryable"]),
        (&json!(true), &json!(false))
    );
    assert_eq!(f["why"], "kavenegar:11");
    assert!(
        !text.contains("09121234567") && !text.contains("متن"),
        "{text}"
    );
    let counts = karb_server::status::outbox_counts(&t.state.pool, t.state.clock.now())
        .await
        .unwrap();
    assert_eq!(
        (counts.failed, counts.failed_24h, counts.pending),
        (0, 0, 0)
    );
}
