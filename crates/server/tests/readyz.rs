//! H0-12: `/readyz` tells the truth. `/healthz` passed today's production
//! fault (a database the site could read but not write); this must not.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use ground_core::{clock, config::Config};
use ground_server::app::{AppState, build_app};
use ground_server::health;
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

async fn setup() -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        data_dir: dir.path().to_path_buf(),
        bind: "127.0.0.1:0".parse().unwrap(),
        base_url: "http://127.0.0.1/".parse().unwrap(),
        key_file: None,
        timezone: "Asia/Tehran".into(),
        bale: None,
        ai: vec![],
        trust_proxy: false,
        wallet: None,
    };
    let (app, state) = build_app(config).await.unwrap();
    health::refresh_audit(&state).await;
    (app, state, dir)
}

async fn readyz(app: &Router) -> (StatusCode, Value) {
    let res = app
        .clone()
        .oneshot(Request::get("/readyz").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&body).unwrap())
}

async fn exec(state: &AppState, sql: &str) {
    sqlx::query(sqlx::AssertSqlSafe(sql.to_owned()))
        .execute(&state.pool)
        .await
        .unwrap();
}

fn minutes_ago(m: i64) -> String {
    clock::to_db(clock::now_utc() - chrono::Duration::minutes(m))
}

#[tokio::test]
async fn a_fresh_site_is_ready() {
    let (app, _state, _dir) = setup().await;
    let (status, body) = readyz(&app).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "ready");
    let c = &body["checks"];
    assert_eq!(c["database_writable"], true);
    assert_eq!(c["migrations"]["current"], true);
    assert_eq!(c["outbox"]["pending"], 0);
    assert_eq!(c["audit"]["ok"], true);
    assert!(c["audit"]["last_verified_at"].is_string());
}

#[tokio::test]
async fn a_database_that_refuses_writes_is_not_ready() {
    let (app, state, _dir) = setup().await;
    for t in ["INSERT", "UPDATE"] {
        exec(
            &state,
            &format!(
                "CREATE TRIGGER heartbeat_refuse_{t} BEFORE {t} ON heartbeat \
                 BEGIN SELECT RAISE(ABORT, 'attempt to write a readonly database'); END"
            ),
        )
        .await;
    }
    let (status, body) = readyz(&app).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["status"], "not_ready");
    assert_eq!(body["checks"]["database_writable"], false);

    exec(&state, "DROP TRIGGER heartbeat_refuse_INSERT").await;
    exec(&state, "DROP TRIGGER heartbeat_refuse_UPDATE").await;
    assert_eq!(readyz(&app).await.0, StatusCode::OK, "recovers");
}

#[tokio::test]
async fn an_overdue_message_makes_the_site_not_ready() {
    let (app, state, _dir) = setup().await;
    // Due 5 minutes ago: still fine.
    exec(
        &state,
        &format!(
            "INSERT INTO outbox (id, channel, recipient, body, status, next_at, created_at)
         VALUES ('a', 'bale', '1', 'x', 'pending', '{}', '{}')",
            minutes_ago(5),
            minutes_ago(5)
        ),
    )
    .await;
    let (status, body) = readyz(&app).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["checks"]["outbox"]["pending"], 1);

    // Due 20 minutes ago: deliveries are stuck.
    exec(
        &state,
        &format!(
            "UPDATE outbox SET next_at = '{}' WHERE id = 'a'",
            minutes_ago(20)
        ),
    )
    .await;
    let (status, body) = readyz(&app).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(
        body["checks"]["outbox"]["oldest_due_minutes"]
            .as_i64()
            .unwrap()
            >= 19
    );

    exec(&state, "UPDATE outbox SET status = 'sent' WHERE id = 'a'").await;
    assert_eq!(readyz(&app).await.0, StatusCode::OK, "recovers once sent");
}

#[tokio::test]
async fn a_recent_terminal_failure_makes_the_site_not_ready() {
    let (app, state, _dir) = setup().await;
    exec(
        &state,
        &format!(
            "INSERT INTO outbox (id, channel, recipient, body, status, next_at, created_at)
         VALUES ('f', 'bale', '1', '', 'failed', '{}', '{}')",
            minutes_ago(3),
            minutes_ago(30)
        ),
    )
    .await;
    let (status, body) = readyz(&app).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["checks"]["outbox"]["failed_24h"], 1);

    // A day later it is history, not an alarm.
    exec(
        &state,
        &format!(
            "UPDATE outbox SET next_at = '{}' WHERE id = 'f'",
            minutes_ago(25 * 60)
        ),
    )
    .await;
    let (status, body) = readyz(&app).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["checks"]["outbox"]["failed_total"], 1);
}

#[tokio::test]
async fn a_tampered_audit_chain_is_not_ready() {
    let (app, state, _dir) = setup().await;
    ground_core::auth::create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let admin = ground_core::auth::session_user(
        &state.pool,
        &ground_core::auth::login(&state.pool, "admin", "pw-123456")
            .await
            .unwrap(),
    )
    .await
    .unwrap()
    .unwrap();
    state
        .commands
        .run(
            &ground_core::ctx::Ctx::system(admin),
            "page.create",
            serde_json::json!({"data": {"slug": "x", "title": "x", "published": false, "doc": {"sections": []}}}),
        )
        .await
        .unwrap();
    health::refresh_audit(&state).await;
    assert_eq!(readyz(&app).await.0, StatusCode::OK);

    exec(&state, "DROP TRIGGER event_log_no_update").await;
    exec(
        &state,
        "UPDATE event_log SET event = 'forged' WHERE seq = 1",
    )
    .await;
    health::refresh_audit(&state).await;
    let (status, body) = readyz(&app).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["checks"]["audit"]["ok"], false);
    assert_eq!(body["checks"]["audit"]["first_bad_seq"], 1);
}
