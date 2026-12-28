//! The inbound event route (F2b), against the fake provider and the real app.

#[path = "common/wait.rs"]
mod wait;
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use chrono::{DateTime, Utc};
use http_body_util::BodyExt;
use karb_core::{
    capability::{Capabilities, FakeInbound, SecretSet, SiteLane},
    clock::FixedClock,
    config::Config,
    module::Module,
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
use karb_server::hooks::{self, EventSink};
use sqlx::SqliteConnection;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

const PATH_SECRET: &str = "Abcdefghijklmnopqrstuv-_0123";
const TOKEN: &str = "s3cret-value";

fn at(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s).unwrap().to_utc()
}

fn t0() -> DateTime<Utc> {
    at("2026-12-22T12:00:00Z")
}

struct Rig {
    state: AppState,
    app: Router,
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
    let app = hooks::routes().with_state(state.clone());
    Rig {
        state,
        app,
        _dir: dir,
    }
}

fn post(path: &str, token: Option<&str>, body: &str) -> Request<Body> {
    let mut r = Request::post(path).header(header::CONTENT_TYPE, "application/json");
    if let Some(t) = token {
        r = r.header("x-fake-token", t);
    }
    r.body(Body::from(body.to_owned())).unwrap()
}

fn good(id: &str) -> Request<Body> {
    post(
        &format!("/hooks/fake/{PATH_SECRET}"),
        Some(TOKEN),
        &format!(r#"{{"id":"{id}","kind":"message"}}"#),
    )
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, String) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&body).into_owned())
}

async fn rows(state: &AppState) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM inbound_event")
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

fn count(state: &AppState, key: &str) -> u64 {
    state.inbound.counts().get(key).copied().unwrap_or(0)
}

#[tokio::test]
async fn a_good_event_is_accepted_and_stored_once() {
    let r = rig().await;
    let (st, body) = send(&r.app, good("e1")).await;
    assert_eq!((st, body.as_str()), (StatusCode::OK, "ok"));
    assert_eq!(rows(&r.state).await, 1);
    let stored: String = sqlx::query_scalar("SELECT body FROM inbound_event")
        .fetch_one(&r.state.pool)
        .await
        .unwrap();
    assert!(stored.contains("\"e1\""));
    assert_eq!(count(&r.state, "fake:accepted"), 1);
}

#[tokio::test]
async fn a_repeat_is_acknowledged_and_does_no_work() {
    let r = rig().await;
    send(&r.app, good("e1")).await;
    let (st, _) = send(&r.app, good("e1")).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(rows(&r.state).await, 1);
    assert_eq!(count(&r.state, "fake:duplicate"), 1);
}

#[tokio::test]
async fn an_unknown_provider_or_wrong_path_secret_is_a_plain_404_and_stores_nothing() {
    let r = rig().await;
    let wrong = post(
        "/hooks/fake/WRONGWRONGWRONGWRONGWRONG",
        Some(TOKEN),
        r#"{"id":"e1"}"#,
    );
    assert_eq!(send(&r.app, wrong).await.0, StatusCode::NOT_FOUND);
    let other = post(
        &format!("/hooks/nobody/{PATH_SECRET}"),
        Some(TOKEN),
        r#"{"id":"e1"}"#,
    );
    assert_eq!(send(&r.app, other).await.0, StatusCode::NOT_FOUND);
    assert_eq!(rows(&r.state).await, 0);
    assert_eq!(count(&r.state, "fake:bad_path"), 1);
    assert_eq!(count(&r.state, "_unknown:no_provider"), 1);
}

