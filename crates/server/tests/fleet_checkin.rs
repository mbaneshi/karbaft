//! The control room's check-in endpoint for the agent's outbound mode (O3):
//! a fake agent built on `karb_fleet_proto` against the real app.

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode, header},
};
use chrono::{DateTime, Utc};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::Capabilities,
    clock::FixedClock,
    config::{Config, ControlRoomConfig},
    module::Module,
};
use karb_fleet_proto::{
    CHECKIN_PATH, CheckIn, CheckInReply, MAX_CHECKIN_BODY, PROTOCOL, PublicKey, SigningKey,
    StatusReport, new_nonce, verify_command,
};
use karb_module_fleet::{Outbound, QUEUE_CAP, RATE_PER_MINUTE, SqliteFleetStore};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
use ring::rand::SystemRandom;
use ring::signature::Ed25519KeyPair;
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

const HOST: &str = "ger";

/// The site's own list: with the room's parts where the config has one.
fn modules(config: &Config, outbound: Arc<Outbound>) -> Vec<Box<dyn Module>> {
    let mut m: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    m.extend(match config.control_room {
        Some(_) => karb_server::app::modules_checked_in_by(config, outbound),
        None => karb_server::app::modules(config),
    });
    m
}

fn pkcs8() -> Vec<u8> {
    Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
        .unwrap()
        .as_ref()
        .to_vec()
}

fn key() -> SigningKey {
    SigningKey::from_pkcs8(&pkcs8()).unwrap()
}

fn at(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s).unwrap().to_utc()
}

struct Rig {
    /// The queue of the built site.
    outbound: Arc<Outbound>,
    app: Router,
    state: AppState,
    /// The control room's own key (its public half verifies commands).
    cr_pub: PublicKey,
    /// The registered host's key.
    host_key: SigningKey,
    _dir: tempfile::TempDir,
}

/// A control room whose registered outbound host is `ger`.
async fn rig() -> Rig {
    rig_with(vec![]).await
}

/// The same, with `polled` as the control room's polled hosts.
async fn rig_with(polled: Vec<karb_core::config::FleetHost>) -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let cr_doc = pkcs8();
    let key_file = dir.path().join("fleet.key");
    std::fs::write(&key_file, &cr_doc).unwrap();
    let cr_pub = SigningKey::from_pkcs8(&cr_doc).unwrap().public_key();
    let config = Config {
        control_room: Some(ControlRoomConfig {
            signing_key_file: key_file,
            poll_secs: 300,
            stale_after_secs: 900,
            hosts: polled,
        }),
        ..Config::minimal(dir.path())
    };
    let outbound = Outbound::new();
    let built = modules(&config, outbound.clone());
    let (app, state) = build_app_with(config.clone(), built, Capabilities::default())
        .await
        .unwrap();
    create_user(&state.pool, "owner", pw(), "admin")
        .await
        .unwrap();
    let host_key = key();
    register(&state, &[(HOST, &host_key)]).await;
    Rig {
        outbound,
        app,
        state,
        cr_pub,
        host_key,
        _dir: dir,
    }
}

/// Replaces the registered outbound hosts (an empty list revokes them all).
async fn register(state: &AppState, hosts: &[(&str, &SigningKey)]) {
    let list: Vec<Value> = hosts
        .iter()
        .map(|(id, k)| json!({"id": id, "public_key": k.public_key().to_base64()}))
        .collect();
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('control_room', ?1, 1, NULL, '2026-12-22T00:00:00.000Z')
           ON CONFLICT("group") DO UPDATE SET value = excluded.value, version = version + 1"#,
    )
    .bind(json!({"outbound_hosts": list}).to_string())
    .execute(&state.pool)
    .await
    .unwrap();
}

/// The state with its clock frozen at `t`.
fn at_time(state: &AppState, t: &str) -> AppState {
    AppState {
        clock: Arc::new(FixedClock(at(t))),
        ..state.clone()
    }
}

