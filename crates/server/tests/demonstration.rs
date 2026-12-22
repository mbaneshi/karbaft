//! The first demonstration, walked end to end on a booted site with the
//! leads-only dental pack applied, through the same routes the browser uses:
//! a clinic owner signs in, edits a Persian page, previews it, receives one
//! enquiry while the alert channel is down, records a follow-up, and a second
//! site can see none of it. The only stand-in is the outside message provider.
//! The phone is the preview's width in the browser and is not tested here.

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{Capabilities, FakeMessenger},
    config::Config,
    module::Module,
    outbox,
    site::SiteModule,
};
use karb_server::{app::AppState, app::build_app_with, pack};
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::path::Path;
use std::sync::{Arc, atomic::Ordering};
use tower::ServiceExt;

/// Not a real number or chat: nothing is sent anywhere.
const PHONE: &str = "09000000000";
const EDITED: &str = "دندانپزشکی خانوادگی، با وقت قبلی";

struct Site {
    app: Router,
    state: AppState,
    messenger: Arc<FakeMessenger>,
    caps: Capabilities,
    _dir: tempfile::TempDir,
}

async fn site() -> Site {
    let dir = tempfile::tempdir().unwrap();
    let messenger = Arc::new(FakeMessenger::default());
    let caps = Capabilities::default().with_messenger(messenger.clone());
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps.clone())
        .await
        .unwrap();
    let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/dental-leads");
    let pack = pack::from_path(&pack).unwrap();
    pack::apply(&state, &pack, &pack::PackVars::default(), false)
        .await
        .unwrap();
    create_user(&state.pool, "owner", "pw-123456", "admin")
        .await
        .unwrap();
    Site {
        app,
        state,
        messenger,
        caps,
        _dir: dir,
    }
}

async fn send(s: &Site, req: Request<Body>) -> (StatusCode, Option<String>, String) {
    let res = s.app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let cookie = res
        .headers()
        .get(header::SET_COOKIE)
        .map(|v| v.to_str().unwrap().split(';').next().unwrap().to_owned());
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, cookie, String::from_utf8(body.to_vec()).unwrap())
}

/// A signed-in call; the answer must be a success.
async fn api(s: &Site, cookie: &str, method: &str, uri: &str, body: Option<Value>) -> Value {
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
    let (status, _, text) = send(s, req).await;
    assert!(status.is_success(), "{method} {uri}: {status} {text}");
    serde_json::from_str(&text).unwrap_or(Value::Null)
}

async fn status_of(s: &Site, cookie: &str, uri: &str) -> StatusCode {
    let req = Request::get(uri)
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    send(s, req).await.0
}

async fn sign_in(s: &Site) -> String {
    let req = Request::post("/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"username": "owner", "password": "pw-123456"}).to_string(),
        ))
        .unwrap();
    let (status, cookie, text) = send(s, req).await;
    assert!(status.is_success(), "{text}");
    cookie.unwrap()
}

async fn public_home(s: &Site) -> String {
    let (status, _, html) = send(s, Request::get("/").body(Body::empty()).unwrap()).await;
    assert_eq!(status, StatusCode::OK);
    html
}

/// The first block of this type, however deeply nested.
fn block<'a>(v: &'a mut Value, kind: &str) -> Option<&'a mut Value> {
    if v["type"] == kind {
        return Some(v);
    }
    match v {
        Value::Array(items) => items.iter_mut().find_map(|i| block(i, kind)),
        Value::Object(map) => map.values_mut().find_map(|i| block(i, kind)),
        _ => None,
    }
}

#[tokio::test]
async fn the_first_demonstration() {
    let clinic = site().await;

    // 1. The owner signs in.
    let owner = sign_in(&clinic).await;

    // The demo's stand-in alert target, set where an owner sets it.
    let notify = api(&clinic, &owner, "GET", "/v1/settings/notify", None).await;
    api(
        &clinic,
        &owner,
        "PUT",
        "/v1/settings/notify",
        Some(json!({"value": {"bale_chat_id": "demo-test-chat"}, "version": notify["version"]})),
    )
    .await;

    // 2. Edits a Persian page.
    let pages = api(&clinic, &owner, "GET", "/v1/entities/page", None).await;
    let id = pages["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["data"]["slug"] == "home")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let uri = format!("/v1/entities/page/{id}");
    let page = api(&clinic, &owner, "GET", &uri, None).await;
    let mut data = page["data"].clone();
    block(&mut data["doc"], "hero").unwrap()["props"]["subtitle"] = json!(EDITED);

    // 3. Previews it before saving: the preview shows it, the public site not yet.
    let preview = api(
        &clinic,
        &owner,
        "POST",
        "/v1/theme/preview",
        Some(json!({"draft_page": {"slug": "home", "title": data["title"], "doc": data["doc"]}})),
    )
    .await;
    assert!(preview["html"].as_str().unwrap().contains(EDITED));
    assert!(!public_home(&clinic).await.contains(EDITED));
    api(
        &clinic,
        &owner,
        "PUT",
        &uri,
        Some(json!({"data": data, "version": page["version"]})),
    )
    .await;
    assert!(public_home(&clinic).await.contains(EDITED));

    // 4. One enquiry arrives while the alert channel is down.
    clinic.messenger.down.store(true, Ordering::SeqCst);
    let fields = format!("name=%D9%85%D8%B1%DB%8C%D9%85&phone={PHONE}&message=test&website=");
    let peer: SocketAddr = "203.0.113.7:40000".parse().unwrap();
    let (status, _, text) = send(
        &clinic,
        Request::post("/f/home/contact")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .extension(ConnectInfo(peer))
            .body(Body::from(fields))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{text}");
    outbox::run_due(
        &clinic.state.pool,
        &clinic.caps,
        clinic.state.clock.as_ref(),
        10,
    )
    .await
    .unwrap();

    // The request is there, and the first screen does not claim the alert went out.
    let leads = api(&clinic, &owner, "GET", "/v1/entities/lead", None).await;
    assert_eq!(leads["items"].as_array().unwrap().len(), 1, "{leads}");
    let lead = leads["items"][0]["id"].as_str().unwrap().to_owned();
    assert_eq!(leads["items"][0]["data"]["name"], "مریم");
    let overview = api(&clinic, &owner, "GET", "/v1/overview", None).await;
    assert_eq!(overview["outbox"]["pending"], 1, "{overview}");
    assert!(overview["outbox"]["waiting_since"].is_string());

    // 5. The owner records a follow-up; it is dated and signed.
    api(
        &clinic,
        &owner,
        "POST",
        "/v1/commands/lead.note.add",
        Some(json!({"lead": lead, "note": "تماس گرفتم، شنبه عصر می‌آید."})),
    )
    .await;
    let notes = api(
        &clinic,
        &owner,
        "POST",
        "/v1/commands/lead.note.list",
        Some(json!({"lead": lead})),
    )
    .await;
    let note = &notes["notes"][0];
    assert_eq!(note["by"], "owner", "{notes}");
    assert!(note["at"].is_string());

    // 6. A second site, with its own owner of the same name, sees none of it.
    let other = site().await;
    let theirs = sign_in(&other).await;
    let list = api(&other, &theirs, "GET", "/v1/entities/lead", None).await;
    assert_eq!(list["items"], json!([]), "{list}");
    assert_eq!(
        status_of(&other, &theirs, &format!("/v1/entities/lead/{lead}")).await,
        StatusCode::NOT_FOUND
    );
    // And the first site's sign-in opens nothing there.
    assert_eq!(
        status_of(&other, &owner, "/v1/entities/lead").await,
        StatusCode::UNAUTHORIZED
    );
}
