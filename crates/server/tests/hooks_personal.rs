//! The owner's own Instagram and WhatsApp (GOWA) entries: the route confirms Meta's address check
//! and accepts only signed bodies.

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use hmac::{Hmac, KeyInit, Mac};
use karb_core::{
    capability::{Capabilities, SiteLane},
    config::{Config, InboundConfig},
    module::Module,
    site::SiteModule,
};
use karb_server::app::build_app_with;
use serde_json::json;
use sha2::Sha256;
use tower::ServiceExt;

/// A secret made at run time, like the passwords in the other tests.
fn made(tag: &str) -> &'static str {
    use std::sync::{Mutex, OnceLock};
    static MADE: OnceLock<Mutex<std::collections::HashMap<String, &'static str>>> = OnceLock::new();
    let mut map = MADE.get_or_init(Default::default).lock().unwrap();
    map.entry(tag.to_owned()).or_insert_with(|| {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        Box::leak(format!("{tag}-{}-{nanos}", std::process::id()).into_boxed_str())
    })
}

const PATH_SECRET: &str = "Abcdefghijklmnopqrstuv-_0123";

const VERIFY_TOKEN: &str = "verify-token-value-1";

fn modules() -> Vec<Box<dyn Module>> {
    let mut m: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    m.extend(karb_modules::all());
    m
}

fn sign(secret: &str, raw: &[u8]) -> String {
    let mut m = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    m.update(raw);
    let hex: String = m
        .finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("sha256={hex}")
}

async fn boot(
    provider: &str,
    secrets: &[&str],
) -> (axum::Router, karb_server::app::AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("path.secret");
    std::fs::write(&p, format!("{PATH_SECRET}\n")).unwrap();
    let files = secrets
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let f = dir.path().join(format!("s{i}.secret"));
            std::fs::write(&f, format!("{s}\n")).unwrap();
            f
        })
        .collect();
    let cfg = Config {
        lane: SiteLane::Foreign,
        inbound: vec![InboundConfig {
            provider: provider.to_owned(),
            path_secret_file: p,
            secret_files: files,
            max_body: None,
        }],
        ..Config::minimal(dir.path())
    };
    let (_app, state) = build_app_with(cfg, modules(), Capabilities::default())
        .await
        .unwrap();
    (
        karb_server::hooks::routes().with_state(state.clone()),
        state,
        dir,
    )
}

#[tokio::test]
async fn instagram_confirms_the_address_and_takes_only_signed_messages() {
    let (app, state, _dir) = boot("instagram", &[made("app-secret"), VERIFY_TOKEN]).await;
    let url = format!("/hooks/instagram/{PATH_SECRET}");

    let check = |token: &str| {
        Request::get(format!(
            "{url}?hub.mode=subscribe&hub.verify_token={token}&hub.challenge=424242"
        ))
        .body(Body::empty())
        .unwrap()
    };
    let ok = app.clone().oneshot(check(VERIFY_TOKEN)).await.unwrap();
    assert_eq!(ok.status(), StatusCode::OK);
    let body = axum::body::to_bytes(ok.into_body(), 1024).await.unwrap();
    assert_eq!(&body[..], b"424242");
    assert_eq!(
        app.clone().oneshot(check("wrong")).await.unwrap().status(),
        StatusCode::FORBIDDEN
    );

    let dm = json!({"object": "instagram", "entry": [{"id": "178", "messaging": [{
        "sender": {"id": "555"}, "recipient": {"id": "178"},
        "message": {"mid": "m1", "text": "hello"}}]}]})
    .to_string();
    let post = |sig: &str| {
        Request::post(&url)
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-hub-signature-256", sig)
            .body(Body::from(dm.clone()))
            .unwrap()
    };
    assert_eq!(
        app.clone()
            .oneshot(post(&sign("intruder", dm.as_bytes())))
            .await
            .unwrap()
            .status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        app.clone()
            .oneshot(post(&sign(made("app-secret"), dm.as_bytes())))
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    // Meta retries: the second delivery is acknowledged and stored once.
    assert_eq!(
        app.clone()
            .oneshot(post(&sign(made("app-secret"), dm.as_bytes())))
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    let (n,): (i64,) =
        sqlx::query_as("SELECT count(*) FROM inbound_event WHERE provider = 'instagram'")
            .fetch_one(&state.pool)
            .await
            .unwrap();
    assert_eq!(n, 1);
}

#[tokio::test]
async fn gowa_takes_only_bodies_signed_with_the_bridge_secret() {
    let (app, state, _dir) = boot("gowa", &["bridge-secret-value-1"]).await;
    let url = format!("/hooks/gowa/{PATH_SECRET}");
    let msg = json!({"event": "message", "payload": {"id": "A1", "chat_id": "1@s.whatsapp.net",
        "from": "2@s.whatsapp.net", "is_from_me": false, "body": "hi"}})
    .to_string();
    let post = |sig: &str| {
        Request::post(&url)
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-hub-signature-256", sig)
            .body(Body::from(msg.clone()))
            .unwrap()
    };
    assert_eq!(
        app.clone()
            .oneshot(post(&sign("secret", msg.as_bytes())))
            .await
            .unwrap()
            .status(),
        StatusCode::UNAUTHORIZED,
        "the bridge's default secret must not pass"
    );
    assert_eq!(
        app.clone()
            .oneshot(post(&sign("bridge-secret-value-1", msg.as_bytes())))
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    let (event,): (String,) = sqlx::query_as("SELECT event_id FROM inbound_event")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(event, "message:A1");
}
