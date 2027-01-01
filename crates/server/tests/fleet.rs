//! The control room's fleet poller (#190): signed GETs to each host agent,
//! results stored per host, `GET /v1/fleet/status` for the dashboard.

use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::Capabilities,
    config::{Config, ControlRoomConfig, FleetHost},
    module::Module,
};
use karb_fleet_proto::{SigningKey, StatusReport};
use karb_module_fleet::FleetStore;
use karb_server::app::{AppState, build_app_with};
use karb_server::fleet::ReportStore;
use karb_server::fleet::{HttpTransport, Transport, TransportError, poll_once};
use karb_site::SiteModule;
use ring::rand::SystemRandom;
use ring::signature::Ed25519KeyPair;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

const T1: &str = "2026-12-11T10:00:00.000Z";
const T2: &str = "2026-12-11T10:05:00.000Z";

fn report(host: &str, sites: &[&str]) -> StatusReport {
    serde_json::from_value(json!({
        "protocol": "v1",
        "agent_version": "0.0.0-test",
        "host_id": host,
        "generated_at": T1,
        "disk_free_bytes": 1000,
        "sites": sites.iter().map(|s| json!({
            "site": s, "domain": format!("{s}.example"), "unit": "active",
            "version": "0.12.0", "ready": true, "newest_backup_at": null
        })).collect::<Vec<_>>(),
        "offsite": null
    }))
    .unwrap()
}

fn host(id: &str) -> FleetHost {
    FleetHost {
        id: id.to_owned(),
        base_url: url::Url::parse(&format!("http://{id}.tunnel:7700/")).unwrap(),
        transport: "http".to_owned(),
    }
}

type Answer = Result<Vec<u8>, TransportError>;

/// Answers per host id; records the paths it was asked for.
#[derive(Default)]
struct FakeTransport {
    answers: Mutex<HashMap<String, Answer>>,
    asked: Mutex<Vec<(String, String)>>,
}

impl FakeTransport {
    fn set(&self, host: &str, a: Answer) {
        self.answers.lock().unwrap().insert(host.to_owned(), a);
    }
}

#[async_trait]
impl Transport for FakeTransport {
    async fn resolve(&self, _: &str) -> Option<Vec<std::net::IpAddr>> {
        None
    }

    async fn https_answers(&self, _: &str, _: std::net::Ipv4Addr) -> bool {
        false
    }

    async fn get(&self, host: &FleetHost, path: &str) -> Result<Vec<u8>, TransportError> {
        self.asked
            .lock()
            .unwrap()
            .push((host.id.clone(), path.to_owned()));
        self.answers
            .lock()
            .unwrap()
            .get(&host.id)
            .cloned()
            .unwrap_or_else(|| Err(TransportError::Unreachable("no answer".into())))
    }

    async fn post(&self, _: &FleetHost, _: &str, _: &[u8]) -> Result<Vec<u8>, TransportError> {
        Err(TransportError::Unreachable("the poller never posts".into()))
    }
}

/// The server's own way of keeping reports, on a site with the module on.
async fn store() -> (ReportStore, tempfile::TempDir) {
    let (_app, state, dir) = app_with_admin().await;
    (keeper(&state).await, dir)
}

async fn keeper(state: &AppState) -> ReportStore {
    ReportStore::new(state.pool.clone(), state.commands.clone())
}

async fn switch_fleet(state: &AppState, enabled: bool) {
    let program = karb_core::auth::Actor::job(&["modules:write"]);
    let input = json!({"module": "fleet", "enabled": enabled});
    let ctx = karb_core::ctx::Ctx::system(program);
    let run = state.commands.run(&ctx, "modules.set_enabled", input);
    run.await.unwrap();
}

fn ok_json(host: &str, sites: &[&str]) -> Answer {
    Ok(serde_json::to_vec(&report(host, sites)).unwrap())
}