/// The modules' addresses alone, at `state`'s time.
fn checkin_router(state: &AppState) -> Router {
    karb_server::addresses::mount(state, Router::new())
        .unwrap()
        .with_state(state.clone())
}

fn report(host: &str) -> StatusReport {
    serde_json::from_value(json!({
        "protocol": PROTOCOL,
        "agent_version": "0.0.0-test",
        "host_id": host,
        "generated_at": "2026-12-22T10:00:00Z",
        "disk_free_bytes": 19_000_000_000u64,
        "sites": [{"site": "alpha", "domain": "alpha.example", "unit": "active",
                   "version": "0.18.10", "ready": true, "newest_backup_at": null}],
        "offsite": null
    }))
    .unwrap()
}

fn checkin(host: &str, now: i64) -> CheckIn {
    CheckIn {
        protocol: PROTOCOL.into(),
        agent_version: "0.0.0-test".into(),
        host_id: host.into(),
        clock_unix: now,
        status: report(host),
        results: vec![],
    }
}

fn request(k: &SigningKey, body: Vec<u8>, ts: i64, nonce: &str) -> Request<Body> {
    let mut h = HeaderMap::new();
    k.sign_checkin(&body, ts, nonce).apply(&mut h);
    let mut b = Request::post(CHECKIN_PATH);
    for (name, v) in &h {
        b = b.header(name, v);
    }
    b.header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body))
        .unwrap()
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, HeaderMap, Vec<u8>) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = res.into_body().collect().await.unwrap().to_bytes().to_vec();
    (status, headers, bytes)
}

/// The owner's password, made at run time (no literal secret in the tests).
fn pw() -> &'static str {
    static PW: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PW.get_or_init(new_nonce)
}

const T0: &str = "2026-12-22T10:00:00Z";

fn t0() -> i64 {
    at(T0).timestamp()
}

fn good(k: &SigningKey) -> Request<Body> {
    request(
        k,
        serde_json::to_vec(&checkin(HOST, t0())).unwrap(),
        t0(),
        &new_nonce(),
    )
}

#[tokio::test]
async fn a_valid_checkin_stores_the_status_and_answers() {
    let rig = rig().await;
    let state = at_time(&rig.state, T0);
    let app = checkin_router(&state);
    let (status, _, body) = send(&app, good(&rig.host_key)).await;
    assert_eq!(status, StatusCode::OK);
    let reply: CheckInReply = serde_json::from_slice(&body).unwrap();
    assert_eq!(reply.server_time, t0());
    assert!(reply.commands.is_empty());
    let rows = SqliteFleetStore::new(state.pool.clone())
        .latest()
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    let r = &rows[0];
    assert_eq!(r.host_id, HOST);
    assert!(r.ok && r.error.is_none());
    assert_eq!(r.received_at, "2026-12-22T10:00:00.000Z");
    assert_eq!(r.last_ok_at.as_deref(), Some("2026-12-22T10:00:00.000Z"));
    assert_eq!(r.report.as_ref().unwrap().sites[0].site, "alpha");
}

