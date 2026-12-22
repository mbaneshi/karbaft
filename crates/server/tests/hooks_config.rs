//! The site's lane and `[[inbound]]` entries decide which providers are enabled at boot.

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use karb_core::{
    capability::{Capabilities, SiteLane},
    config::{Config, InboundConfig},
    module::Module,
    site::SiteModule,
};
use karb_server::app::build_app_with;
use serde_json::json;
use std::path::Path;
use tower::ServiceExt;

const PATH_SECRET: &str = "Abcdefghijklmnopqrstuv-_0123";
const HOOK_SECRET: &str = "hook-secret_token-1";

fn modules() -> Vec<Box<dyn Module>> {
    let mut m: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    m.extend(karb_modules::all());
    m
}

/// A config with one `telegram` entry whose secrets are files holding `path` and `hook`.
fn config(dir: &Path, lane: SiteLane, provider: &str, path: &str, hook: &str) -> Config {
    let p = dir.join("path.secret");
    let h = dir.join("hook.secret");
    // Files end with a newline, as an editor leaves them.
    std::fs::write(&p, format!("{path}\n")).unwrap();
    std::fs::write(&h, format!("{hook}\n")).unwrap();
    Config {
        lane,
        inbound: vec![InboundConfig {
            provider: provider.to_owned(),
            path_secret_file: p,
            secret_files: vec![h],
            max_body: None,
        }],
        ..Config::minimal(dir)
    }
}

async fn boot_error(config: Config) -> String {
    match build_app_with(config, modules(), Capabilities::default()).await {
        Ok(_) => panic!("the site should not start"),
        Err(e) => format!("{e:#}"),
    }
}

#[tokio::test]
async fn a_foreign_site_with_a_telegram_entry_accepts_a_telegram_update() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = config(
        dir.path(),
        SiteLane::Foreign,
        "telegram",
        PATH_SECRET,
        HOOK_SECRET,
    );
    let (_app, state) = build_app_with(cfg, modules(), Capabilities::default())
        .await
        .unwrap();
    let app = karb_server::hooks::routes().with_state(state.clone());
    let update = json!({"update_id": 501, "message": {"message_id": 1, "chat": {"id": 7, "type": "private"}, "text": "hi"}});
    let req = |token: &str| {
        Request::post(format!("/hooks/telegram/{PATH_SECRET}"))
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-telegram-bot-api-secret-token", token)
            .body(Body::from(update.to_string()))
            .unwrap()
    };
    assert_eq!(
        app.clone().oneshot(req("wrong")).await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        app.clone()
            .oneshot(req(HOOK_SECRET))
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    let (provider, event): (String, String) =
        sqlx::query_as("SELECT provider, event_id FROM inbound_event")
            .fetch_one(&state.pool)
            .await
            .unwrap();
    assert_eq!((provider.as_str(), event.as_str()), ("telegram", "501"));
}

#[tokio::test]
async fn an_iranian_site_cannot_enable_telegram() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = config(
        dir.path(),
        SiteLane::Iran,
        "telegram",
        PATH_SECRET,
        HOOK_SECRET,
    );
    let e = boot_error(cfg).await;
    assert!(e.contains("lane"), "{e}");
}

#[tokio::test]
async fn an_unknown_provider_or_a_weak_path_secret_stops_the_site_without_echoing_a_secret() {
    let dir = tempfile::tempdir().unwrap();
    let e = boot_error(config(
        dir.path(),
        SiteLane::Foreign,
        "nosuch",
        PATH_SECRET,
        HOOK_SECRET,
    ))
    .await;
    assert!(e.contains("no such provider"), "{e}");
    let dir = tempfile::tempdir().unwrap();
    let e = boot_error(config(
        dir.path(),
        SiteLane::Foreign,
        "telegram",
        "tooshort",
        HOOK_SECRET,
    ))
    .await;
    assert!(e.contains("path secrets need"), "{e}");
    for secret in ["tooshort", HOOK_SECRET] {
        assert!(!e.contains(secret), "a secret leaked into: {e}");
    }
}

#[tokio::test]
async fn a_missing_secret_file_stops_the_site_and_names_the_file_not_its_content() {
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = config(
        dir.path(),
        SiteLane::Foreign,
        "telegram",
        PATH_SECRET,
        HOOK_SECRET,
    );
    cfg.inbound[0].secret_files = vec![dir.path().join("not-there.secret")];
    let e = boot_error(cfg).await;
    assert!(e.contains("not-there.secret"), "{e}");
}

#[tokio::test]
async fn with_no_inbound_entries_no_provider_answers() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules(),
        Capabilities::default(),
    )
    .await
    .unwrap();
    let app = karb_server::hooks::routes().with_state(state);
    let req = Request::post(format!("/hooks/telegram/{PATH_SECRET}"))
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-telegram-bot-api-secret-token", HOOK_SECRET)
        .body(Body::from(r#"{"update_id":1}"#))
        .unwrap();
    assert_eq!(
        app.oneshot(req).await.unwrap().status(),
        StatusCode::NOT_FOUND
    );
}