#[tokio::test]
async fn poll_records_ok() {
    let (store, _d) = store().await;
    let t = FakeTransport::default();
    t.set("h1", ok_json("h1", &["alpha", "beta"]));
    t.set("h2", ok_json("h2", &["gamma"]));
    poll_once(&t, &store, &[host("h1"), host("h2")], T1).await;

    let asked = t.asked.lock().unwrap().clone();
    assert_eq!(
        asked,
        [
            ("h1".into(), "/v1/status".into()),
            ("h2".into(), "/v1/status".into())
        ]
    );
    let rows = store.latest().await.unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|r| r.ok && r.error.is_none()));
    assert_eq!(rows[0].host_id, "h1");
    assert_eq!(rows[0].received_at, T1);
    assert_eq!(rows[0].last_ok_at.as_deref(), Some(T1));
    assert_eq!(rows[0].report.as_ref().unwrap().sites.len(), 2);
    assert_eq!(rows[1].report.as_ref().unwrap().sites.len(), 1);
}

#[tokio::test]
async fn unreachable_host_records_error_keeps_last_ok() {
    let (store, _d) = store().await;
    let t = FakeTransport::default();
    t.set("h1", ok_json("h1", &["alpha"]));
    t.set("h2", ok_json("h2", &["gamma"]));
    poll_once(&t, &store, &[host("h1"), host("h2")], T1).await;

    // h1 goes away; h2 keeps answering. One failure never stops the rest.
    t.set(
        "h1",
        Err(TransportError::Unreachable("connection refused".into())),
    );
    poll_once(&t, &store, &[host("h1"), host("h2")], T2).await;

    let rows = store.latest().await.unwrap();
    let h1 = &rows[0];
    assert!(!h1.ok);
    assert_eq!(h1.error.as_deref(), Some("unreachable"));
    assert_eq!(h1.received_at, T2);
    assert_eq!(h1.last_ok_at.as_deref(), Some(T1));
    assert_eq!(h1.report.as_ref().unwrap().sites[0].site, "alpha");
    let h2 = &rows[1];
    assert!(h2.ok);
    assert_eq!(h2.received_at, T2);
}

#[tokio::test]
async fn skewed_agent_is_host_error() {
    let (store, _d) = store().await;
    let t = FakeTransport::default();
    t.set("h1", ok_json("h1", &["alpha", "beta"]));
    poll_once(&t, &store, &[host("h1")], T1).await;

    // A clock-skewed agent refuses the signature: 401.
    t.set("h1", Err(TransportError::Auth));
    poll_once(&t, &store, &[host("h1")], T2).await;
    let rows = store.latest().await.unwrap();
    assert_eq!(rows[0].error.as_deref(), Some("auth"));
    assert!(!rows[0].ok);
    let sites: Vec<_> = rows[0]
        .report
        .as_ref()
        .unwrap()
        .sites
        .iter()
        .map(|s| s.site.as_str())
        .collect();
    assert_eq!(
        sites,
        ["alpha", "beta"],
        "the last good sites are untouched"
    );
}

#[tokio::test]
async fn other_errors_store_their_kind_only() {
    let (store, _d) = store().await;
    let t = FakeTransport::default();
    let hosts = [host("h1"), host("h2"), host("h3")];
    t.set("h1", Err(TransportError::Status(503)));
    t.set("h2", Ok(b"<html>secret body</html>".to_vec()));
    t.set("h3", Err(TransportError::Decode("bad".into())));
    poll_once(&t, &store, &hosts, T1).await;
    let rows = store.latest().await.unwrap();
    let errs: Vec<_> = rows.iter().map(|r| r.error.clone().unwrap()).collect();
    assert_eq!(errs, ["http 503", "decode", "decode"]);
}

const HEAD: &str = "data_dir = \"/d\"\nbind = \"127.0.0.1:1\"\nbase_url = \"http://x/\"\n";

fn load(extra: &str) -> anyhow::Result<Config> {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("site.toml");
    std::fs::write(&p, format!("{HEAD}{extra}")).unwrap();
    Config::load_with_credentials(&p, None)
}

#[test]
fn config_refuses_unknown_transport() {
    let e = load(
        "[control_room]\nsigning_key_file = \"/k/fleet.key\"\n\
         [[control_room.hosts]]\nid = \"host-a\"\nbase_url = \"http://10.0.0.2:7700/\"\n\
         [[control_room.hosts]]\nid = \"host-b\"\nbase_url = \"http://10.0.0.3:7700/\"\ntransport = \"wireguard-magic\"\n",
    )
    .unwrap_err();
    let shown = format!("{e:#}");
    assert!(shown.contains("host-b"), "{shown}");
    assert!(!shown.contains("wireguard-magic"), "{shown}");
}