#[tokio::test]
#[allow(clippy::vec_init_then_push)] // the cases read better one by one
async fn every_refusal_is_the_same_bare_401() {
    let rig = rig().await;
    let state = at_time(&rig.state, T0);
    let app = checkin_router(&state);
    let k = &rig.host_key;
    let ok_body = || serde_json::to_vec(&checkin(HOST, t0())).unwrap();

    let mut cases: Vec<(&str, Request<Body>)> = vec![];
    // unknown key: a host that was never registered
    cases.push((
        "unknown key",
        request(&key(), ok_body(), t0(), &new_nonce()),
    ));
    // the body names another host than the key is registered for
    cases.push((
        "wrong host id",
        request(
            k,
            serde_json::to_vec(&checkin("other", t0())).unwrap(),
            t0(),
            &new_nonce(),
        ),
    ));
    // stale and future timestamps
    cases.push(("stale", request(k, ok_body(), t0() - 61, &new_nonce())));
    cases.push(("future", request(k, ok_body(), t0() + 61, &new_nonce())));
    // too big a body (validly signed)
    cases.push((
        "oversize",
        request(k, vec![b' '; MAX_CHECKIN_BODY + 1], t0(), &new_nonce()),
    ));
    // signed garbage, and valid JSON of the wrong shape
    cases.push((
        "bad json",
        request(k, b"{nope".to_vec(), t0(), &new_nonce()),
    ));
    cases.push((
        "wrong shape",
        request(k, b"{\"a\":1}".to_vec(), t0(), &new_nonce()),
    ));
    // another protocol
    let mut other = checkin(HOST, t0());
    other.protocol = "v0".into();
    cases.push((
        "protocol",
        request(k, serde_json::to_vec(&other).unwrap(), t0(), &new_nonce()),
    ));
    // body changed after signing
    let mut tampered = good(k);
    *tampered.body_mut() = Body::from(format!("{} ", String::from_utf8(ok_body()).unwrap()));
    cases.push(("tampered", tampered));
    // no signed headers at all
    cases.push((
        "no headers",
        Request::post("/v1/fleet/checkin")
            .body(Body::from(ok_body()))
            .unwrap(),
    ));

    let mut seen: Vec<(StatusCode, Vec<String>, Vec<u8>)> = vec![];
    for (name, req) in cases {
        let (status, headers, body) = send(&app, req).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{name}");
        assert!(body.is_empty(), "{name}: a refusal has no body");
        let mut names: Vec<String> = headers.keys().map(|h| h.to_string()).collect();
        names.sort();
        seen.push((status, names, body));
    }
    assert!(
        seen.windows(2).all(|w| w[0] == w[1]),
        "every refusal must look the same: {seen:?}"
    );
    // nothing was stored for any of them
    assert!(
        SqliteFleetStore::new(state.pool.clone())
            .latest()
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn a_replayed_nonce_is_refused_the_same_way() {
    let rig = rig().await;
    let state = at_time(&rig.state, T0);
    let app = checkin_router(&state);
    let body = serde_json::to_vec(&checkin(HOST, t0())).unwrap();
    let nonce = new_nonce();
    let (first, ..) = send(&app, request(&rig.host_key, body.clone(), t0(), &nonce)).await;
    assert_eq!(first, StatusCode::OK);
    let (again, _, bytes) = send(&app, request(&rig.host_key, body, t0(), &nonce)).await;
    assert_eq!(again, StatusCode::UNAUTHORIZED);
    assert!(bytes.is_empty());
}

#[tokio::test]
async fn a_revoked_key_is_refused_and_a_new_one_is_accepted() {
    let rig = rig().await;
    let state = at_time(&rig.state, T0);
    let app = checkin_router(&state);
    assert_eq!(send(&app, good(&rig.host_key)).await.0, StatusCode::OK);
    register(&state, &[]).await;
    assert_eq!(
        send(&app, good(&rig.host_key)).await.0,
        StatusCode::UNAUTHORIZED
    );
    let fresh = key();
    register(&state, &[(HOST, &fresh)]).await;
    assert_eq!(send(&app, good(&fresh)).await.0, StatusCode::OK);
    // the old key stays dead
    assert_eq!(
        send(&app, good(&rig.host_key)).await.0,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn queued_read_commands_come_back_signed_and_only_once() {
    let rig = rig().await;
    let state = at_time(&rig.state, T0);
    let (app, ob) = (checkin_router(&state), &rig.outbound);
    assert!(ob.enqueue(HOST, "status", "{}"));
    assert!(ob.enqueue(HOST, "ping", "{}"));
    // not a read, not JSON, not queued
    assert!(!ob.enqueue(HOST, "provision", "{}"));
    assert!(!ob.enqueue(HOST, "suspend", "{}"));
    assert!(!ob.enqueue(HOST, "status", "not json"));

    let (status, _, body) = send(&app, good(&rig.host_key)).await;
    assert_eq!(status, StatusCode::OK);
    let reply: CheckInReply = serde_json::from_slice(&body).unwrap();
    reply.validate().unwrap();
    assert_eq!(reply.commands.len(), 2);
    let keys = [rig.cr_pub];
    let verbs: Vec<&str> = reply
        .commands
        .iter()
        .map(|sc| {
            let c = verify_command(&keys, sc, HOST, t0()).expect("commands verify for this host");
            assert_eq!(c.expires_at - c.issued_at, 300);
            assert_eq!(c.issued_at, t0());
            c.verb.as_str()
        })
        .collect();
    assert_eq!(verbs, ["status", "ping"]);
    // a command for this host does not verify for another one
    assert!(verify_command(&keys, &reply.commands[0], "arvan-box", t0()).is_err());
    // handed out once: the next check-in has none
    let (_, _, body) = send(&app, good(&rig.host_key)).await;
    let again: CheckInReply = serde_json::from_slice(&body).unwrap();
    assert!(again.commands.is_empty());
}

#[tokio::test]
async fn the_queue_is_bounded() {
    let ob = Outbound::new();
    for _ in 0..QUEUE_CAP {
        assert!(ob.enqueue(HOST, "ping", "{}"));
    }
    assert!(!ob.enqueue(HOST, "ping", "{}"));
    assert!(
        ob.enqueue("other-host", "ping", "{}"),
        "one host's queue is not another's"
    );
}

#[tokio::test]
async fn each_key_has_a_per_minute_budget() {
    let rig = rig().await;
    let state = at_time(&rig.state, T0);
    let app = checkin_router(&state);
    for i in 0..RATE_PER_MINUTE {
        assert_eq!(
            send(&app, good(&rig.host_key)).await.0,
            StatusCode::OK,
            "check-in {i}"
        );
    }
    assert_eq!(
        send(&app, good(&rig.host_key)).await.0,
        StatusCode::UNAUTHORIZED
    );
    // another registered host is not affected
    let other = key();
    register(&state, &[(HOST, &rig.host_key), ("arvan-box", &other)]).await;
    let req = request(
        &other,
        serde_json::to_vec(&checkin("arvan-box", t0())).unwrap(),
        t0(),
        &new_nonce(),
    );
    assert_eq!(send(&app, req).await.0, StatusCode::OK);
}

#[tokio::test]
async fn a_site_that_is_not_the_control_room_has_no_such_route() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _state) = build_app_with(
        Config::minimal(dir.path()),
        modules(&Config::minimal(dir.path()), Outbound::new()),
        Capabilities::default(),
    )
    .await
    .unwrap();
    let (status, _, body) = send(&app, good(&key())).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // No address at all, as for any path the site does not have.
    assert!(body.is_empty());
}

async fn login(app: &Router) -> String {
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": "owner", "password": pw()}).to_string(),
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

async fn host_row(app: &Router, cookie: &str) -> Value {
    let res = app
        .clone()
        .oneshot(
            Request::get("/v1/fleet/status")
                .header(header::COOKIE, cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    body["hosts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|h| h["host_id"] == HOST)
        .cloned()
        .unwrap_or_else(|| panic!("no {HOST} in {body}"))
}

#[tokio::test]
async fn the_dashboard_shows_last_seen_and_goes_silent_after_fifteen_minutes() {
    let rig = rig().await;
    // one full app (the real router, so the check-in goes through `/v1` and
    // its same-origin guard like a real agent's request)
    let first = at_time(&rig.state, T0);
    let api = karb_server::addresses::mount(&first, karb_server::api::api_router())
        .unwrap()
        .with_state(first.clone());
    let (status, ..) = send(&api, good(&rig.host_key)).await;
    assert_eq!(status, StatusCode::OK);

    let cookie = login(&api).await;
    let row = host_row(&api, &cookie).await;
    assert_eq!(row["transport"], "outbound");
    assert_eq!(row["ok"], true);
    assert_eq!(row["last_seen"], "2026-12-22T10:00:00.000Z");
    assert_eq!(row["silent"], false);
    assert_eq!(row["report"]["sites"][0]["site"], "alpha");

    // the same stored row, read at different times
    for (when, silent) in [
        ("2026-12-22T10:14:59Z", false),
        ("2026-12-22T10:15:00Z", false),
        ("2026-12-22T10:15:01Z", true),
        ("2026-12-22T11:00:00Z", true),
    ] {
        let then = at_time(&rig.state, when);
        let later = karb_server::addresses::mount(&then, karb_server::api::api_router())
            .unwrap()
            .with_state(then.clone());
        let row = host_row(&later, &cookie).await;
        assert_eq!(row["silent"], silent, "at {when}");
        assert_eq!(row["last_seen"], "2026-12-22T10:00:00.000Z");
    }
    // a fresh check-in clears it
    let t = at("2026-12-22T11:00:00Z").timestamp();
    let fresh = at_time(&rig.state, "2026-12-22T11:00:00Z");
    let api = karb_server::addresses::mount(&fresh, karb_server::api::api_router())
        .unwrap()
        .with_state(fresh.clone());
    let req = request(
        &rig.host_key,
        serde_json::to_vec(&checkin(HOST, t)).unwrap(),
        t,
        &new_nonce(),
    );
    assert_eq!(send(&api, req).await.0, StatusCode::OK);
    let row = host_row(&api, &cookie).await;
    assert_eq!(row["silent"], false);
    assert_eq!(row["last_seen"], "2026-12-22T11:00:00.000Z");
}

#[tokio::test]
async fn a_registered_host_never_seen_is_listed_and_not_silent() {
    let rig = rig().await;
    let then = at_time(&rig.state, T0);
    let api = karb_server::addresses::mount(&then, karb_server::api::api_router())
        .unwrap()
        .with_state(then.clone());
    let cookie = login(&api).await;
    let row = host_row(&api, &cookie).await;
    assert_eq!(row["transport"], "outbound");
    assert_eq!(row["last_seen"], Value::Null);
    assert_eq!(row["silent"], false);
    assert_eq!(row["report"], Value::Null);
}

#[tokio::test]
async fn the_registration_is_validated() {
    use karb_core::settings::SettingsGroup;
    use karb_server::fleet::{ControlRoomSettings, OutboundHost};
    let k = key().public_key().to_base64();
    let host = |id: &str, public_key: &str| OutboundHost {
        id: id.into(),
        public_key: public_key.into(),
    };
    let ok = |hosts: Vec<OutboundHost>| {
        ControlRoomSettings {
            provision_zone: None,
            outbound_hosts: hosts,
        }
        .check()
        .is_ok()
    };
    assert!(ok(vec![]));
    assert!(ok(vec![host("ger", &k)]));
    assert!(!ok(vec![host("Ger", &k)]));
    assert!(!ok(vec![host("control-room", &k)]), "reserved id");
    assert!(!ok(vec![host("ger", "not-a-key")]));
    assert!(
        !ok(vec![host("ger", &k), host("ger", &k)]),
        "ids are unique"
    );
}

#[tokio::test]
async fn extreme_timestamps_are_refused_without_a_panic() {
    let rig = rig().await;
    let state = at_time(&rig.state, T0);
    let app = checkin_router(&state);
    for ts in [i64::MIN, i64::MAX, i64::MIN + 1, 0, -1] {
        let req = request(
            &rig.host_key,
            serde_json::to_vec(&checkin(HOST, t0())).unwrap(),
            ts,
            &new_nonce(),
        );
        let (status, _, body) = send(&app, req).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "timestamp {ts}");
        assert!(body.is_empty());
    }
}

#[tokio::test]
async fn an_outbound_id_that_is_also_a_polled_host_is_refused() {
    let polled = karb_core::config::FleetHost {
        id: HOST.to_string(),
        base_url: "http://10.77.0.2:7700/".parse().unwrap(),
        transport: "http".to_string(),
    };
    let rig = rig_with(vec![polled]).await;
    let state = at_time(&rig.state, T0);
    let app = checkin_router(&state);
    let (status, _, body) = send(&app, good(&rig.host_key)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body.is_empty());
}

/// An answer as a machine sees it: status, every header that does not differ
/// from one request to the next, and the bytes.
async fn answer(app: &Router, req: Request<Body>) -> (StatusCode, Vec<String>, Vec<u8>) {
    let (status, headers, bytes) = send(app, req).await;
    let mut lines: Vec<String> = headers
        .iter()
        .filter(|(name, _)| !["date", "x-request-id"].contains(&name.as_str()))
        .map(|(name, value)| format!("{name}: {}", value.to_str().unwrap()))
        .collect();
    lines.sort();
    (status, lines, bytes)
}

fn now_checkin(k: &SigningKey, ts: i64, nonce: &str) -> Request<Body> {
    let body = serde_json::to_vec(&checkin(HOST, ts)).unwrap();
    request(k, body, ts, nonce)
}

/// Pinned before the address leaves the server: on the whole app, with its
/// layers, a machine with no key, a wrong one, an old one or too many
/// check-ins gets one and the same answer.
#[tokio::test]
async fn on_the_whole_app_every_refused_machine_gets_one_answer() {
    let rig = rig().await;
    let (app, k) = (&rig.app, &rig.host_key);
    let now = || Utc::now().timestamp();

    let nonce = new_nonce();
    let ts = now();
    assert_eq!(
        send(app, now_checkin(k, ts, &nonce)).await.0,
        StatusCode::OK
    );
    let mut refused = vec![("replay", answer(app, now_checkin(k, ts, &nonce)).await)];

    let none = Request::post(CHECKIN_PATH).body(Body::empty()).unwrap();
    refused.push(("no key at all", answer(app, none).await));
    let other = key();
    let req = now_checkin(&other, now(), &new_nonce());
    refused.push(("an unregistered key", answer(app, req).await));
    // The registered key's id on another key's signature.
    let mut forged = now_checkin(&other, now(), &new_nonce());
    let id = now_checkin(k, now(), &new_nonce());
    for (name, value) in id.headers() {
        if name.as_str() == "x-karb-key-id" {
            forged.headers_mut().insert(name.clone(), value.clone());
        }
    }
    refused.push(("a wrong signature", answer(app, forged).await));
    let req = now_checkin(k, now() - 3600, &new_nonce());
    refused.push(("a stale time", answer(app, req).await));

    // Two minutes' budgets and one more: at least one is over, wherever the
    // minute turns.
    let mut over = None;
    for _ in 0..=2 * RATE_PER_MINUTE {
        let got = answer(app, now_checkin(k, now(), &new_nonce())).await;
        if got.0 != StatusCode::OK {
            over = Some(got);
            break;
        }
    }
    refused.push(("too often", over.expect("never refused")));

    register(&rig.state, &[(HOST, &other)]).await;
    let req = now_checkin(k, now(), &new_nonce());
    refused.push(("an old key", answer(app, req).await));
    register(&rig.state, &[]).await;
    let req = now_checkin(k, now(), &new_nonce());
    refused.push(("no host registered", answer(app, req).await));

    let (_, first) = &refused[0];
    assert_eq!(first.0, StatusCode::UNAUTHORIZED);
    assert!(first.2.is_empty());
    assert_eq!(first.1, ["content-length: 0"]);
    for (why, got) in &refused {
        assert_eq!(got, first, "{why}");
    }
}

/// A check-in that cannot be stored is a bare 503.
#[tokio::test]
async fn a_checkin_that_cannot_be_stored_is_a_bare_503() {
    let rig = rig().await;
    sqlx::query("DROP TABLE fleet_host_report")
        .execute(&rig.state.pool)
        .await
        .unwrap();
    let req = now_checkin(&rig.host_key, Utc::now().timestamp(), &new_nonce());
    let (status, _, body) = send(&rig.app, req).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(body.is_empty());
}
