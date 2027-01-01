//! A read of one's own (`NamedRead::mine`) over HTTP: the right is asked
//! before the load, and two people each get their own row.

use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::auth::{create_user, login};
use karb_core::config::Config;
use karb_core::sdk::{CommandError, Module, ModuleBuilder, NamedRead, Read, sqlx};
use karb_server::app::build_app_with;
use schemars::JsonSchema;
use serde_json::{Value, json};
use std::sync::atomic::{AtomicUsize, Ordering};
use tower::ServiceExt;

/// Every read of one's own in the build. Each has a test with two people, who
/// get their own rows and nothing of the other's; a new one is added here
/// with that test.
const WITH_TWO_PEOPLE: &[&str] = &[
    #[cfg(feature = "mcp")]
    "mcp.keys",
];

static LOADS: AtomicUsize = AtomicUsize::new(0);

#[derive(serde::Serialize, JsonSchema)]
struct Mine {
    #[schemars(extend("x-label" = "نام"))]
    name: String,
}

async fn load(read: &mut Read, _: Value) -> Result<Value, CommandError> {
    LOADS.fetch_add(1, Ordering::SeqCst);
    let me = read.me()?;
    let name: String = sqlx::query_scalar("SELECT username FROM users WHERE id = ?")
        .bind(&me.id)
        .fetch_one(read.conn())
        .await
        .map_err(anyhow::Error::from)?;
    Ok(json!({"own": [{"name": name}]}))
}

struct Own;

#[async_trait]
impl Module for Own {
    fn manifest(&self) -> &'static str {
        "id = \"own\"\nversion = \"0.1.0\"\nlabel = \"o\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        let read = NamedRead::new("own.name").rows("own").of::<Mine>();
        let read = read.mine("نام من", "settings:write");
        m.named_read(read.load(|read, asked| Box::pin(load(read, asked))));
    }
}

async fn ask(app: &Router, cookie: &str) -> (StatusCode, Value) {
    let req = Request::builder()
        .uri("/v1/reads/own.name")
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

#[tokio::test]
async fn the_right_comes_first_and_each_reads_their_own() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let modules: Vec<Box<dyn Module>> = vec![Box::new(Own)];
    let (app, state) = build_app_with(config, modules, Default::default())
        .await
        .unwrap();
    let bare = "INSERT INTO roles (id, name, perms) VALUES ('bare', 'bare', '[]')";
    sqlx::query(bare).execute(&state.pool).await.unwrap();
    let mut cookies = Vec::new();
    for (name, role) in [("one", "admin"), ("two", "admin"), ("none", "bare")] {
        let secret = karb_core::sdk::Secret::generate().text;
        create_user(&state.pool, name, &secret, role).await.unwrap();
        let token = login(&state.pool, name, &secret).await.unwrap();
        cookies.push(format!("karb_session={token}"));
    }
    let (status, _) = ask(&app, &cookies[2]).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(LOADS.load(Ordering::SeqCst), 0, "loaded before the right");
    for (cookie, name) in cookies.iter().zip(["one", "two"]) {
        let (status, body) = ask(&app, cookie).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body, json!({"own": [{"name": name}]}));
    }
}

#[tokio::test]
async fn every_read_of_ones_own_is_listed_with_its_test() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let (_, state) = build_app_with(config, karb_modules::all(), Default::default())
        .await
        .unwrap();
    let reads = state.modules.screen_reads().screens();
    let mut mine: Vec<&str> = reads.iter().filter(|r| r.mine).map(|r| r.name).collect();
    mine.sort_unstable();
    assert_eq!(mine, WITH_TWO_PEOPLE);
}

/// Two people who both hold `mcp:manage`, one an admin, each with a key: each
/// reads their own, with the fields `mcp.key.list` gives, and nobody's key or
/// its hash.
#[cfg(feature = "mcp")]
#[tokio::test]
async fn mcp_keys_are_read_by_their_own_person() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let (app, state) = build_app_with(config, karb_modules::all(), Default::default())
        .await
        .unwrap();
    let call = async |cookie: &str, method: &str, uri: &str, body: Value| {
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::COOKIE, cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let body = res.into_body().collect().await.unwrap().to_bytes();
        let body: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
        body
    };
    let role = "INSERT INTO roles (id, name, perms) \
                VALUES ('keys', 'keys', '[\"mcp:manage\"]')";
    sqlx::query(role).execute(&state.pool).await.unwrap();
    let mut people = Vec::new();
    for (name, role) in [("one", "admin"), ("two", "keys")] {
        let secret = karb_core::sdk::Secret::generate().text;
        create_user(&state.pool, name, &secret, role).await.unwrap();
        let token = login(&state.pool, name, &secret).await.unwrap();
        let cookie = format!("karb_session={token}");
        let input = json!({"label": name});
        let made = call(&cookie, "POST", "/v1/commands/mcp.key.create", input).await;
        people.push((name, cookie, made["key"].as_str().unwrap().to_owned()));
    }
    for (name, cookie, _) in &people {
        let read = call(cookie, "GET", "/v1/reads/mcp.keys", json!({})).await;
        let rows = read["keys"].as_array().unwrap();
        assert_eq!(rows.len(), 1, "{read}");
        assert_eq!(rows[0]["label"], *name);
        for (_, _, key) in &people {
            assert!(!read.to_string().contains(key.as_str()), "a key is given");
        }
        let hashes: Vec<String> = sqlx::query_scalar("SELECT token_hash FROM mcp_key")
            .fetch_all(&state.pool)
            .await
            .unwrap();
        assert_eq!(hashes.len(), 2);
        for hash in &hashes {
            assert!(!read.to_string().contains(hash.as_str()), "a hash is given");
        }
        let listed = call(cookie, "POST", "/v1/commands/mcp.key.list", json!({})).await;
        let listed = listed["keys"][0].as_object().unwrap();
        // The read says one thing more: how far the key reaches.
        let fields: Vec<&String> = rows[0]
            .as_object()
            .unwrap()
            .keys()
            .filter(|k| *k != "reach")
            .collect();
        assert_eq!(fields, listed.keys().collect::<Vec<_>>());
        assert_eq!(rows[0]["reach"], "all", "no limit");
        assert_eq!(rows[0]["id"], listed["id"]);
    }
}
