//! Polish note 65: `GET /v1/overview` is the dashboard home's site overview.
//! Owner only, read-only, metadata only: no secret, key or recipient ever
//! appears in it.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use chrono::{Duration, Utc};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    backup,
    capability::Capabilities,
    clock,
    config::{AiConfig, Config, ZibalConfig},
    module::Module,
};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
use serde_json::{Value, json};
use tower::ServiceExt;

const AI_TOKEN: &str = "sk-secret-ai-token";
const MERCHANT: &str = "merchant-secret-123";

async fn setup(config: Config) -> (Router, AppState) {
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let (app, state) = build_app_with(config, modules, Capabilities::default())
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
    (app, state)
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

async fn get(app: &Router, cookie: Option<&str>) -> (StatusCode, Value, String) {
    let mut b = Request::get("/v1/overview");
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    let res = app
        .clone()
        .oneshot(b.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        text,
    )
}

#[tokio::test]
async fn needs_a_session_and_the_owner() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _state) = setup(Config::minimal(dir.path())).await;
    assert_eq!(get(&app, None).await.0, StatusCode::UNAUTHORIZED);
    let editor = login(&app, "editor").await;
    assert_eq!(get(&app, Some(&editor)).await.0, StatusCode::FORBIDDEN);
    let owner = login(&app, "owner").await;
    assert_eq!(get(&app, Some(&owner)).await.0, StatusCode::OK);
}

#[tokio::test]
async fn a_fresh_site_reports_its_state_without_writing() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = setup(Config::minimal(dir.path())).await;
    let owner = login(&app, "owner").await;
    let events: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM event_log")
        .fetch_one(&state.pool)
        .await
        .unwrap();

    let (status, o, _) = get(&app, Some(&owner)).await;
    assert_eq!(status, StatusCode::OK);
    let checks: Vec<&str> = o["health"]["checks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(checks, ["write_probe", "migrations", "audit", "tasks"]);
    // Start-up checks may or may not have run yet; never "degraded" here
    // (nothing failed, nothing overdue).
    assert!(["healthy", "critical"].contains(&o["health"]["level"].as_str().unwrap()));
    assert_eq!(o["version"]["version"], karb_server::api::site::VERSION);
    assert_eq!(o["migrations"]["applied"], o["migrations"]["carried"]);
    assert!(o["migrations"]["last_version"].as_i64().unwrap() >= 21);
    assert!(o["migrations"]["last_at"].as_str().unwrap().ends_with('Z'));
    assert_eq!(o["backup"], json!({"last_at": null, "overdue": false}));
    assert_eq!(
        o["services"],
        json!({
            "ai": {"configured": false, "providers": []},
            "sms": {"configured": false, "providers": []},
            "bale": {"own_bot": false, "linked": false},
            "payments": {"configured": false, "test_mode": false}
        })
    );
    assert_eq!(
        o["outbox"],
        json!({"pending": 0, "failed": 0, "failed_24h": 0, "stuck": false, "waiting_since": null})
    );
    assert_eq!(o["alerts"], json!({"unheard": false, "no_provider": false}));
    assert_eq!(o["brief_channel"], "none");
    assert_eq!(o["spend"]["month_rial"], 0);

    let after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM event_log")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(events, after, "reading the overview appends nothing");
}

#[tokio::test]
async fn counts_spend_failures_and_backups_and_names_no_secret() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = Config::minimal(dir.path());
    config.ai = vec![AiConfig {
        id: "avalai".into(),
        api_base: "https://ai.example/v1".parse().unwrap(),
        model: "m".into(),
        token: Some(AI_TOKEN.into()),
        timeout_secs: 10,
        local: false,
    }];
    config.zibal = Some(ZibalConfig {
        merchant: MERCHANT.into(),
        api_base: None,
        timeout_secs: 10,
    });
    let (app, state) = setup(config).await;
    let pool = &state.pool;
    let now = Utc::now();

    // Ready: a write probe and an audit run, as the running server does.
    karb_server::health::write_probe(&state).await;
    karb_server::health::refresh_audit(&state).await;

    // A capture now counts; one 40 days ago is before this month.
    for (at, amount) in [(now, 12_000), (now - Duration::days(40), 99_000)] {
        sqlx::query(
            "INSERT INTO ledger_entry (at, kind, amount_rial, actor) VALUES (?, 'capture', ?, 'system')",
        )
        .bind(clock::to_db(at))
        .bind(amount)
        .execute(pool)
        .await
        .unwrap();
    }
    // One message failed an hour ago.
    sqlx::query(
        "INSERT INTO outbox (id, channel, recipient, body, status, attempts, next_at, created_at) \
         VALUES ('m1', 'bale', 'chat-777', 'secret body', 'failed', 5, ?, ?)",
    )
    .bind(clock::to_db(now - Duration::hours(1)))
    .bind(clock::to_db(now - Duration::hours(2)))
    .execute(pool)
    .await
    .unwrap();
    // The newest backup is two days old: overdue.
    let taken = now - Duration::days(2);
    backup::record(pool, taken).await.unwrap();

    let owner = login(&app, "owner").await;
    let (status, o, text) = get(&app, Some(&owner)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(o["health"]["level"], "degraded");
    assert_eq!(o["outbox"]["failed"], 1);
    assert_eq!(o["outbox"]["failed_24h"], 1);
    assert_eq!(o["backup"]["last_at"], clock::to_db(taken));
    assert_eq!(o["backup"]["overdue"], true);
    assert_eq!(o["services"]["ai"]["configured"], true);
    assert_eq!(o["services"]["ai"]["providers"], json!(["avalai"]));
    assert_eq!(o["services"]["payments"]["configured"], true);
    assert_eq!(o["services"]["payments"]["test_mode"], false);
    assert_eq!(o["spend"]["month_rial"], 12_000);
    for secret in [AI_TOKEN, MERCHANT, "chat-777", "secret body", "ai.example"] {
        assert!(!text.contains(secret), "the overview leaks {secret}");
    }
}

/// #321: a form that stores requests while no alert target is set.
#[tokio::test]
async fn requests_with_no_alert_target_are_degraded_until_one_is_set() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = setup(Config::minimal(dir.path())).await;
    let owner = login(&app, "owner").await;
    sqlx::query(
        "INSERT INTO site_modules (module, enabled, updated_at) VALUES ('leads', 1, '2026-12-14T00:00:00.000Z')
         ON CONFLICT(module) DO UPDATE SET enabled = 1",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    let (_, o, _) = get(&app, Some(&owner)).await;
    assert_eq!(o["alerts"]["unheard"], true, "{o}");
    assert_eq!(o["alerts"]["no_provider"], false, "{o}");
    assert_ne!(o["health"]["level"], "healthy", "{o}");

    // A mobile alone is not a target while the site has no SMS provider.
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version) VALUES ('notify', '{"bale_chat_id":null,"sms_phone":"09121234567"}', 1)"#,
    )
    .execute(&state.pool)
    .await
    .unwrap();
    let (_, o, _) = get(&app, Some(&owner)).await;
    assert_eq!(o["alerts"]["unheard"], true, "{o}");
    assert_eq!(o["alerts"]["no_provider"], true, "{o}");

    sqlx::query(r#"UPDATE settings SET value = '{"bale_chat_id":"777"}' WHERE "group" = 'notify'"#)
        .execute(&state.pool)
        .await
        .unwrap();
    let (_, o, _) = get(&app, Some(&owner)).await;
    assert_eq!(o["alerts"]["unheard"], false, "{o}");
}
