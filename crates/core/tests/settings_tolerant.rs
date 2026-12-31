//! A group that says `TOLERANT_READ` reads a stored value with a key it does not know: the key is
//! left out, the rest is kept; writing stays strict. The theme says it, so a site that went back to
//! an older program after a later one stored a new theme key still opens. A group that does not
//! say it keeps reading what it always read.

use karb_core::auth::{Actor, ActorKind};
use karb_core::command::Commands;
use karb_core::ctx::Ctx as ActCtx;
use karb_core::db;
use karb_core::events::Bus;
use karb_core::policy::RolePolicy;
use karb_core::settings::commands::UpdateSettings;
use karb_core::settings::{Registry, SettingsStore};
use karb_core::site::theme::ThemeSettings;
use karb_pages::settings::site::SiteSettings;
use karb_pages::settings::theme::ThemeGroup;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

struct Ctx {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    store: SettingsStore,
    commands: Commands,
    admin: ActCtx,
}

async fn ctx() -> Ctx {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = Actor {
        sub: "admin-1".into(),
        username: "admin".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    };
    let mut registry = Registry::new();
    registry.register::<ThemeGroup>();
    registry.register::<SiteSettings>();
    let store = SettingsStore::new(pool.clone(), Arc::new(registry), Bus::new());
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(UpdateSettings::new(store.clone()));
    Ctx {
        _dir: dir,
        pool,
        store,
        commands,
        admin: ActCtx::system(admin),
    }
}

/// Stores a row the way a later release would have: straight into the table.
async fn store_raw(c: &Ctx, group: &str, value: Value) {
    sqlx::query(r#"INSERT INTO settings ("group", value, version) VALUES (?, ?, 1)"#)
        .bind(group)
        .bind(value.to_string())
        .execute(&c.pool)
        .await
        .unwrap();
}

fn theme_with(extra: Value) -> Value {
    let mut v = serde_json::to_value(ThemeSettings::default()).unwrap();
    v["primary"] = json!("#16235A");
    for (k, x) in extra.as_object().unwrap() {
        v[k] = x.clone();
    }
    v
}

#[tokio::test]
async fn a_theme_with_a_key_from_a_later_release_reads_without_that_key() {
    let c = ctx().await;
    store_raw(
        &c,
        "theme",
        theme_with(json!({"from_the_future": "x", "accent": "#C8553D"})),
    )
    .await;
    let (v, version) = c.store.get("theme").await.unwrap();
    assert_eq!(version, 1);
    assert!(
        v.get("from_the_future").is_none(),
        "the unknown key is left out: {v}"
    );
    assert_eq!(v["primary"], "#16235A", "the known keys are kept");
    assert_eq!(v["accent"], "#C8553D");
    // The typed read, which the site's pages use, works too.
    let t = c.store.get_typed::<ThemeGroup>().await.unwrap().0;
    assert_eq!(t.primary, "#16235A");
}

#[tokio::test]
async fn writing_an_unknown_key_is_still_refused() {
    let c = ctx().await;
    let sent = theme_with(json!({"from_the_future": "x"}));
    let out = c
        .commands
        .run(
            &c.admin,
            "settings.update",
            json!({"group": "theme", "value": sent, "version": 0}),
        )
        .await;
    assert!(
        out.is_err(),
        "a write with a key this program does not know must fail"
    );
    let (_, version) = c.store.get("theme").await.unwrap();
    assert_eq!(version, 0, "nothing was written");
}

#[tokio::test]
async fn saving_what_was_read_writes_the_theme_without_the_unknown_key() {
    let c = ctx().await;
    store_raw(&c, "theme", theme_with(json!({"from_the_future": "x"}))).await;
    let (read, version) = c.store.get("theme").await.unwrap();
    c.commands
        .run(
            &c.admin,
            "settings.update",
            json!({"group": "theme", "value": read, "version": version}),
        )
        .await
        .expect("what a read gave can be saved again");
    let row: (String,) = sqlx::query_as(r#"SELECT value FROM settings WHERE "group" = 'theme'"#)
        .fetch_one(&c.pool)
        .await
        .unwrap();
    assert!(
        !row.0.contains("from_the_future"),
        "the unknown key is gone after a save: {}",
        row.0
    );
}

#[tokio::test]
async fn a_group_that_is_not_tolerant_reads_what_it_always_read() {
    let c = ctx().await;
    store_raw(&c, "site", json!({"name": "x", "tagline": "", "primary_color": "#16235A", "show_tagline": true, "extra_key": 1})).await;
    let (v, _) = c.store.get("site").await.unwrap();
    assert_eq!(
        v["extra_key"], 1,
        "a group without TOLERANT_READ is read as stored"
    );
}

/// THE LIMIT, as a fact in the suite: only top-level keys are filtered. A key a later release adds INSIDE the
/// palette (a nested object that refuses unknown fields) is not left out: the untyped read keeps it, and the typed
/// read, which the site's pages use, fails. If a later change filters nested keys too, this test flips and is rewritten.
#[tokio::test]
async fn a_nested_unknown_key_in_the_palette_is_not_filtered_today() {
    let c = ctx().await;
    store_raw(
        &c,
        "theme",
        theme_with(json!({"palette": {"from_the_future": "x"}})),
    )
    .await;
    let (v, _) = c.store.get("theme").await.unwrap();
    assert_eq!(
        v["palette"]["from_the_future"], "x",
        "the nested key is still there after the tolerant read: {v}"
    );
    assert!(
        c.store.get_typed::<ThemeGroup>().await.is_err(),
        "the typed read still refuses a nested unknown key (the palette denies unknown fields)"
    );
}