#[tokio::test]
async fn a_bad_missing_or_malformed_credential_is_refused() {
    let r = rig().await;
    let path = format!("/hooks/fake/{PATH_SECRET}");
    let bad = post(&path, Some("nope"), r#"{"id":"e1"}"#);
    assert_eq!(send(&r.app, bad).await.0, StatusCode::UNAUTHORIZED);
    let none = post(&path, None, r#"{"id":"e1"}"#);
    assert_eq!(send(&r.app, none).await.0, StatusCode::UNAUTHORIZED);
    let junk = post(&path, Some(TOKEN), "not json");
    assert_eq!(send(&r.app, junk).await.0, StatusCode::BAD_REQUEST);
    assert_eq!(rows(&r.state).await, 0);
}

#[tokio::test]
async fn the_replay_window_refuses_old_and_far_future_events() {
    let r = rig().await;
    let path = format!("/hooks/fake/{PATH_SECRET}");
    let with = |id: &str, ts: &str| {
        post(
            &path,
            Some(TOKEN),
            &format!(r#"{{"id":"{id}","ts":"{ts}"}}"#),
        )
    };
    assert_eq!(
        send(&r.app, with("a", "2026-12-22T11:55:01Z")).await.0,
        StatusCode::OK
    );
    assert_eq!(
        send(&r.app, with("b", "2026-12-22T11:54:59Z")).await.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        send(&r.app, with("c", "2026-12-22T12:00:59Z")).await.0,
        StatusCode::OK
    );
    assert_eq!(
        send(&r.app, with("d", "2026-12-22T12:01:30Z")).await.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(rows(&r.state).await, 2);
    assert_eq!(count(&r.state, "fake:stale"), 2);
}

#[tokio::test]
async fn too_large_a_body_is_refused_by_header_and_by_stream() {
    let r = rig().await;
    let path = format!("/hooks/fake/{PATH_SECRET}");
    let declared = Request::post(&path)
        .header(header::CONTENT_TYPE, "application/json")
        .header(
            header::CONTENT_LENGTH,
            (hooks::DEFAULT_BODY_CAP + 1).to_string(),
        )
        .header("x-fake-token", TOKEN)
        .body(Body::from(r#"{"id":"e1"}"#))
        .unwrap();
    assert_eq!(
        send(&r.app, declared).await.0,
        StatusCode::PAYLOAD_TOO_LARGE
    );
    let big = format!(
        r#"{{"id":"e2","pad":"{}"}}"#,
        "x".repeat(hooks::DEFAULT_BODY_CAP)
    );
    let streamed = post(&path, Some(TOKEN), &big);
    assert_eq!(
        send(&r.app, streamed).await.0,
        StatusCode::PAYLOAD_TOO_LARGE
    );
    assert_eq!(rows(&r.state).await, 0);
}

#[tokio::test]
async fn the_wrong_content_type_is_refused() {
    let r = rig().await;
    let req = Request::post(format!("/hooks/fake/{PATH_SECRET}"))
        .header(header::CONTENT_TYPE, "text/plain")
        .header("x-fake-token", TOKEN)
        .body(Body::from(r#"{"id":"e1"}"#))
        .unwrap();
    assert_eq!(
        send(&r.app, req).await.0,
        StatusCode::UNSUPPORTED_MEDIA_TYPE
    );
}

#[tokio::test]
async fn one_address_is_limited_to_120_a_minute_even_when_every_request_is_refused() {
    let r = rig().await;
    let path = format!("/hooks/fake/{PATH_SECRET}");
    for _ in 0..120 {
        let st = send(&r.app, post(&path, Some("nope"), r#"{"id":"x"}"#))
            .await
            .0;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
    }
    assert_eq!(
        send(&r.app, post(&path, Some("nope"), r#"{"id":"x"}"#))
            .await
            .0,
        StatusCode::TOO_MANY_REQUESTS
    );
    assert_eq!(
        send(&r.app, good("e1")).await.0,
        StatusCode::TOO_MANY_REQUESTS,
        "a good request from the same address waits too"
    );
}

#[derive(Default)]
struct Recorder {
    seen: Mutex<Vec<(String, String)>>,
    fail: Mutex<bool>,
}

#[async_trait]
impl EventSink for Recorder {
    async fn accepted(
        &self,
        tx: &mut SqliteConnection,
        id: &str,
        provider: &str,
        event_id: &str,
        _: DateTime<Utc>,
    ) -> anyhow::Result<()> {
        // The event is already visible on this transaction when the sink runs.
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM inbound_event WHERE id = ?")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
        assert_eq!(n, 1);
        self.seen
            .lock()
            .unwrap()
            .push((provider.to_owned(), event_id.to_owned()));
        if *self.fail.lock().unwrap() {
            anyhow::bail!("the sink failed");
        }
        Ok(())
    }
}

#[tokio::test]
async fn a_failing_sink_rolls_the_event_back_so_the_provider_retry_is_not_a_duplicate() {
    let r = rig().await;
    let sink = Arc::new(Recorder::default());
    r.state.inbound.set_sink(sink.clone());
    *sink.fail.lock().unwrap() = true;
    assert_eq!(
        send(&r.app, good("e1")).await.0,
        StatusCode::INTERNAL_SERVER_ERROR
    );
    assert_eq!(rows(&r.state).await, 0);
    assert_eq!(count(&r.state, "fake:store_error"), 1);
    *sink.fail.lock().unwrap() = false;
    assert_eq!(send(&r.app, good("e1")).await.0, StatusCode::OK);
    assert_eq!(rows(&r.state).await, 1);
    assert_eq!(count(&r.state, "fake:accepted"), 1);
    // The sink ran for the failed attempt and the good one, and not for a duplicate.
    send(&r.app, good("e1")).await;
    assert_eq!(sink.seen.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn the_handshake_answers_a_challenge_only_for_the_right_token_and_path() {
    let r = rig().await;
    let get = |path: &str, q: &str| {
        Request::get(format!("{path}?{q}"))
            .body(Body::empty())
            .unwrap()
    };
    let path = format!("/hooks/fake/{PATH_SECRET}");
    let (st, body) = send(&r.app, get(&path, &format!("token={TOKEN}&challenge=4242"))).await;
    assert_eq!((st, body.as_str()), (StatusCode::OK, "4242"));
    assert_eq!(
        send(&r.app, get(&path, "token=nope&challenge=4242"))
            .await
            .0,
        StatusCode::NOT_FOUND
    );
    let wrong_path = "/hooks/fake/WRONGWRONGWRONGWRONGWRONG";
    assert_eq!(
        send(
            &r.app,
            get(wrong_path, &format!("token={TOKEN}&challenge=1"))
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn registration_refuses_the_wrong_lane_a_short_path_secret_and_bad_caps() {
    let r = rig().await;
    let inbound = &r.state.inbound;
    let secrets = || SecretSet::new(vec![TOKEN.as_bytes().to_vec()]);
    let path = || SecretSet::new(vec![PATH_SECRET.as_bytes().to_vec()]);
    let provider = || Arc::new(FakeInbound::default());
    inbound.set_lane(SiteLane::Iran);
    assert!(
        inbound
            .register(provider(), path(), secrets(), 1024)
            .is_err(),
        "a foreign provider on an Iranian site"
    );
    inbound.set_lane(SiteLane::Foreign);
    let short = SecretSet::new(vec![b"short".to_vec()]);
    assert!(
        inbound
            .register(provider(), short, secrets(), 1024)
            .is_err()
    );
    let unsafe_chars = SecretSet::new(vec![b"has spaces and slashes/ in it......".to_vec()]);
    assert!(
        inbound
            .register(provider(), unsafe_chars, secrets(), 1024)
            .is_err()
    );
    assert!(
        inbound
            .register(provider(), path(), SecretSet::default(), 1024)
            .is_err()
    );
    assert!(inbound.register(provider(), path(), secrets(), 0).is_err());
    assert!(
        inbound
            .register(provider(), path(), secrets(), hooks::MAX_BODY_CAP + 1)
            .is_err()
    );
    assert!(
        inbound
            .register(provider(), path(), secrets(), hooks::MAX_BODY_CAP)
            .is_ok()
    );
}

#[tokio::test]
async fn an_iranian_site_answers_404_for_every_foreign_provider() {
    let r = rig().await;
    // A site that is not in the foreign lane enabled none: the route does not exist for it.
    let fresh = hooks::Inbound::new();
    let state = AppState {
        inbound: Arc::new(fresh),
        ..r.state.clone()
    };
    let app = hooks::routes().with_state(state.clone());
    assert_eq!(send(&app, good("e1")).await.0, StatusCode::NOT_FOUND);
    assert_eq!(rows(&state).await, 0);
}

#[tokio::test]
async fn an_event_id_over_the_limit_is_refused_and_stores_nothing() {
    let r = rig().await;
    let (st, _) = send(&r.app, good(&"e".repeat(300))).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(rows(&r.state).await, 0);
    assert_eq!(count(&r.state, "fake:malformed"), 1);
}

#[tokio::test]
async fn a_body_that_is_not_utf8_is_refused_and_stores_nothing() {
    let r = rig().await;
    let mut req = Request::post(format!("/hooks/fake/{PATH_SECRET}"))
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-fake-token", TOKEN)
        .body(Body::from(vec![0xff, 0xfe, 0x7b]))
        .unwrap();
    req.headers_mut().remove(header::CONTENT_LENGTH);
    let (st, _) = send(&r.app, req).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(rows(&r.state).await, 0);
}

/// The wait is true: a second earlier the answer is still no, then it is yes.
#[tokio::test]
async fn a_full_hook_limit_tells_the_true_wait() {
    let r = rig().await;
    let path = format!("/hooks/fake/{PATH_SECRET}");
    let at = |ms: i64| {
        let clock = Arc::new(FixedClock(t0() + chrono::Duration::milliseconds(ms)));
        hooks::routes().with_state(AppState {
            clock,
            ..r.state.clone()
        })
    };
    let call = async |ms: i64| {
        let req = post(&path, Some("nope"), r#"{"id":"x"}"#);
        at(ms).oneshot(req).await.unwrap()
    };
    for _ in 0..120 {
        assert_eq!(call(0).await.status(), StatusCode::UNAUTHORIZED);
    }
    let res = call(20_500).await;
    let wait = wait::told(res.status(), res.headers());
    assert_eq!(wait, 40, "39.5 s are left, told in whole seconds");
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body["code"], "rate_limited");
    let early = call(20_500 + (wait - 1) * 1000).await;
    assert_eq!(wait::told(early.status(), early.headers()), 1);
    let then = call(20_500 + wait * 1000).await;
    assert_eq!(then.status(), StatusCode::UNAUTHORIZED);
}