#[test]
fn config_control_room_defaults_and_limits() {
    let c = load(
        "[control_room]\nsigning_key_file = \"/k/fleet.key\"\n\
         [[control_room.hosts]]\nid = \"host-a\"\nbase_url = \"http://10.0.0.2:7700/\"\n",
    )
    .unwrap();
    let cr = c.control_room.unwrap();
    assert_eq!(cr.poll_secs, 300);
    assert_eq!(cr.stale_after_secs, 900);
    assert_eq!(cr.hosts[0].transport, "http");
    assert_eq!(cr.signing_key_file, Path::new("/k/fleet.key"));

    let spaced = load(
        "[control_room]\nsigning_key_file = \"/k/fleet.key\"\n\
         [[control_room.hosts]]\nid = \"host a\"\nbase_url = \"http://10.0.0.2:7700/\"\n",
    )
    .unwrap_err();
    assert!(format!("{spaced:#}").contains("no spaces"), "{spaced:#}");

    let e =
        load("[control_room]\nsigning_key_file = \"/k/fleet.key\"\npoll_secs = 29\n").unwrap_err();
    assert!(format!("{e:#}").contains("poll_secs"), "{e:#}");
}

#[test]
fn config_refuses_stale_after_below_poll_secs() {
    let e = load(
        "[control_room]\nsigning_key_file = \"/k/fleet.key\"\npoll_secs = 600\nstale_after_secs = 300\n",
    )
    .unwrap_err();
    assert!(format!("{e:#}").contains("stale_after_secs"), "{e:#}");
    load("[control_room]\nsigning_key_file = \"/k/fleet.key\"\npoll_secs = 600\nstale_after_secs = 600\n")
        .unwrap();
}

#[test]
fn config_refuses_base_url_with_a_path() {
    for u in [
        "http://10.0.0.2:7700/agent",
        "http://10.0.0.2:7700/agent/",
        "http://10.0.0.2:7700/?x=1",
    ] {
        let e = load(&format!(
            "[control_room]\nsigning_key_file = \"/k/fleet.key\"\n\
             [[control_room.hosts]]\nid = \"host-p\"\nbase_url = \"{u}\"\n"
        ))
        .unwrap_err();
        let shown = format!("{e:#}");
        assert!(
            shown.contains("host-p") && shown.contains("base_url"),
            "{shown}"
        );
        assert!(
            !shown.contains("10.0.0.2") && !shown.contains("agent"),
            "{shown}"
        );
    }
    // No path at all parses as "/".
    load(
        "[control_room]\nsigning_key_file = \"/k/fleet.key\"\n\
         [[control_room.hosts]]\nid = \"host-p\"\nbase_url = \"http://10.0.0.2:7700\"\n",
    )
    .unwrap();
}

#[test]
fn config_signing_key_resolves_against_credentials_directory() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("karbaft.toml");
    std::fs::write(
        &p,
        format!("{HEAD}[control_room]\nsigning_key_file = \"fleet.key\"\n"),
    )
    .unwrap();
    let creds = dir.path().join("creds");
    let c = Config::load_with_credentials(&p, Some(&creds)).unwrap();
    assert_eq!(
        c.control_room.unwrap().signing_key_file,
        creds.join("keys_fleet.key")
    );
}

/// The site's own list: with the room's parts where the config has one.
fn modules(config: &Config) -> Vec<Box<dyn Module>> {
    let mut m: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    m.extend(karb_server::app::modules(config));
    m
}

fn pkcs8() -> Vec<u8> {
    Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
        .unwrap()
        .as_ref()
        .to_vec()
}

fn control_room(key_file: PathBuf) -> ControlRoomConfig {
    ControlRoomConfig {
        signing_key_file: key_file,
        poll_secs: 300,
        stale_after_secs: 900,
        hosts: vec![host("h1")],
    }
}

#[tokio::test]
async fn config_without_control_room_spawns_no_poller() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules(&Config::minimal(dir.path())),
        Capabilities::default(),
    )
    .await
    .unwrap();
    assert!(
        state.tasks.is_started("retention-sweep"),
        "the board lists tasks"
    );
    assert!(!state.tasks.is_started("fleet-poller"));
}

