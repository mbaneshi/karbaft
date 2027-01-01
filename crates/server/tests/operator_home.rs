//! The operator home (#804, step 1): the dashboard screen that gathers what
//! waits for a decision, the hosts and sites, the site requests in progress
//! and the wallet. It adds no route: each block reads a route that exists
//! and keeps its own permission check. This file states, in one place and
//! with no feature gate, what the screen relies on: who each of the four
//! routes answers, that only the control room serves the fleet's status,
//! and that the answers hold the fields the screen reads.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, ActorKind, create_user},
    capability::Capabilities,
    config::{Config, ControlRoomConfig, FleetHost},
    ctx::Ctx,
    module::Module,
    proposal::{NewProposal, Provenance},
};
use karb_fleet_proto::StatusReport;
use karb_module_fleet::FleetStore;
use karb_server::app::{AppState, build_app_with};
use karb_server::fleet::ReportStore;
use karb_site::SiteModule;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use tower::ServiceExt;

/// Every test boots a site, which fills the process-wide registries: the
/// tests of this file run one at a time.
static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const REPORTED_AT: &str = "2026-12-11T10:00:00.000Z";

/// The four routes behind the home's four blocks, in the screen's order.
const ROUTES: [&str; 4] = [
    "/v1/inbox",
    "/v1/fleet/status",
    "/v1/entities/fleet_site_request?sort=updated_at&desc=true&limit=100",
    "/v1/reads/kernel.wallet",
];

/// A password made at run time from the process id and the clock.
fn password() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("p{}-{nanos:x}", std::process::id())
}

struct T {
    /// The site as built: a customer's site, with no `[control_room]`.
    site: Router,
    /// The same site's API as a control room serving the host `h1`.
    control_room: Router,
    state: AppState,
    /// The owner's session cookie (role `admin`: every permission).
    owner: String,
    /// The session cookie of a person whose role holds only `page:*`.
    editor: String,
    _dir: tempfile::TempDir,
    _one: tokio::sync::MutexGuard<'static, ()>,
}

fn host(id: &str) -> FleetHost {
    FleetHost {
        id: id.to_owned(),
        base_url: url::Url::parse(&format!("http://{id}.tunnel:7700/")).unwrap(),
        transport: "http".to_owned(),
    }
}

/// The API as a control room serving `h1` would: the site's database again,
/// with the room's modules and a `[control_room]` section, and no poller
/// writing behind the test's back.
async fn control_room_api(dir: &std::path::Path) -> Router {
    let config = Config {
        control_room: Some(ControlRoomConfig {
            signing_key_file: PathBuf::from("/unused/fleet.key"),
            poll_secs: 300,
            stale_after_secs: 900,
            hosts: vec![host("h1")],
        }),
        ..Config::minimal(dir)
    };
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_server::app::modules(&config));
    let built = build_app_with(Config::minimal(dir), modules, Capabilities::default());
    let (_, state) = built.await.unwrap();
    let state = AppState {
        config: Arc::new(config),
        ..state
    };
    karb_server::addresses::mount(&state, karb_server::api::api_router())
        .unwrap()
        .with_state(state)
}

/// The inbox and the wallet's read are parts' addresses, which the built site
/// serves and the API routes alone do not; neither asks `[control_room]`.
fn serving<'a>(t: &'a T, uri: &str) -> &'a Router {
    if uri == ROUTES[0] || uri == ROUTES[3] {
        &t.site
    } else {
        &t.control_room
    }
}

