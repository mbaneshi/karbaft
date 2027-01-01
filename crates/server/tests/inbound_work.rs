//! What happens after the route accepts an event (F2c): the job, the handlers, the failure marks
//! and the failure view.

use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use chrono::{DateTime, Utc};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, create_user},
    capability::{Capabilities, FakeInbound, Inbound, SecretSet, SiteLane},
    clock::FixedClock,
    config::Config,
    ctx::Ctx,
    module::Module,
};
use karb_server::app::{AppState, build_app_with};
use karb_server::hooks;
use karb_server::inbound_work::{Delivery, InboundHandler};
use karb_site::SiteModule;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use tower::ServiceExt;

const PATH_SECRET: &str = "Abcdefghijklmnopqrstuv-_0123";
const TOKEN: &str = "s3cret-value";

/// The time of every event here: when this program started. The site's own
/// retention sweep runs on the real clock and empties a body after seven days,
/// so a date written in the test would turn it red a week later.
fn t0() -> DateTime<Utc> {
    static START: OnceLock<DateTime<Utc>> = OnceLock::new();
    *START.get_or_init(Utc::now)
}

#[derive(Default)]
struct Recorder {
    seen: Mutex<Vec<(String, Value)>>,
    fail: Mutex<bool>,
    /// Fails the event whose `n` is 2 while set (a batch whose second event is not yet good).
    fail_second: Mutex<bool>,
    /// Every call, in order: (row id, index).
    calls: Mutex<Vec<(String, usize)>>,
    /// What a handler keyed on (row id, index) has made: once each, however often it is called.
    effects: Mutex<std::collections::BTreeSet<(String, usize)>>,
}

#[async_trait]
impl InboundHandler for Recorder {
    async fn handle(&self, _: &Ctx, d: &Delivery, event: &Inbound) -> anyhow::Result<()> {
        self.seen
            .lock()
            .unwrap()
            .push((d.provider.clone(), event.payload.clone()));
        self.calls.lock().unwrap().push((d.row_id.clone(), d.index));
        if event.payload["n"] == 2 && *self.fail_second.lock().unwrap() {
            anyhow::bail!("the second event failed");
        }
        self.effects
            .lock()
            .unwrap()
            .insert((d.row_id.clone(), d.index));
        if *self.fail.lock().unwrap() {
            anyhow::bail!("the handler failed");
        }
        Ok(())
    }
}

/// A provider that batches: a body `{"id", "events": [..]}` is one delivery of several events.
struct Batch;

impl karb_core::capability::InboundProvider for Batch {
    fn id(&self) -> &str {
        "batch"
    }
    fn lane(&self) -> SiteLane {
        SiteLane::Foreign
    }
    fn verify(
        &self,
        h: &karb_core::capability::Headers,
        raw: &[u8],
        s: &SecretSet,
    ) -> Result<karb_core::capability::inbound::Verified, karb_core::capability::Refusal> {
        FakeInbound::default().verify(h, raw, s)
    }
    fn parse(&self, raw: &[u8]) -> Result<Vec<Inbound>, karb_core::capability::Refusal> {
        let body: Value =
            serde_json::from_slice(raw).map_err(|_| karb_core::capability::Refusal::Malformed)?;
        Ok(body["events"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|payload| Inbound {
                kind: "message".into(),
                payload,
            })
            .collect())
    }
}

struct Rig {
    state: AppState,
    hooks: Router,
    handler: Arc<Recorder>,
    _dir: tempfile::TempDir,
}

async fn rig() -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (_app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    let state = AppState {
        clock: Arc::new(FixedClock(t0())),
        ..state
    };
    state.inbound.set_lane(SiteLane::Foreign);
    state
        .inbound
        .register(
            Arc::new(FakeInbound::default()),
            SecretSet::new(vec![PATH_SECRET.as_bytes().to_vec()]),
            SecretSet::new(vec![TOKEN.as_bytes().to_vec()]),
            hooks::DEFAULT_BODY_CAP,
        )
        .unwrap();
    let handler = Arc::new(Recorder::default());
    state
        .inbound
        .register(
            Arc::new(Batch),
            SecretSet::new(vec![PATH_SECRET.as_bytes().to_vec()]),
            SecretSet::new(vec![TOKEN.as_bytes().to_vec()]),
            hooks::DEFAULT_BODY_CAP,
        )
        .unwrap();
    state.inbound.set_handler("message", handler.clone());
    let hooks = hooks::routes().with_state(state.clone());
    Rig {
        state,
        hooks,
        handler,
        _dir: dir,
    }
}

async fn post_event(r: &Rig, id: &str, kind: &str) -> StatusCode {
    let body = json!({"id": id, "kind": kind, "note": "hello"}).to_string();
    let req = Request::post(format!("/hooks/fake/{PATH_SECRET}"))
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-fake-token", TOKEN)
        .body(Body::from(body))
        .unwrap();
    r.hooks.clone().oneshot(req).await.unwrap().status()
}