#[tokio::test]
async fn control_room_spawns_the_poller() {
    let dir = tempfile::tempdir().unwrap();
    let key = dir.path().join("fleet.key");
    std::fs::write(&key, pkcs8()).unwrap();
    let config = Config {
        control_room: Some(control_room(key)),
        ..Config::minimal(dir.path())
    };
    let (_app, state) = build_app_with(config.clone(), modules(&config), Capabilities::default())
        .await
        .unwrap();
    assert!(state.tasks.is_started("fleet-poller"));
}

#[tokio::test]
async fn unreadable_signing_key_refuses_to_start() {
    let dir = tempfile::tempdir().unwrap();
    let bad = dir.path().join("fleet.key");
    std::fs::write(&bad, b"not-a-key SECRETBYTES").unwrap();
    for key in [bad, dir.path().join("missing.key")] {
        let config = Config {
            control_room: Some(control_room(key)),
            ..Config::minimal(dir.path())
        };
        let e = build_app_with(config.clone(), modules(&config), Capabilities::default())
            .await
            .err()
            .expect("refuses to start");
        let shown = format!("{e:#}");
        assert!(shown.contains("signing_key_file"), "{shown}");
        assert!(!shown.contains("SECRETBYTES"), "{shown}");
    }
}

async fn app_with_admin() -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = app_with_admin_config(Config::minimal(dir.path())).await;
    (app, state, dir)
}

/// [`app_with_admin`] for a given config (e.g. one with `[control_room]`).
async fn app_with_admin_config(config: Config) -> (Router, AppState) {
    let modules = modules(&config);
    app_with_admin_modules(config, modules).await
}

