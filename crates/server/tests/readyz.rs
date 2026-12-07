//! H0-12 corrective (#58, D2): `/healthz` is a cheap public liveness answer
//! that writes nothing; `/readyz` is a loopback-only verdict built from a
//! background write probe, migrations, the audit status and the critical
//! tasks. Outbox and provider state are not readiness inputs: they belong
//! to `ground status`.

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode},
};
use ground_core::{
    capability::Capabilities, clock, config::Config, module::Module, site::SiteModule,
};
use ground_server::app::{AppState, build_state};
use ground_server::health::{self, AuditState};
use http_body_util::BodyExt;
use serde_json::Value;
use std::net::SocketAddr;
use std::time::{Duration, Instant};
use tower::ServiceExt;

fn config(dir: &std::path::Path) -> Config {
    Config {
        data_dir: dir.to_path_buf(),
        bind: "127.0.0.1:0".parse().unwrap(),
        base_url: "http://127.0.0.1/".parse().unwrap(),
        key_file: None,
        timezone: "Asia/Tehran".into(),
        bale: None,
        ai: vec![],
        sms: vec![],
        trust_proxy: false,
        zibal: None,
        wallet: None,
    }
}

/// The health routes over a state with no background tasks, so each test
/// drives the probe and the audit itself (no races with a ticking task).
async fn setup() -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let state = build_state(config(dir.path()), modules, Capabilities::default())
        .await
        .unwrap();
    health::write_probe(&state).await;
    health::refresh_audit(&state).await;
    let app = health::health_router().with_state(state.clone());
    (app, state, dir)
}

async fn get(app: &Router, req: Request<Body>) -> (StatusCode, String) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

async fn readyz(app: &Router) -> (StatusCode, Value) {
    let (status, body) = get(app, Request::get("/readyz").body(Body::empty()).unwrap()).await;
    (status, serde_json::from_str(&body).unwrap())
}

async fn exec(state: &AppState, sql: &str) {
    sqlx::query(sqlx::AssertSqlSafe(sql.to_owned()))
        .execute(&state.pool)
        .await
        .unwrap();
}

async fn count(state: &AppState, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

async fn refuse_heartbeat_writes(state: &AppState) {
    for t in ["INSERT", "UPDATE"] {
        exec(
            state,
            &format!(
                "CREATE TRIGGER heartbeat_refuse_{t} BEFORE {t} ON heartbeat \
                 BEGIN SELECT RAISE(ABORT, 'attempt to write a readonly database'); END"
            ),
        )
        .await;
    }
}

fn minutes_ago(m: i64) -> String {
    clock::to_db(clock::now_utc() - chrono::Duration::minutes(m))
}

#[tokio::test]
async fn a_fresh_site_is_ready_and_the_body_holds_states_only() {
    let (app, _state, _dir) = setup().await;
    let (status, body) = readyz(&app).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "ready");
    let checks = body["checks"].as_object().unwrap();
    for name in ["write_probe", "migrations", "audit", "tasks"] {
        assert_eq!(checks[name], "ok", "{body}");
    }
    // Names and states only: every value is a short word, no counts, no times.
    for v in checks.values() {
        assert!(v.is_string(), "{body}");
    }
    let text = body.to_string();
    assert!(!text.chars().any(|c| c.is_ascii_digit()), "{text}");
}

#[tokio::test]
async fn healthz_writes_nothing_and_says_only_ok() {
    let (app, state, _dir) = setup().await;
    let heartbeats = count(&state, "heartbeat").await;
    let events = count(&state, "event_log").await;
    let at: String = sqlx::query_scalar("SELECT at FROM heartbeat WHERE id = 1")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    // A write would now fail; /healthz must not notice.
    refuse_heartbeat_writes(&state).await;
    for _ in 0..3 {
        let (status, body) = get(&app, Request::get("/healthz").body(Body::empty()).unwrap()).await;
        assert_eq!((status, body.as_str()), (StatusCode::OK, "ok"));
    }
    assert_eq!(count(&state, "heartbeat").await, heartbeats);
    assert_eq!(count(&state, "event_log").await, events);
    let after: String = sqlx::query_scalar("SELECT at FROM heartbeat WHERE id = 1")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(after, at, "the heartbeat row is untouched");
}

#[tokio::test]
async fn readyz_through_a_proxy_is_not_found() {
    let (app, _state, _dir) = setup().await;
    for (name, value) in [
        ("x-forwarded-for", "203.0.113.9"),
        ("forwarded", "for=203.0.113.9"),
        ("x-real-ip", "203.0.113.9"),
    ] {
        let req = Request::get("/readyz")
            .header(name, value)
            .body(Body::empty())
            .unwrap();
        let (status, body) = get(&app, req).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{name}");
        assert!(!body.contains("ready"), "{body}");
    }
}

