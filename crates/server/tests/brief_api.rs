//! `GET /v1/brief`: owner only, empty while the brief is off, the brief's own
//! lines with or without a channel, and at most one proactive card with its
//! exact text and receiver. Reading writes and sends nothing.
#![cfg(feature = "leads")]

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use chrono::{Duration, Utc};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, ActorKind, create_user},
    capability::Capabilities,
    clock::FixedClock,
    config::Config,
    ctx::Ctx,
    module::Module,
};
use karb_server::app::{AppState, build_app_with, build_state};
use karb_site::SiteModule;
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

/// One password for the run, made here: no secret literal in the source.
fn password() -> &'static str {
    static PASSWORD: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PASSWORD.get_or_init(|| format!("pw-{:016x}", rand::random::<u64>()))
}

const PHONE: &str = "09125550001";

fn modules() -> Vec<Box<dyn Module>> {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    modules
}

/// Writes the job rows and pauses the two jobs that act on what these tests
/// set up, before a server starts on them: a new job is due at once, and a
/// late first pass filed the cards, or wrote a case's row, beside the test.
/// The server's start keeps the pause.
async fn pause_the_jobs(dir: &std::path::Path) {
    let state = build_state(Config::minimal(dir), modules(), Capabilities::default())
        .await
        .unwrap();
    state.jobs.sync().await.unwrap();
    for name in ["brief.send", karb_server::proactive::JOB.name] {
        run(
            &state,
            owner(),
            0,
            "job.pause",
            json!({"name": name, "on": true}),
        )
        .await;
    }
    state.pool.close().await;
}

async fn setup(dir: &std::path::Path) -> (Router, AppState) {
    pause_the_jobs(dir).await;
    let (app, state) = build_app_with(Config::minimal(dir), modules(), Capabilities::default())
        .await
        .unwrap();
    create_user(&state.pool, "owner", password(), "admin")
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES ('r-editor', 'editor', '[\"page:*\"]')",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    create_user(&state.pool, "editor", password(), "editor")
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
                    json!({"username": username, "password": password()}).to_string(),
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

async fn get(app: &Router, cookie: Option<&str>) -> (StatusCode, Value) {
    let mut b = Request::get("/v1/brief");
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
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn run(state: &AppState, actor: Actor, days_ago: i64, command: &str, input: Value) -> Value {
    let ctx = Ctx {
        clock: Arc::new(FixedClock(Utc::now() - Duration::days(days_ago))),
        ..Ctx::system(actor)
    };
    state.commands.run(&ctx, command, input).await.unwrap()
}

fn owner() -> Actor {
    Actor {
        sub: "owner-1".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    }
}

async fn set(state: &AppState, group: &str, value: Value) {
    run(
        state,
        owner(),
        0,
        "settings.update",
        json!({"group": group, "version": 0, "value": value}),
    )
    .await;
}

async fn brief_on(state: &AppState) {
    set(
        state,
        "brief",
        json!({"enabled": true, "hour": 8, "quiet_line": false}),
    )
    .await;
}

/// A visitor's request left unanswered for two days.
async fn old_lead(state: &AppState, phone: &str) {
    let visitor = Actor::visitor(state.modules.intake_perms());
    run(
        state,
        visitor,
        2,
        "lead.intake",
        json!({"data": {"name": "نمونه", "phone": phone, "message": "سلام",
                        "page": "home", "consent": true}}),
    )
    .await;
}

/// The brief on, the lead rule on, `phones` unanswered and their cards filed.
async fn with_cards(state: &AppState, phones: &[&str]) {
    brief_on(state).await;
    for phone in phones {
        old_lead(state, phone).await;
    }
    let mut proactive =
        serde_json::to_value(karb_server::proactive::ProactiveSettings::default()).unwrap();
    proactive["lead_enabled"] = json!(true);
    set(state, "proactive", proactive).await;
    let job = Actor::job(karb_server::proactive::JOB.perms);
    assert_eq!(
        run(state, job, 0, "proactive.scan", json!({})).await["filed"],
        phones.len()
    );
}

async fn queued(state: &AppState) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM outbox")
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn needs_the_owner() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _state) = setup(dir.path()).await;
    assert_eq!(get(&app, None).await.0, StatusCode::UNAUTHORIZED);
    let editor = login(&app, "editor").await;
    assert_eq!(get(&app, Some(&editor)).await.0, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn no_right_to_the_source_shows_neither_count_nor_card() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = setup(dir.path()).await;
    with_cards(&state, &[PHONE]).await;
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES ('r-status', 'status', '[\"site:status\"]')",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    create_user(&state.pool, "status", password(), "status")
        .await
        .unwrap();
    let cookie = login(&app, "status").await;
    let (status, b) = get(&app, Some(&cookie)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(b["waiting"], 0);
    assert_eq!(b["lines"], json!([]));
    assert_eq!(b["proposal"], Value::Null);

    // The same day, the owner sees all three.
    let cookie = login(&app, "owner").await;
    let (_, b) = get(&app, Some(&cookie)).await;
    assert_eq!(b["waiting"], 1);
    assert_eq!(b["lines"].as_array().unwrap().len(), 2);
    assert_eq!(b["proposal"]["phone"], PHONE);
}

#[tokio::test]
async fn empty_while_the_brief_is_off() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = setup(dir.path()).await;
    old_lead(&state, PHONE).await;
    let owner = login(&app, "owner").await;
    let (status, b) = get(&app, Some(&owner)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        b,
        json!({"enabled": false, "can_leave": false, "no_provider": false, "waiting": 0,
               "lines": [], "done": null, "proposal": null})
    );
}

#[tokio::test]
async fn a_quiet_day_has_no_lines() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = setup(dir.path()).await;
    brief_on(&state).await;
    let owner = login(&app, "owner").await;
    let (_, b) = get(&app, Some(&owner)).await;
    assert_eq!(b["lines"], json!([]));
    assert_eq!(b["proposal"], Value::Null);
}