async fn app_with_admin_modules(
    config: Config,
    modules: Vec<Box<dyn Module>>,
) -> (Router, AppState) {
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

/// The API as a control room serving `hosts` would: the same state with a
/// `[control_room]` section, but no poller writing behind the test's back.
fn control_room_api(state: &AppState, hosts: &[&str]) -> Router {
    let cr = ControlRoomConfig {
        hosts: hosts.iter().map(|h| host(h)).collect(),
        ..control_room(PathBuf::from("/unused/fleet.key"))
    };
    let config = Config {
        control_room: Some(cr),
        ..(*state.config).clone()
    };
    let state = AppState {
        config: Arc::new(config),
        ..state.clone()
    };
    karb_server::api::api_router().with_state(state)
}

/// A control room serving `hosts`, whole, but with no poller writing behind
/// the test's back: the modules are a control room's, the site's config is not.
async fn control_room_of(hosts: &[&str]) -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let cr = ControlRoomConfig {
        hosts: hosts.iter().map(|h| host(h)).collect(),
        ..control_room(PathBuf::from("/unused/fleet.key"))
    };
    let of_a_room = modules(&Config {
        control_room: Some(cr),
        ..Config::minimal(dir.path())
    });
    let (app, state) = app_with_admin_modules(Config::minimal(dir.path()), of_a_room).await;
    switch_fleet(&state, true).await;
    (app, state, dir)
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

async fn fleet_status(app: &Router, cookie: Option<&str>) -> (StatusCode, Value) {
    let mut b = Request::get("/v1/fleet/status");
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

#[tokio::test]
async fn fleet_status_requires_login() {
    let (app, _state, _d) = control_room_of(&["h1"]).await;
    let (status, _) = fleet_status(&app, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let editor = login(&app, "editor").await;
    let (status, _) = fleet_status(&app, Some(&editor)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn fleet_status_is_404_off_the_control_room() {
    let (app, state, _d) = app_with_admin().await;
    keeper(&state)
        .await
        .record_ok("h1", T1, &report("h1", &["alpha"]))
        .await
        .unwrap();
    // The address is not there at all, signed in or not.
    let (status, _) = fleet_status(&app, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let owner = login(&app, "owner").await;
    let (status, body) = fleet_status(&app, Some(&owner)).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert!(!body.to_string().contains("alpha"), "{body}");
}

#[tokio::test]
async fn fleet_status_lists_hosts_for_admin() {
    let (app, state, _d) = control_room_of(&["h1"]).await;
    let store = keeper(&state).await;
    store
        .record_ok("h1", T1, &report("h1", &["alpha", "beta"]))
        .await
        .unwrap();
    store.record_err("h1", T2, "unreachable").await.unwrap();
    let owner = login(&app, "owner").await;
    let (status, body) = fleet_status(&app, Some(&owner)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["stale_after_secs"], 900);
    let h = &body["hosts"][0];
    assert_eq!(h["host_id"], "h1");
    assert_eq!(h["ok"], false);
    assert_eq!(h["error"], "unreachable");
    assert_eq!(h["received_at"], T2);
    assert_eq!(h["last_ok_at"], T1);
    assert_eq!(h["report"]["sites"][1]["site"], "beta");
}

#[tokio::test]
async fn fleet_status_follows_the_configured_hosts() {
    let (app, state, _d) = control_room_of(&["new-box", "h1"]).await;
    let store = keeper(&state).await;
    for h in ["h1", "retired"] {
        store
            .record_ok(h, T1, &report(h, &["alpha"]))
            .await
            .unwrap();
    }
    // Config order: a host never polled yet, then h1. `retired` is gone.
    let owner = login(&app, "owner").await;
    let (status, body) = fleet_status(&app, Some(&owner)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let hosts = body["hosts"].as_array().unwrap();
    let ids: Vec<_> = hosts.iter().map(|h| h["host_id"].clone()).collect();
    assert_eq!(ids, [json!("new-box"), json!("h1")]);
    assert_eq!(
        hosts[0],
        json!({"host_id": "new-box", "received_at": null, "ok": false,
               "error": null, "report": null, "last_ok_at": null})
    );
    assert_eq!(hosts[1]["ok"], true);
}

#[tokio::test]
async fn status_reports_the_provision_zone() {
    let dir = tempfile::tempdir().unwrap();
    let key = dir.path().join("fleet.key");
    std::fs::write(&key, pkcs8()).unwrap();
    let config = Config {
        control_room: Some(control_room(key)),
        ..Config::minimal(dir.path())
    };
    let (app, state) = app_with_admin_config(config).await;
    let owner = login(&app, "owner").await;

    // No zone configured: the field is there and null.
    let (status, body) = fleet_status(&app, Some(&owner)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["zone"], Value::Null, "{body}");
    // Nothing to send the owner's link with either: both are named (#354).
    assert_eq!(body["provision_blockers"], json!(["zone", "sms"]), "{body}");

    sqlx::query(
        r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('control_room', ?, 1, NULL, '2026-12-17T10:00:00.000Z')"#,
    )
    .bind(json!({"provision_zone": "karbaft.ir"}).to_string())
    .execute(&state.pool)
    .await
    .unwrap();
    let (status, body) = fleet_status(&app, Some(&owner)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["zone"], "karbaft.ir", "{body}");
    assert_eq!(body["provision_blockers"], json!(["sms"]), "{body}");
    assert_eq!(body["stale_after_secs"], 900);
}

async fn site_info(app: &Router, cookie: &str) -> Value {
    let res = app
        .clone()
        .oneshot(
            Request::get("/v1/site/info")
                .header(header::COOKIE, cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn site_info_says_whether_this_is_the_control_room() {
    let (app, state, _d) = app_with_admin().await;
    let owner = login(&app, "owner").await;
    assert_eq!(site_info(&app, &owner).await["control_room"], false);
    let cr = control_room_api(&state, &["h1"]);
    assert_eq!(site_info(&cr, &owner).await["control_room"], true);
}

#[test]
fn transport_timeout_outlasts_the_agent_ops_timeout() {
    assert!(HttpTransport::TIMEOUT > karb_agent::CommandOps::TIMEOUT);
}

struct FakeOps;

#[async_trait]
impl karb_agent::Ops for FakeOps {
    async fn status_json(&self) -> anyhow::Result<Vec<u8>> {
        Ok(br#"[
          {"site":"alpha","domain":"alpha.example","unit":"active","version":"0.12.0","ready":true,"newest_backup":null},
          {"site":"beta","domain":"beta.example","unit":"failed","version":null,"ready":false,"newest_backup":null}
        ]"#
        .to_vec())
    }
}

#[tokio::test]
async fn http_transport_against_real_agent() {
    let dir = tempfile::tempdir().unwrap();
    let raw = pkcs8();
    let key = SigningKey::from_pkcs8(&raw).unwrap();
    let cfg = karb_agent::Config::parse(&format!(
        "host_id = \"h1\"\nlisten = \"127.0.0.1:7700\"\ntrusted_keys = [\"{}\"]\n\
         offsite_status = \"{}\"\ndisk_path = \"{}\"\n",
        key.public_key().to_base64(),
        dir.path().join("none.json").display(),
        dir.path().display(),
    ))
    .unwrap();
    let state =
        karb_agent::AgentState::new(cfg, Arc::new(FakeOps), karb_agent::system_clock()).unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, karb_agent::router(state))
            .await
            .unwrap();
    });

    let h = FleetHost {
        id: "h1".into(),
        base_url: url::Url::parse(&format!("http://{addr}/")).unwrap(),
        transport: "http".into(),
    };
    let (store, _d) = store().await;
    let t = HttpTransport::new(SigningKey::from_pkcs8(&raw).unwrap()).unwrap();
    poll_once(&t, &store, std::slice::from_ref(&h), T1).await;
    let rows = store.latest().await.unwrap();
    assert!(rows[0].ok, "{:?}", rows[0].error);
    let r = rows[0].report.as_ref().unwrap();
    assert_eq!(r.host_id, "h1");
    assert_eq!(r.sites.len(), 2);

    // A key the agent does not trust is `auth`.
    let stranger = HttpTransport::new(SigningKey::from_pkcs8(&pkcs8()).unwrap()).unwrap();
    poll_once(&stranger, &store, std::slice::from_ref(&h), T2).await;
    let rows = store.latest().await.unwrap();
    assert_eq!(rows[0].error.as_deref(), Some("auth"));

    // Signatures are host-bound: the same trusted key, signed for another
    // host id, is refused by this agent (`auth`, before any mismatch check).
    let other_id = FleetHost {
        id: "h9".into(),
        ..h.clone()
    };
    poll_once(&t, &store, std::slice::from_ref(&other_id), T2).await;
    let rows = store.latest().await.unwrap();
    let h9 = rows.iter().find(|r| r.host_id == "h9").unwrap();
    assert_eq!(h9.error.as_deref(), Some("auth"));

    // Nothing listening: `unreachable`.
    let closed = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let gone = closed.local_addr().unwrap();
    drop(closed);
    let h_gone = FleetHost {
        id: "h2".into(),
        base_url: url::Url::parse(&format!("http://{gone}/")).unwrap(),
        transport: "http".into(),
    };
    poll_once(&t, &store, &[h_gone], T2).await;
    let rows = store.latest().await.unwrap();
    let h2 = rows.iter().find(|r| r.host_id == "h2").unwrap();
    assert_eq!(h2.error.as_deref(), Some("unreachable"));
}

fn ok_with(host: &str, sites: &[&str], edit: impl FnOnce(&mut StatusReport)) -> Answer {
    let mut r = report(host, sites);
    edit(&mut r);
    Ok(serde_json::to_vec(&r).unwrap())
}

#[tokio::test]
async fn wrong_protocol_is_mismatch_and_keeps_last_ok() {
    let (store, _d) = store().await;
    let t = FakeTransport::default();
    t.set("h1", ok_json("h1", &["alpha"]));
    poll_once(&t, &store, &[host("h1")], T1).await;
    t.set(
        "h1",
        ok_with("h1", &["intruder"], |r| r.protocol = "v2".into()),
    );
    poll_once(&t, &store, &[host("h1")], T2).await;
    let rows = store.latest().await.unwrap();
    assert!(!rows[0].ok);
    assert_eq!(rows[0].error.as_deref(), Some("mismatch"));
    assert_eq!(rows[0].last_ok_at.as_deref(), Some(T1));
    assert_eq!(rows[0].report.as_ref().unwrap().sites[0].site, "alpha");
}

#[tokio::test]
async fn wrong_host_id_is_mismatch_and_keeps_last_ok() {
    let (store, _d) = store().await;
    let t = FakeTransport::default();
    t.set("h1", ok_json("h1", &["alpha"]));
    poll_once(&t, &store, &[host("h1")], T1).await;
    // A mistyped tunnel address reaches h2's agent, which trusts our key.
    t.set("h1", ok_json("h2", &["gamma"]));
    poll_once(&t, &store, &[host("h1")], T2).await;
    let rows = store.latest().await.unwrap();
    assert_eq!(rows.len(), 1);
    assert!(!rows[0].ok);
    assert_eq!(rows[0].error.as_deref(), Some("mismatch"));
    assert_eq!(rows[0].report.as_ref().unwrap().host_id, "h1");
    assert_eq!(rows[0].report.as_ref().unwrap().sites[0].site, "alpha");
}

#[test]
fn config_refuses_non_http_base_url() {
    let e = load(
        "[control_room]\nsigning_key_file = \"/k/fleet.key\"\n\
         [[control_room.hosts]]\nid = \"host-s\"\nbase_url = \"https://10.0.0.2:7700/\"\n",
    )
    .unwrap_err();
    let shown = format!("{e:#}");
    assert!(
        shown.contains("host-s") && shown.contains("base_url"),
        "{shown}"
    );
    assert!(!shown.contains("10.0.0.2"), "{shown}");
}

#[test]
fn config_refuses_base_url_with_userinfo() {
    for u in [
        "http://ops:hunter2@10.0.0.2:7700/",
        "http://ops@10.0.0.2:7700/",
    ] {
        let e = load(&format!(
            "[control_room]\nsigning_key_file = \"/k/fleet.key\"\n\
             [[control_room.hosts]]\nid = \"host-u\"\nbase_url = \"{u}\"\n"
        ))
        .unwrap_err();
        let shown = format!("{e:#}");
        assert!(shown.contains("host-u"), "{shown}");
        assert!(
            !shown.contains("hunter2") && !shown.contains("ops"),
            "{shown}"
        );
    }
}

#[tokio::test]
async fn http_transport_caps_the_body() {
    use axum::routing::get;
    let big = vec![b' '; karb_server::fleet::BODY_LIMIT + 1];
    let app = Router::new()
        .route("/v1/status", get(move || async move { big.clone() }))
        .route(
            "/v1/chunked",
            get(|| async {
                let chunks = (0..17).map(|_| Ok::<_, std::io::Error>(vec![b' '; 64 * 1024]));
                Body::from_stream(futures_util::stream::iter(chunks))
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let h = FleetHost {
        id: "h1".into(),
        base_url: url::Url::parse(&format!("http://{addr}/")).unwrap(),
        transport: "http".into(),
    };
    let t = HttpTransport::new(SigningKey::from_pkcs8(&pkcs8()).unwrap()).unwrap();
    // Declared length over the cap, and a chunked body with no length.
    for path in ["/v1/status", "/v1/chunked"] {
        let e = t.get(&h, path).await.unwrap_err();
        assert_eq!(e.kind(), "decode", "{path}: {e:?}");
    }
}

#[tokio::test]
async fn usage_is_shown_for_today_and_looked_back_by_the_same_readers() {
    let (reads, state, _d) = control_room_of(&["h1"]).await;
    let store = keeper(&state).await;
    let at = karb_core::clock::to_db(state.clock.now());
    let mut r = report("h1", &["alpha", "old"]);
    r.sites[0].usage = Some(karb_fleet_proto::SiteUsage {
        memory_bytes: Some(1024),
        restarts: Some(0),
        ..Default::default()
    });
    store.record_ok("h1", &at, &r).await.unwrap();
    let app = reads.clone();
    let owner = login(&app, "owner").await;
    let (_, body) = fleet_status(&app, Some(&owner)).await;
    let today = &body["hosts"][0]["today"];
    assert_eq!(today["alpha"]["memory_bytes"], 1024, "{body}");
    assert_eq!(today["alpha"]["warnings"], json!([]));
    // A site from an old host has no line: the page says "not reported".
    assert!(today.get("old").is_none(), "{body}");

    let get = |cookie: Option<String>| {
        let app = reads.clone();
        async move {
            let mut b = Request::get("/v1/fleet/usage?host=h1&site=alpha");
            if let Some(c) = cookie {
                b = b.header(header::COOKIE, c);
            }
            let res = app.oneshot(b.body(Body::empty()).unwrap()).await.unwrap();
            let status = res.status();
            let bytes = res.into_body().collect().await.unwrap().to_bytes();
            let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
            (status, body)
        }
    };
    // The reads are the module's: while it is off there is no such address.
    switch_fleet(&state, false).await;
    assert!(!state.modules.is_enabled("fleet"));
    assert_eq!(get(Some(owner.clone())).await.0, StatusCode::NOT_FOUND);
    switch_fleet(&state, true).await;
    assert_eq!(get(None).await.0, StatusCode::UNAUTHORIZED);
    let editor = login(&app, "editor").await;
    assert_eq!(get(Some(editor)).await.0, StatusCode::FORBIDDEN);
    let (status, body) = get(Some(owner)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["days"][0]["memory_bytes"], 1024, "{body}");
}

/// Reports that arrive together all count their usage. `record` reads the
/// day's last line and then writes the new one; in a deferred transaction a
/// second report that committed in between made the write fail at once, and
/// `record_ok` only logs that, so the line was silently lost.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn reports_arriving_together_all_count_their_usage() {
    const HOSTS: usize = 16;
    const ROUNDS: usize = 4;
    // The site's own database: a file in WAL mode with several connections,
    // and the module's tables, as in production.
    let (_app, state, _dir) = app_with_admin().await;
    let pool = state.pool.clone();
    let store = Arc::new(keeper(&state).await);
    for round in 0..ROUNDS {
        let mut tasks = Vec::new();
        for h in 0..HOSTS {
            let store = store.clone();
            tasks.push(tokio::spawn(async move {
                let host = format!("h{h}");
                let (a, b) = (format!("a{round}"), format!("b{round}"));
                let mut r = report(&host, &[a.as_str(), b.as_str()]);
                for site in &mut r.sites {
                    site.usage = Some(karb_fleet_proto::SiteUsage {
                        memory_bytes: Some(1024),
                        restarts: Some(0),
                        ..Default::default()
                    });
                }
                store.record_ok(&host, T1, &r).await.unwrap();
            }));
        }
        for t in tasks {
            t.await.unwrap();
        }
    }
    let lines: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM fleet_site_day")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(lines as usize, HOSTS * ROUNDS * 2, "usage lines were lost");
}

#[tokio::test]
async fn keeping_a_report_is_in_nobodys_list_of_commands() {
    let (_app, state, _d) = app_with_admin().await;
    let owner = karb_core::auth::Actor {
        sub: "owner".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: karb_core::auth::ActorKind::Human,
    };
    for actor in [karb_core::auth::Actor::agent_for(&owner), owner] {
        let listed = state.commands.list_for(&actor).to_string();
        assert!(listed.contains("fleet.site.request"), "{:?}", actor.kind);
        assert!(!listed.contains("fleet.report.keep"), "{:?}", actor.kind);
    }
}

/// A report the check-in would not take, but the poller reads.
#[tokio::test]
async fn a_report_of_many_sites_is_kept_from_a_poll() {
    let (store, _dir) = store().await;
    let names: Vec<String> = (0..900).map(|n| format!("site-{n}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let body = serde_json::to_vec(&report("h1", &names)).unwrap();
    let size = body.len();
    assert!(size > karb_fleet_proto::MAX_CHECKIN_BODY && size < karb_server::fleet::BODY_LIMIT);
    let t = FakeTransport::default();
    t.set("h1", Ok(body));
    poll_once(&t, &store, &[host("h1")], T1).await;
    let rows = store.latest().await.unwrap();
    assert_eq!(rows[0].report.as_ref().unwrap().sites.len(), 900);
}

#[tokio::test]
async fn a_control_room_with_the_module_off_has_no_status() {
    let (app, state, _d) = control_room_of(&["h1"]).await;
    let owner = login(&app, "owner").await;
    for on in [false, true] {
        switch_fleet(&state, on).await;
        let (status, body) = fleet_status(&app, Some(&owner)).await;
        let want = if on {
            StatusCode::OK
        } else {
            StatusCode::NOT_FOUND
        };
        assert_eq!(status, want, "{body}");
    }
}

/// The column's cap is a copy of the transport's limit.
#[test]
fn the_longest_report_kept_is_the_longest_one_read() {
    assert_eq!(
        karb_module_fleet::REPORT_MAX,
        karb_server::fleet::BODY_LIMIT
    );
}