async fn status_of(state: &AppState, event_id: &str) -> String {
    sqlx::query_scalar("SELECT status FROM inbound_event WHERE event_id = ?")
        .bind(event_id)
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

async fn row_id(state: &AppState, event_id: &str) -> String {
    sqlx::query_scalar("SELECT id FROM inbound_event WHERE event_id = ?")
        .bind(event_id)
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

async fn wait_for_status(state: &AppState, event_id: &str, want: &str) {
    for _ in 0..100 {
        if status_of(state, event_id).await == want {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("event {event_id} never became {want}");
}

fn job_ctx(cause: Option<String>) -> Ctx {
    Ctx {
        lang: None,
        actor: Actor::job(&["inbound:system"]),
        clock: Arc::new(FixedClock(t0())),
        ids: Arc::new(karb_core::ids::UuidV7),
        cause,
    }
}

#[tokio::test]
async fn an_accepted_event_gets_one_job_that_runs_its_handler_once() {
    let r = rig().await;
    assert_eq!(post_event(&r, "e1", "message").await, StatusCode::OK);
    let id = row_id(&r.state, "e1").await;
    let jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job_once WHERE module = 'inbound' AND command = 'inbound.process' AND key = ?",
    )
    .bind(format!("ev:{id}"))
    .fetch_one(&r.state.pool)
    .await
    .unwrap();
    assert_eq!(jobs, 1);
    wait_for_status(&r.state, "e1", "done").await;
    let seen = r.handler.seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].0, "fake");
    assert_eq!(seen[0].1["note"], "hello");
    assert_eq!(r.state.inbound.counts().get("fake:processed"), Some(&1));
}

#[tokio::test]
async fn a_repeated_event_does_not_make_a_second_job() {
    let r = rig().await;
    post_event(&r, "e1", "message").await;
    post_event(&r, "e1", "message").await;
    let jobs: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job_once WHERE command = 'inbound.process'")
            .fetch_one(&r.state.pool)
            .await
            .unwrap();
    assert_eq!(jobs, 1);
}

#[tokio::test]
async fn an_event_of_a_kind_nobody_handles_is_done_and_counted() {
    let r = rig().await;
    post_event(&r, "e1", "reaction").await;
    wait_for_status(&r.state, "e1", "done").await;
    assert!(r.handler.seen.lock().unwrap().is_empty());
    assert_eq!(r.state.inbound.counts().get("fake:unhandled"), Some(&1));
}

async fn run_process(r: &Rig, id: &str, cause: Option<String>) -> Result<Value, String> {
    r.state
        .commands
        .run(&job_ctx(cause), "inbound.process", json!({ "id": id }))
        .await
        .map_err(|e| e.to_string())
}

/// An event no job has touched yet: insert the row without the sink, so the real dispatcher
/// has nothing to take.
async fn stored_only(r: &Rig, event_id: &str, body: &str) -> String {
    stored_for(r, "fake", event_id, body).await
}

async fn stored_for(r: &Rig, provider: &str, event_id: &str, body: &str) -> String {
    let id = format!("direct-{event_id}");
    let mut tx = r.state.pool.begin().await.unwrap();
    let verified = karb_core::capability::inbound::Verified {
        event_id: event_id.to_owned(),
        account: String::new(),
        timestamp: None,
    };
    karb_core::inbound::record(&mut tx, &id, provider, &verified, t0(), body)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    id
}

#[tokio::test]
async fn a_failing_handler_is_retried_until_the_last_attempt_and_then_marked_failed() {
    let r = rig().await;
    *r.handler.fail.lock().unwrap() = true;
    let id = stored_only(&r, "e1", r#"{"id":"e1","kind":"message"}"#).await;
    // A job on its first of five attempts: an error, and the event stays for the retry.
    sqlx::query(
        "INSERT INTO job_once (id, module, key, command, input, perms, lane, status, run_at,
                               attempts, max_attempts, created_at)
         VALUES ('j1', 'inbound', 'ev:x1', 'inbound.process', '{}', '[]', 'default', 'running',
                 ?1, 1, 5, ?1)",
    )
    .bind(karb_core::clock::to_db(t0()))
    .execute(&r.state.pool)
    .await
    .unwrap();
    assert!(run_process(&r, &id, Some("once:j1".into())).await.is_err());
    assert_eq!(status_of(&r.state, "e1").await, "new");
    // The fifth attempt: an error again, and now the event is failed.
    sqlx::query("UPDATE job_once SET attempts = 5 WHERE id = 'j1'")
        .execute(&r.state.pool)
        .await
        .unwrap();
    assert!(run_process(&r, &id, Some("once:j1".into())).await.is_err());
    assert_eq!(status_of(&r.state, "e1").await, "failed");
    assert_eq!(r.state.inbound.counts().get("fake:failed"), Some(&1));
}

#[tokio::test]
async fn a_failed_event_run_again_and_succeeding_is_recorded_as_done() {
    let r = rig().await;
    *r.handler.fail.lock().unwrap() = true;
    let id = stored_only(&r, "e1", r#"{"id":"e1","kind":"message"}"#).await;
    sqlx::query("UPDATE inbound_event SET status = 'failed' WHERE id = ?")
        .bind(&id)
        .execute(&r.state.pool)
        .await
        .unwrap();
    *r.handler.fail.lock().unwrap() = false;
    let out = run_process(&r, &id, None).await.unwrap();
    assert_eq!(out["processed"], 1);
    assert_eq!(status_of(&r.state, "e1").await, "done");
}

#[tokio::test]
async fn an_unreadable_or_emptied_body_fails_at_once_without_retries() {
    let r = rig().await;
    let junk = stored_only(&r, "junk", "not json").await;
    let out = run_process(&r, &junk, None)
        .await
        .expect("a permanent failure is not a retry");
    assert_eq!(out["why"], "the body cannot be read");
    assert_eq!(status_of(&r.state, "junk").await, "failed");
    let gone = stored_only(&r, "gone", "").await;
    let out = run_process(&r, &gone, None).await.unwrap();
    assert_eq!(out["why"], "the body is no longer kept");
    assert_eq!(status_of(&r.state, "gone").await, "failed");
}

#[tokio::test]
async fn processing_twice_runs_the_handler_once() {
    let r = rig().await;
    let id = stored_only(&r, "e1", r#"{"id":"e1","kind":"message"}"#).await;
    run_process(&r, &id, None).await.unwrap();
    let again = run_process(&r, &id, None).await.unwrap();
    assert_eq!(again["why"], "done");
    assert_eq!(r.handler.seen.lock().unwrap().len(), 1);
    assert_eq!(
        run_process(&r, "no-such-id", None).await.unwrap()["why"],
        "gone"
    );
}

fn pw() -> &'static str {
    static PW: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PW.get_or_init(|| format!("{:x}", std::process::id() as u128 * 7919 + 104729))
}

async fn login(app: &Router, user: &str) -> String {
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": user, "password": pw()}).to_string(),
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

#[tokio::test]
async fn the_failure_view_lists_failed_events_to_an_admin_and_never_shows_a_body() {
    let r = rig().await;
    create_user(&r.state.pool, "owner", pw(), "admin")
        .await
        .unwrap();
    let api = karb_server::api::api_router().with_state(r.state.clone());
    let id = stored_only(
        &r,
        "e9",
        r#"{"id":"e9","kind":"message","note":"PRIVATE-TEXT"}"#,
    )
    .await;
    // Make it failed through the real path: an emptied body.
    sqlx::query("UPDATE inbound_event SET body = '' WHERE id = ?")
        .bind(&id)
        .execute(&r.state.pool)
        .await
        .unwrap();
    run_process(&r, &id, None).await.unwrap();

    let anonymous = api
        .clone()
        .oneshot(
            Request::get("/v1/inbound/status")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);

    let cookie = login(&api, "owner").await;
    let res = api
        .oneshot(
            Request::get("/v1/inbound/status")
                .header(header::COOKIE, cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(!text.contains("PRIVATE-TEXT"));
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["by_status"]["failed"], 1);
    assert_eq!(v["failed"][0]["event_id"], "e9");
    assert_eq!(v["failed"][0]["provider"], "fake");
}

#[tokio::test]
async fn a_retried_batch_calls_the_handler_again_with_the_same_row_and_index_so_a_keyed_effect_is_made_once()
 {
    let r = rig().await;
    *r.handler.fail_second.lock().unwrap() = true;
    let body = r#"{"id":"b1","events":[{"n":1},{"n":2}]}"#;
    let id = stored_for(&r, "batch", "b1", body).await;
    assert!(run_process(&r, &id, None).await.is_err());
    *r.handler.fail_second.lock().unwrap() = false;
    run_process(&r, &id, None).await.unwrap();
    let calls = r.handler.calls.lock().unwrap().clone();
    assert_eq!(
        calls,
        vec![
            (id.clone(), 0),
            (id.clone(), 1),
            (id.clone(), 0),
            (id.clone(), 1)
        ],
        "the retry runs the whole delivery again"
    );
    let effects = r.handler.effects.lock().unwrap().clone();
    assert_eq!(
        effects.into_iter().collect::<Vec<_>>(),
        vec![(id.clone(), 0), (id, 1)],
        "each effect was made once"
    );
}

#[tokio::test]
async fn a_handler_is_told_the_account_of_the_stored_event() {
    let r = rig().await;
    let id = stored_only(&r, "e9", r#"{"id":"e9","kind":"message"}"#).await;
    sqlx::query("UPDATE inbound_event SET account = 'bot-7' WHERE id = ?")
        .bind(&id)
        .execute(&r.state.pool)
        .await
        .unwrap();
    struct Spy(Mutex<Vec<String>>);
    #[async_trait]
    impl InboundHandler for Spy {
        async fn handle(&self, _: &Ctx, d: &Delivery, _: &Inbound) -> anyhow::Result<()> {
            self.0.lock().unwrap().push(d.account.clone());
            Ok(())
        }
    }
    let spy = Arc::new(Spy(Mutex::default()));
    r.state.inbound.set_handler("message", spy.clone());
    run_process(&r, &id, None).await.unwrap();
    assert_eq!(*spy.0.lock().unwrap(), vec!["bot-7".to_string()]);
}
