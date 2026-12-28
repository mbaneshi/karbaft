//! A site with a brand folder of its own (`brand/encadeiateia`) shows that
//! brand and nothing of ours. A file of its own: the brand is kept for the
//! life of the process.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user, capability::Capabilities, config::Config, module::Module, site::SiteModule,
};
use karb_server::app::build_app_with;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use tower::ServiceExt;

/// What no page or file of another brand may say.
const OURS: [&str; 5] = ["karbaft", "کاربافت", "کارباف", "كارباف", "mbaneshi"];

fn theirs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../brand/encadeiateia")
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

async fn policy(app: &Router, uri: &str) -> String {
    let request = Request::get(uri).body(Body::empty()).unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    response.headers()[header::CONTENT_SECURITY_POLICY]
        .to_str()
        .unwrap()
        .to_owned()
}

async fn get(app: &Router, uri: &str, cookie: &str) -> (StatusCode, Vec<u8>) {
    let request = Request::get(uri)
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    let (parts, body) = app.clone().oneshot(request).await.unwrap().into_parts();
    (
        parts.status,
        body.collect().await.unwrap().to_bytes().to_vec(),
    )
}

async fn post(app: &Router, uri: &str, cookie: &str, body: Value) -> (String, String) {
    let request = Request::post(uri)
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let (parts, out) = app.clone().oneshot(request).await.unwrap().into_parts();
    let set = parts
        .headers
        .get(header::SET_COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .unwrap_or_default()
        .to_owned();
    let out = out.collect().await.unwrap().to_bytes();
    (set, String::from_utf8_lossy(&out).into_owned())
}

#[track_caller]
fn none_of_ours(what: &str, text: &str) {
    let text = text.to_lowercase();
    for word in OURS {
        assert!(!text.contains(word), "{what} says {word}: {text}");
    }
}

#[tokio::test]
async fn the_partners_site_shows_the_partner() {
    let dir = tempfile::tempdir().unwrap();
    copy(&theirs(), &dir.path().join("brand"));
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();

    let (_, home) = get(&app, "/", "").await;
    let home = String::from_utf8(home).unwrap();
    none_of_ours("the home page", &home);
    assert!(!home.contains("class=\"footer-credit\""), "{home}");
    assert!(home.contains("/admin/icons/apple-touch-icon.png"), "{home}");

    for file in [
        "favicon.svg",
        "icons/apple-touch-icon.png",
        "icons/icon-192.png",
        "icons/icon-512.png",
    ] {
        let (status, bytes) = get(&app, &format!("/admin/{file}"), "").await;
        assert_eq!(status, StatusCode::OK, "{file}");
        assert_eq!(bytes, std::fs::read(theirs().join(file)).unwrap(), "{file}");
    }
    assert!(policy(&app, "/admin/favicon.svg").await.contains("sandbox"));
    let (_, manifest) = get(&app, "/admin/manifest.webmanifest", "").await;
    let manifest: Value = serde_json::from_slice(&manifest).unwrap();
    assert_eq!(manifest["name"], "Encadeiateia");
    assert_eq!(manifest["short_name"], "Encadeiateia");
    assert_eq!(manifest["icons"].as_array().unwrap().len(), 3);
    assert_eq!(manifest["theme_color"], "#131212");

    let (_, css) = get(&app, "/admin/brand.css", "").await;
    let css = String::from_utf8(css).unwrap();
    assert!(css.contains("--color-surface-inverse:#131212"), "{css}");
    assert!(css.contains("--color-surface-inverse:#7aa0cc"), "{css}");

    // on a control room, so that the brand is what answers
    control_room(&state).await;
    let (status, _) = get(&app, "/whats-new", "").await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    create_user(&state.pool, "admin", "partner-password-1", "admin")
        .await
        .unwrap();
    let (cookie, _) = post(
        &app,
        "/v1/auth/login",
        "",
        json!({"username": "admin", "password": "partner-password-1"}),
    )
    .await;
    post(
        &app,
        "/v1/commands/crm.first_contact.starters",
        &cookie,
        json!({}),
    )
    .await;
    let (_, texts) = get(&app, "/v1/entities/crm_growth_asset?limit=100", &cookie).await;
    let texts = String::from_utf8(texts).unwrap();
    assert!(texts.contains("Encadeiateia"), "{texts}");
    none_of_ours("the starting texts", &texts);

    // No support address: the sample notice leaves the line out.
    karb_server::sample_site::close_forms(&state).await.unwrap();
    let (_, notice) = post(&app, "/forms/x", "", json!({})).await;
    let request = Request::post("/forms/x")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from("a=b"))
        .unwrap();
    let body = app.clone().oneshot(request).await.unwrap().into_body();
    let page = String::from_utf8(body.collect().await.unwrap().to_bytes().to_vec()).unwrap();
    none_of_ours("the sample notice", &page);
    none_of_ours("the sample notice", &notice);
    let main = &page[page.find("<main").unwrap()..page.find("</main>").unwrap()];
    assert!(!main.contains("<a "), "{main}");
}

/// `/whats-new` is served only where the control room is on.
async fn control_room(state: &karb_server::app::AppState) {
    let mut owner = karb_core::auth::Actor::system();
    owner.kind = karb_core::auth::ActorKind::Human;
    owner.perms = vec!["*:*".to_owned()];
    state
        .commands
        .run(
            &karb_core::ctx::Ctx::system(owner),
            "modules.set_enabled",
            serde_json::json!({"module": "fleet", "enabled": true}),
        )
        .await
        .unwrap();
}