#[tokio::test]
async fn the_lines_are_there_with_no_channel_and_nothing_is_queued() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = setup(dir.path()).await;
    brief_on(&state).await;
    old_lead(&state, PHONE).await;
    let before = queued(&state).await;
    let owner = login(&app, "owner").await;
    let (_, b) = get(&app, Some(&owner)).await;
    assert_eq!(b["can_leave"], false);
    assert_eq!(b["lines"][0]["path"], "/e/lead?status=new");
    assert_eq!(b["lines"][0]["text"], "۱ درخواست بی‌پاسخ، قدیمی‌ترین ۲ روز");
    assert_eq!(queued(&state).await, before);
}

#[tokio::test]
async fn one_card_with_its_rule_text_and_receiver() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = setup(dir.path()).await;
    with_cards(&state, &[PHONE]).await;
    let cookie = login(&app, "owner").await;
    let (_, b) = get(&app, Some(&cookie)).await;
    let card = &b["proposal"];
    assert_eq!(card["kind"], "lead");
    assert_eq!(card["channel"], "sms");
    assert_eq!(card["days"], 2);
    assert_eq!(card["name"], "نمونه");
    assert_eq!(card["phone"], PHONE);
    assert!(card["text"].as_str().unwrap().starts_with("سلام."));
    assert_eq!(card["approve"]["command"], "proposal.decide");
    assert_eq!(b["waiting"], 1);
    assert_eq!(b["done"], Value::Null);
}

#[tokio::test]
async fn no_second_card_on_the_day_one_was_decided() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = setup(dir.path()).await;
    with_cards(&state, &[PHONE, "09125550002"]).await;
    let cookie = login(&app, "owner").await;
    let (_, b) = get(&app, Some(&cookie)).await;
    let reject = b["proposal"]["reject"]["input"].clone();
    run(&state, owner(), 0, "proposal.decide", reject).await;

    // The same answer on every later read of that day.
    for _ in 0..2 {
        let (_, b) = get(&app, Some(&cookie)).await;
        assert_eq!(b["proposal"], Value::Null);
        assert_eq!(b["done"], "set_aside");
        assert_eq!(b["waiting"], 1);
    }

    // The next day the other card is offered.
    sqlx::query("UPDATE proposal SET decided_at = ? WHERE status = 'rejected'")
        .bind(karb_core::clock::to_db(Utc::now() - Duration::days(2)))
        .execute(&state.pool)
        .await
        .unwrap();
    let (_, b) = get(&app, Some(&cookie)).await;
    assert_eq!(b["done"], Value::Null);
    assert_eq!(b["proposal"]["phone"].as_str().unwrap().len(), PHONE.len());
}

/// An answered request is not waiting, nor one with a status nobody knows; one
/// stored without a status is, and the age is that of the oldest that waits.
#[tokio::test]
async fn the_waiting_count_takes_new_requests_and_ones_without_a_status() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = setup(dir.path()).await;
    brief_on(&state).await;
    for (days, phone) in [
        (7, "09125550004"),
        (5, "09125550002"),
        (3, "09125550003"),
        (2, PHONE),
    ] {
        let visitor = Actor::visitor(state.modules.intake_perms());
        let data = json!({"name": "نمونه", "phone": phone, "message": "سلام",
                          "page": "home", "consent": true});
        run(
            &state,
            visitor,
            days,
            "lead.intake",
            json!({ "data": data }),
        )
        .await;
    }
    for (phone, sql) in [
        (
            "09125550004",
            "UPDATE leads_lead SET data = json_set(data, '$.status', 'spam') \
             WHERE json_extract(data, '$.phone') = ?",
        ),
        (
            "09125550002",
            "UPDATE leads_lead SET data = json_set(data, '$.status', 'contacted') \
             WHERE json_extract(data, '$.phone') = ?",
        ),
        (
            "09125550003",
            "UPDATE leads_lead SET data = json_remove(data, '$.status') \
             WHERE json_extract(data, '$.phone') = ?",
        ),
    ] {
        let done = sqlx::query(sql)
            .bind(phone)
            .execute(&state.pool)
            .await
            .unwrap();
        assert_eq!(done.rows_affected(), 1, "{phone}");
    }
    let owner = login(&app, "owner").await;
    let (_, b) = get(&app, Some(&owner)).await;
    assert_eq!(b["lines"][0]["text"], "۲ درخواست بی‌پاسخ، قدیمی‌ترین ۳ روز");
}