async fn sign_in(app: &Router, username: &str, password: &str) -> String {
    let body = json!({"username": username, "password": password});
    let req = Request::post("/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let cookie = res.headers()[header::SET_COOKIE].to_str();
    cookie.unwrap().split(';').next().unwrap().to_owned()
}

async fn setup() -> T {
    let one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (site, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    let owner_pw = password();
    create_user(&state.pool, "owner", &owner_pw, "admin")
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES ('r-editor', 'editor', '[\"page:*\"]')",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    let editor_pw = password();
    create_user(&state.pool, "editor", &editor_pw, "editor")
        .await
        .unwrap();
    // One session store behind both routers: a cookie made on one is good on the other.
    let owner = sign_in(&site, "owner", &owner_pw).await;
    let editor = sign_in(&site, "editor", &editor_pw).await;
    let control_room = control_room_api(dir.path()).await;
    T {
        site,
        control_room,
        state,
        owner,
        editor,
        _dir: dir,
        _one: one,
    }
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c);
    }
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
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn get(app: &Router, uri: &str, cookie: Option<&str>) -> (StatusCode, Value) {
    call(app, "GET", uri, cookie, None).await
}

/// One host's healthy report with one site, stored as the poller stores it.
async fn a_host_report(t: &T) {
    let report: StatusReport = serde_json::from_value(json!({
        "protocol": "v1",
        "agent_version": "0.0.0-test",
        "host_id": "h1",
        "generated_at": REPORTED_AT,
        "disk_free_bytes": 1000,
        "sites": [{"site": "alpha", "domain": "alpha.example", "unit": "active",
                   "version": "0.12.0", "ready": true, "newest_backup_at": null}],
        "offsite": null
    }))
    .unwrap();
    ReportStore::new(t.state.pool.clone(), t.state.commands.clone())
        .record_ok("h1", REPORTED_AT, &report)
        .await
        .unwrap();
}

/// A proposal waiting for a decision, filed the way the engine files one.
async fn a_proposal(t: &T) {
    let ctx = Ctx {
        lang: None,
        actor: Actor {
            sub: "agent:test".into(),
            username: "agent".into(),
            perms: vec!["*:*".into()],
            kind: ActorKind::Agent,
        },
        clock: t.state.clock.clone(),
        ids: t.state.ids.clone(),
        cause: None,
    };
    let input = json!({"data": {"question": "پرسش", "answer": "پاسخ", "position": 1,
                                "published": true}});
    t.state
        .proposals
        .propose(
            &ctx,
            NewProposal {
                origin: "assistant",
                key: "chat-1",
                command: "faq_item.create",
                input: &input,
                summary: "یک پرسش تازه",
                provenance: Provenance::Untrusted,
                effect_key: None,
                ttl: None,
            },
        )
        .await
        .unwrap();
}

/// A site request in the state `requested`, made by the owner's command; its id.
async fn a_site_request(t: &T) -> String {
    let input = json!({"site": "demo-one", "pack": "professional",
                       "business_name": "کلینیک لبخند", "city": "شیراز",
                       "phone": "09121234567", "consent": true, "host_id": "h1"});
    let (status, out) = call(
        &t.control_room,
        "POST",
        "/v1/commands/fleet.site.request",
        Some(&t.owner),
        Some(input),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{out}");
    out["id"].as_str().expect("the request's id").to_owned()
}

#[tokio::test]
async fn a_person_without_the_permissions_reads_none_of_the_home() {
    let t = setup().await;
    a_host_report(&t).await;
    a_proposal(&t).await;
    a_site_request(&t).await;

    // Signed out, each of the four asks for a session first.
    for uri in ROUTES {
        let (status, _) = get(serving(&t, uri), uri, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{uri}");
    }

    // Signed in without the permissions: three refuse, and the inbox lists
    // only what this person may read, which is nothing.
    let editor = Some(t.editor.as_str());
    for uri in [ROUTES[1], ROUTES[2], ROUTES[3]] {
        let (status, body) = get(serving(&t, uri), uri, editor).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{uri}: {body}");
        let text = body.to_string();
        for held in ["alpha", "demo-one", "کلینیک لبخند", "09121234567"] {
            assert!(!text.contains(held), "{uri}: {text}");
        }
    }
    let (status, inbox) = get(serving(&t, ROUTES[0]), ROUTES[0], editor).await;
    assert_eq!(status, StatusCode::OK, "{inbox}");
    assert_eq!(inbox, json!({"items": [], "failed": []}));

    // The same four answer the owner, so the refusals above are about the person.
    for uri in ROUTES {
        let (status, body) = get(serving(&t, uri), uri, Some(&t.owner)).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
    }
    let (_, inbox) = get(serving(&t, ROUTES[0]), ROUTES[0], Some(&t.owner)).await;
    assert_eq!(inbox["items"].as_array().map(Vec::len), Some(1), "{inbox}");
}

#[tokio::test]
async fn a_customer_site_does_not_serve_the_fleet_status() {
    let t = setup().await;
    a_host_report(&t).await;
    // The owner holds every permission, and the site has no `[control_room]`.
    let owner = Some(t.owner.as_str());
    let (status, body) = get(&t.site, "/v1/fleet/status", owner).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert!(!body.to_string().contains("alpha"), "{body}");
    let (status, info) = get(&t.site, "/v1/site/info", owner).await;
    assert_eq!(status, StatusCode::OK, "{info}");
    assert_eq!(info["control_room"], false, "{info}");
}

#[tokio::test]
async fn the_operator_reads_all_four_with_the_fields_the_screen_uses() {
    let t = setup().await;
    a_host_report(&t).await;
    a_proposal(&t).await;
    let id = a_site_request(&t).await;
    let app = &t.control_room;
    let owner = Some(t.owner.as_str());

    let (status, info) = get(app, "/v1/site/info", owner).await;
    assert_eq!(status, StatusCode::OK, "{info}");
    assert_eq!(info["control_room"], true, "{info}");

    let (status, inbox) = get(serving(&t, ROUTES[0]), ROUTES[0], owner).await;
    assert_eq!(status, StatusCode::OK, "{inbox}");
    assert!(inbox["failed"].is_array(), "{inbox}");
    let item = &inbox["items"][0];
    assert_eq!(item["source"], "proposal", "{inbox}");
    assert_eq!(item["summary"], "یک پرسش تازه", "{inbox}");
    assert!(item["id"].is_string(), "{inbox}");
    assert!(item["created_at"].is_string(), "{inbox}");
    assert_eq!(item["detail"]["provenance"], "untrusted", "{inbox}");

    let (status, fleet) = get(app, ROUTES[1], owner).await;
    assert_eq!(status, StatusCode::OK, "{fleet}");
    assert_eq!(fleet["stale_after_secs"], 900, "{fleet}");
    let h = &fleet["hosts"][0];
    let mut keys: Vec<&str> = h.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "error",
            "host_id",
            "last_ok_at",
            "ok",
            "received_at",
            "report"
        ],
        "{fleet}"
    );
    assert_eq!(h["host_id"], "h1", "{fleet}");
    assert_eq!(h["ok"], true, "{fleet}");
    assert_eq!(h["error"], Value::Null, "{fleet}");
    assert_eq!(h["received_at"], REPORTED_AT, "{fleet}");
    assert_eq!(h["last_ok_at"], REPORTED_AT, "{fleet}");
    let s = &h["report"]["sites"][0];
    assert_eq!(s["site"], "alpha", "{fleet}");
    assert_eq!(s["domain"], "alpha.example", "{fleet}");
    assert_eq!(s["ready"], true, "{fleet}");

    let (status, requests) = get(app, ROUTES[2], owner).await;
    assert_eq!(status, StatusCode::OK, "{requests}");
    let r = &requests["items"][0];
    assert_eq!(r["id"], json!(id), "{requests}");
    assert!(r["updated_at"].is_string(), "{requests}");
    assert_eq!(r["data"]["site"], "demo-one", "{requests}");
    assert_eq!(r["data"]["business_name"], "کلینیک لبخند", "{requests}");
    assert_eq!(r["data"]["state"], "requested", "{requests}");

    let (status, wallet) = get(serving(&t, ROUTES[3]), ROUTES[3], owner).await;
    assert_eq!(status, StatusCode::OK, "{wallet}");
    assert!(wallet["wallet"]["mode"].is_string(), "{wallet}");
    assert!(wallet["wallet"]["available_rial"].is_number(), "{wallet}");
    assert!(wallet["wallet"]["held_rial"].is_number(), "{wallet}");
    assert!(wallet["totals"].is_array(), "{wallet}");
}