#[tokio::test]
async fn readyz_from_a_remote_peer_is_not_found_and_loopback_is_served() {
    let (app, _state, _dir) = setup().await;
    let remote: SocketAddr = "203.0.113.9:40000".parse().unwrap();
    let mut req = Request::get("/readyz").body(Body::empty()).unwrap();
    req.extensions_mut().insert(ConnectInfo(remote));
    assert_eq!(get(&app, req).await.0, StatusCode::NOT_FOUND);

    let local: SocketAddr = "127.0.0.1:40000".parse().unwrap();
    let mut req = Request::get("/readyz").body(Body::empty()).unwrap();
    req.extensions_mut().insert(ConnectInfo(local));
    assert_eq!(get(&app, req).await.0, StatusCode::OK);
}

#[tokio::test]
async fn a_stale_write_probe_is_not_ready() {
    let (app, state, _dir) = setup().await;
    assert_eq!(readyz(&app).await.0, StatusCode::OK);

    // The probe now fails, and its last success is 91 s old.
    refuse_heartbeat_writes(&state).await;
    health::write_probe(&state).await;
    state
        .readiness
        .set_last_probe_ok(Instant::now().checked_sub(Duration::from_secs(91)));
    let (status, body) = readyz(&app).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["status"], "not_ready");
    assert_eq!(body["checks"]["write_probe"], "stale");

    exec(&state, "DROP TRIGGER heartbeat_refuse_INSERT").await;
    exec(&state, "DROP TRIGGER heartbeat_refuse_UPDATE").await;
    health::write_probe(&state).await;
    assert_eq!(readyz(&app).await.0, StatusCode::OK, "recovers");
}

#[tokio::test]
async fn a_probe_that_never_ran_is_not_ready() {
    let (app, state, _dir) = setup().await;
    state.readiness.set_last_probe_ok(None);
    let (status, body) = readyz(&app).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["checks"]["write_probe"], "stale");
}

#[tokio::test]
async fn an_initializing_audit_is_not_ready() {
    let (app, state, _dir) = setup().await;
    *state.audit.write().unwrap() = health::AuditStatus::default();
    let (status, body) = readyz(&app).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["checks"]["audit"], "initializing");
}

#[tokio::test]
async fn a_stale_or_failed_audit_is_not_ready() {
    let (app, state, _dir) = setup().await;
    state.audit.write().unwrap().verified_at = Some(clock::now_utc() - chrono::Duration::hours(27));
    let (status, body) = readyz(&app).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["checks"]["audit"], "stale");

    *state.audit.write().unwrap() = health::AuditStatus {
        state: AuditState::Failed,
        verified_at: None,
        first_bad_seq: None,
    };
    let (status, body) = readyz(&app).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["checks"]["audit"], "failed");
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
    assert_eq!(body["checks"]["audit"], "broken");
    assert!(!body.to_string().contains("seq"), "{body}");
}

#[tokio::test]
async fn a_crash_looping_critical_task_is_not_ready() {
    let (app, state, _dir) = setup().await;
    for _ in 0..3 {
        state.tasks.record_panic("outbox");
    }
    assert_eq!(
        readyz(&app).await.0,
        StatusCode::OK,
        "the outbox is not a critical task"
    );
    for _ in 0..3 {
        state.tasks.record_panic("audit-verify");
    }
    let (status, body) = readyz(&app).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["checks"]["tasks"], "crash_loop");
}

#[tokio::test]
async fn outbox_trouble_keeps_the_site_ready() {
    let (app, state, _dir) = setup().await;
    exec(
        &state,
        &format!(
            "INSERT INTO outbox (id, channel, recipient, body, status, next_at, created_at)
             VALUES ('f', 'bale', '1', '', 'failed', '{}', '{}'),
                    ('p', 'bale', '1', 'x', 'pending', '{}', '{}')",
            minutes_ago(3),
            minutes_ago(30),
            minutes_ago(120),
            minutes_ago(120)
        ),
    )
    .await;
    let (status, body) = readyz(&app).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["checks"].get("outbox").is_none(), "{body}");
}

#[tokio::test]
async fn the_running_app_probes_in_the_background() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _state) = ground_server::app::build_app(config(dir.path()))
        .await
        .unwrap();
    // The probe and the audit run at start-up; give them a moment.
    let mut last = None;
    for _ in 0..50 {
        let (status, body) = readyz(&app).await;
        if status == StatusCode::OK {
            return;
        }
        last = Some(body);
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("never ready: {last:?}");
}

#[tokio::test]
async fn the_cli_probe_passes_over_loopback() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _state) = ground_server::app::build_app(config(dir.path()))
        .await
        .unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap();
    });
    let mut last = String::new();
    for _ in 0..50 {
        let probe = tokio::task::spawn_blocking(move || {
            health::probe(addr, "/readyz", Duration::from_secs(2))
        })
        .await
        .unwrap();
        match probe {
            Ok(()) => return,
            Err(e) => last = e,
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("`ground health --ready` probe never passed: {last}");
}
