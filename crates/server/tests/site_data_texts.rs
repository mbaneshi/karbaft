//! Every table of Site data says what it holds, in every language the
//! dashboard speaks. An entity's sentence is its `x-description` (Persian,
//! in the crate); its English and Portuguese are in the dashboard's
//! `routes/<module>/names/{en,pt}.json`. A new entity without one is red here,
//! so the next one cannot be missing.

use std::collections::BTreeSet;
use std::path::Path;

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config};
use karb_server::app::build_app;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn setup() -> (Router, String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": "admin", "password": "pw-123456"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let cookie = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    (app, cookie, dir)
}

async fn get(app: &Router, cookie: &str, uri: &str) -> (StatusCode, Value) {
    let res = app
        .clone()
        .oneshot(
            Request::get(uri)
                .header(header::COOKIE, cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// The Persian sentences the dashboard translates: the shared
/// `messages/<lang>/server-names.json`, and each module's `routes/<m>/names/<lang>.json`.
fn translated(lang: &str) -> BTreeSet<String> {
    let dashboard = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/dashboard/src");
    let shared = dashboard.join(format!("lib/messages/{lang}/server-names.json"));
    let map: serde_json::Map<String, Value> =
        serde_json::from_str(&std::fs::read_to_string(&shared).unwrap()).unwrap();
    let mut out: BTreeSet<String> = map.keys().cloned().collect();
    let routes = dashboard.join("routes");
    for dir in std::fs::read_dir(&routes).unwrap() {
        let file = dir
            .unwrap()
            .path()
            .join("names")
            .join(format!("{lang}.json"));
        if let Ok(text) = std::fs::read_to_string(&file) {
            let map: serde_json::Map<String, Value> = serde_json::from_str(&text).unwrap();
            out.extend(map.keys().cloned());
        }
    }
    out
}

#[tokio::test]
async fn every_entity_table_says_what_it_holds_in_every_language() {
    let (app, cookie, _dir) = setup().await;
    let (status, body) = get(&app, &cookie, "/v1/daftar/tables").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let en = translated("en");
    let pt = translated("pt");
    let mut missing = Vec::new();
    let mut seen = 0;
    for t in body["tables"].as_array().unwrap() {
        if t["class"] != "entity" {
            continue;
        }
        seen += 1;
        let name = t["name"].as_str().unwrap();
        match t["text"].as_str().filter(|s| !s.is_empty()) {
            None => missing.push(format!("{name}: no x-description")),
            Some(text) => {
                if !en.contains(text) {
                    missing.push(format!("{name}: no English in names/en.json"));
                }
                if !pt.contains(text) {
                    missing.push(format!("{name}: no Portuguese in names/pt.json"));
                }
            }
        }
    }
    assert!(seen > 0, "no entity tables were listed");
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}
