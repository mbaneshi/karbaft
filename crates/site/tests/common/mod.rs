//! The start of a database with the module `site`, and the posts the read
//! tests write. Used by this crate's tests and, by path, by the server's tests
//! of the posts in a second language.

// Each test program uses its own part.
#![allow(dead_code)]

use karb_core::command::Commands;
use karb_core::events::Bus;
use karb_core::module::{Capabilities, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::settings::Registry;
use karb_site::{Post, SiteModule};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

/// A new database with `SiteModule` alone on it.
pub async fn start() -> (tempfile::TempDir, SqlitePool, Commands, ModuleRegistry) {
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let modules = ModuleRegistry::build(
        vec![Box::new(SiteModule)],
        vec![],
        pool.clone(),
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        Bus::new(),
    )
    .await
    .unwrap();
    (dir, pool, commands, modules)
}

pub async fn pool() -> (tempfile::TempDir, SqlitePool) {
    let (dir, pool, ..) = start().await;
    (dir, pool)
}

pub async fn put(pool: &SqlitePool, id: &str, data: Value) {
    sqlx::query(
        "INSERT INTO site_post (id, data, version, search_key, created_at, updated_at)
         VALUES (?, ?, 1, '', '2026-12-01T00:00:00.000Z', '2026-12-01T00:00:00.000Z')",
    )
    .bind(id)
    .bind(data.to_string())
    .execute(pool)
    .await
    .unwrap();
}

pub fn post(slug: &str, at: Value, published: bool) -> Value {
    json!({"slug": slug, "title": format!("عنوان {slug}"), "body": format!("متن {slug}"),
           "published": published, "published_at": at})
}

/// Posts that test the order and the lookups: equal dates, a bare day, an
/// invalid, empty and missing date, a future date, a draft, slugs that
/// differ in case and in Arabic and Persian letters, and a row that does
/// not read as a post. (Two posts cannot share a slug: the table's unique
/// index refuses it.)
pub async fn mixed(pool: &SqlitePool) -> Vec<String> {
    let rows = [
        ("p01", post("a", json!("2026-12-10T08:00:00.000Z"), true)),
        ("p02", post("b", json!("2026-12-10T08:00:00.000Z"), true)),
        ("p03", post("c", json!("2026-12-09"), true)),
        ("p04", post("d", json!("soon"), true)),
        ("p05", post("e", json!(""), true)),
        ("p06", post("f", Value::Null, true)),
        (
            "p07",
            post("future", json!("2099-01-01T00:00:00.000Z"), true),
        ),
        (
            "p08",
            post("draft", json!("2026-12-11T00:00:00.000Z"), false),
        ),
        (
            "p09",
            post("Hello", json!("2026-12-08T00:00:00.000Z"), true),
        ),
        (
            "p10",
            post("hello", json!("2026-12-07T00:00:00.000Z"), true),
        ),
        ("p11", post("كتاب", json!("2026-12-06T00:00:00.000Z"), true)),
        ("p12", post("کتاب", json!("2026-12-05T00:00:00.000Z"), true)),
        ("p15", json!({"slug": "broken", "published": true})),
    ];
    for (id, data) in rows {
        put(pool, id, data).await;
    }
    [
        "a", "b", "c", "d", "e", "f", "future", "draft", "Hello", "hello", "HELLO", "كتاب", "کتاب",
        "broken", "missing", "",
    ]
    .map(str::to_owned)
    .to_vec()
}

pub fn as_json(p: &Option<Post>) -> Value {
    serde_json::to_value(p).unwrap()
}
