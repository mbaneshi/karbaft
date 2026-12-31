//! Stage 7 (#725), Task 2: pages and the theme write one document version
//! per saved change, in the owner's own transaction.

use karb_core::auth::{Actor, ActorKind, create_user};
use karb_core::changeset::{Changesets, Op};
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::document::{self, Documents};
use karb_core::entity::{EntityDef, EntityStore};
use karb_core::events::Bus;
use karb_core::module::{Capabilities, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::settings::commands::UpdateSettings;
use karb_core::settings::{Registry, SettingsStore};
use karb_core::site::SiteModule;
use karb_core::site::theme::ThemeSettings;
use karb_pages::settings::theme::ThemeGroup;
use serde_json::{Value, json};
use std::sync::Arc;

struct T {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    commands: Arc<Commands>,
    changesets: Changesets,
    docs: Documents,
    entities: EntityStore,
    page_def: Arc<EntityDef>,
    human: Ctx,
    agent: Ctx,
}

/// A password made once per test run, so no literal secret sits in the tests.
fn test_password() -> String {
    static PASSWORD: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PASSWORD
        .get_or_init(|| {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            format!("pw-{}-{nanos}", std::process::id())
        })
        .clone()
}

async fn setup() -> T {
    // The page blocks live in their own crate since UI stage 5a (#706).
    karb_module_blocks::install();
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", &test_password(), "admin")
        .await
        .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let mut registry = Registry::new();
    registry.register::<ThemeGroup>();
    let modules = ModuleRegistry::build(
        vec![Box::new(SiteModule)],
        vec![],
        pool.clone(),
        &mut registry,
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        Bus::new(),
    )
    .await
    .unwrap();
    let store = SettingsStore::new(pool.clone(), Arc::new(registry), Bus::new());
    commands.register(UpdateSettings::new(store.clone()));
    let changesets = Changesets::new(
        EntityStore::new(pool.clone(), Bus::new()),
        modules.entity("page"),
    )
    .with_settings(store.clone());
    changesets.register_commands(&mut commands);
    let commands = Arc::new(commands);
    changesets.bind(&commands);
    let agent = Actor {
        sub: format!("agent:{}", admin.sub),
        username: "agent".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Agent,
    };
    T {
        _dir: dir,
        entities: EntityStore::new(pool.clone(), Bus::new()),
        page_def: modules.entity("page").unwrap(),
        docs: Documents::new(pool.clone()),
        pool,
        commands,
        changesets,
        human: Ctx::system(admin),
        agent: Ctx::system(agent),
    }
}

fn page(slug: &str, title: &str) -> Value {
    json!({
        "slug": slug, "title": title, "published": true,
        "doc": {"sections": [
            {"blocks": [{"id": "hero", "type": "hero", "props": {"title": "سلام"}}]},
            {"blocks": [{"id": "services", "type": "text", "props": {"markdown": "خدمات"}}]},
        ]}
    })
}

fn theme(primary: &str) -> Value {
    let mut v = serde_json::to_value(ThemeSettings::default()).unwrap();
    v["preset"] = json!("custom");
    v["primary"] = json!(primary);
    v
}

async fn create(t: &T, slug: &str) -> String {
    let out = t
        .commands
        .run(&t.human, "page.create", json!({"data": page(slug, slug)}))
        .await
        .unwrap();
    out["id"].as_str().unwrap().to_owned()
}

async fn row(t: &T, id: &str) -> (i64, Value) {
    let (v, d): (i64, String) = sqlx::query_as("SELECT version, data FROM site_page WHERE id = ?")
        .bind(id)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    (v, serde_json::from_str(&d).unwrap())
}

async fn theme_version(t: &T) -> i64 {
    sqlx::query_scalar(r#"SELECT version FROM settings WHERE "group" = 'theme'"#)
        .fetch_optional(&t.pool)
        .await
        .unwrap()
        .unwrap_or(0)
}

async fn versions(t: &T, kind: &str, id: &str) -> Vec<i64> {
    t.docs
        .history(kind, id, None, 100)
        .await
        .unwrap()
        .into_iter()
        .map(|m| m.version)
        .collect()
}

async fn body(t: &T, kind: &str, id: &str, v: i64) -> Value {
    t.docs.version(kind, id, v).await.unwrap().unwrap().body
}

/// Saves the page with a new title, keeping its slug.
async fn update(t: &T, id: &str, version: i64, title: &str) {
    let mut data = row(t, id).await.1;
    data["title"] = json!(title);
    t.commands
        .run(
            &t.human,
            "page.update",
            json!({"id": id, "version": version, "data": data}),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn each_page_save_is_one_version() {
    let t = setup().await;
    let id = create(&t, "about").await;
    let v1 = row(&t, &id).await.1;
    update(&t, &id, 1, "دو").await;
    let v2 = row(&t, &id).await.1;
    update(&t, &id, 2, "سه").await;
    let (head, v3) = row(&t, &id).await;
    assert_eq!(head, 3);
    assert_eq!(versions(&t, "page", &id).await, [3, 2, 1]);
    assert_eq!(body(&t, "page", &id, 1).await, v1);
    assert_eq!(body(&t, "page", &id, 2).await, v2);
    assert_eq!(body(&t, "page", &id, 3).await, v3);
    let latest = t.docs.version("page", &id, 3).await.unwrap().unwrap();
    assert!(!latest.meta.has_ops, "a plain update has no ops");
}

#[tokio::test]
async fn page_change_records_its_ops() {
    let t = setup().await;
    let id = create(&t, "home").await;
    let ops = json!([
        {"op": "set", "id": "hero", "props": {"title": "تیتر تازه"}},
        {"op": "move", "id": "hero", "parent": "section-2", "after": "services"}
    ]);
    t.commands
        .run(
            &t.human,
            "page.change",
            json!({"page_id": id, "version": 1, "ops": ops}),
        )
        .await
        .unwrap();
    let (head, data) = row(&t, &id).await;
    assert_eq!(head, 2);
    assert_eq!(versions(&t, "page", &id).await, [2, 1]);
    let (body, stored_ops): (String, Option<String>) = sqlx::query_as(
        "SELECT body, ops FROM document_version WHERE kind = 'page' AND id = ? AND version = 2",
    )
    .bind(&id)
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap(), data);
    assert_eq!(
        serde_json::from_str::<Value>(&stored_ops.expect("ops stored")).unwrap(),
        ops
    );
}

#[tokio::test]
async fn a_refused_save_writes_no_version() {
    let t = setup().await;
    let id = create(&t, "home").await;
    // 49 blocks in one section breaks `check_limits` (node.children).
    let ops: Vec<Value> = (0..49)
        .map(|n| {
            json!({"op": "add", "parent": "section-2",
                   "node": {"id": format!("b{n}"), "type": "text", "props": {"markdown": "x"}}})
        })
        .collect();
    let r = t
        .commands
        .run(
            &t.human,
            "page.change",
            json!({"page_id": id, "version": 1, "ops": ops}),
        )
        .await;
    let Err(CommandError::Invalid(e)) = &r else {
        panic!("expected the limits error: {r:?}")
    };
    assert_eq!(
        e.codes.get("/doc").map(String::as_str),
        Some("node.children"),
        "{e:?}"
    );
    // A stale base version.
    let r = t
        .commands
        .run(
            &t.human,
            "page.change",
            json!({"page_id": id, "version": 7,
                   "ops": [{"op": "set", "id": "hero", "props": {"title": "x"}}]}),
        )
        .await;
    assert!(
        matches!(r, Err(CommandError::EntityConflict { current: 1 })),
        "expected a conflict: {r:?}"
    );
    assert_eq!(row(&t, &id).await.0, 1);
    assert_eq!(versions(&t, "page", &id).await, [1]);
}

fn change(page_id: &str, version: i64, title: &str) -> Op {
    Op {
        command: "page.change".into(),
        input: json!({"page_id": page_id, "version": version,
                      "ops": [{"op": "set", "id": "hero", "props": {"title": title}}]}),
    }
}

fn set_theme(primary: &str, version: i64) -> Op {
    Op {
        command: "settings.update".into(),
        input: json!({"group": "theme", "value": theme(primary), "version": version}),
    }
}

/// Review Focus 1: one approval, one transaction.
#[tokio::test]
async fn a_changeset_with_two_pages_and_the_theme_is_all_or_nothing() {
    let t = setup().await;
    let a = create(&t, "a").await;
    let b = create(&t, "b").await;
    // The third op creates a page whose slug is taken after the proposal,
    // so it fails at approval, after the theme and page `a` were written
    // in the same transaction.
    let bad = t
        .changesets
        .propose(
            &t.agent,
            "سه تغییر",
            vec![
                set_theme("#2E7D32", 0),
                change(&a, 1, "الف"),
                Op {
                    command: "page.create".into(),
                    input: json!({"data": page("taken", "taken")}),
                },
            ],
            None,
        )
        .await
        .unwrap();
    create(&t, "taken").await;
    let r = t
        .commands
        .run(&t.human, "changeset.approve", json!({"id": bad}))
        .await;
    // It fails at the third op (index 2), after the first two ran.
    let Err(CommandError::Invalid(e)) = &r else {
        panic!("expected the third op to fail: {r:?}")
    };
    assert_eq!(
        e.codes.get("/ops/2/input/data/slug").map(String::as_str),
        Some("slug.taken")
    );
    assert_eq!(theme_version(&t).await, 0);
    assert_eq!(
        versions(&t, "settings:theme", "theme").await,
        Vec::<i64>::new()
    );
    assert_eq!(versions(&t, "page", &a).await, [1]);
    assert_eq!(versions(&t, "page", &b).await, [1]);

    let good = t
        .changesets
        .propose(
            &t.agent,
            "سه تغییر",
            vec![
                set_theme("#2E7D32", 0),
                change(&a, 1, "الف"),
                change(&b, 1, "ب"),
            ],
            None,
        )
        .await
        .unwrap();
    let out = t
        .commands
        .run(&t.human, "changeset.approve", json!({"id": good}))
        .await
        .unwrap();
    assert_eq!(out["status"], "applied");
    assert_eq!(versions(&t, "settings:theme", "theme").await, [1]);
    assert_eq!(versions(&t, "page", &a).await, [2, 1]);
    assert_eq!(versions(&t, "page", &b).await, [2, 1]);
    let a2 = t.docs.version("page", &a, 2).await.unwrap().unwrap();
    assert!(
        a2.meta.has_ops,
        "a page.change in a changeset keeps its ops"
    );
}

/// Review Focus 4.
#[tokio::test]
async fn deleting_a_page_removes_its_history() {
    let t = setup().await;
    let id = create(&t, "gone").await;
    update(&t, &id, 1, "دو").await;
    t.commands
        .run(&t.human, "page.delete", json!({"id": id, "version": 2}))
        .await
        .unwrap();
    assert_eq!(versions(&t, "page", &id).await, Vec::<i64>::new());
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM document WHERE id = ?")
        .bind(&id)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
    let again = create(&t, "gone").await;
    assert_ne!(again, id);
    assert_eq!(versions(&t, "page", &again).await, [1]);
}

#[tokio::test]
async fn the_theme_save_is_a_version() {
    let t = setup().await;
    for (v, primary) in [(0, "#2E7D32"), (1, "#000000")] {
        t.commands
            .run(
                &t.human,
                "settings.update",
                json!({"group": "theme", "value": theme(primary), "version": v}),
            )
            .await
            .unwrap();
    }
    assert_eq!(theme_version(&t).await, 2);
    assert_eq!(versions(&t, "settings:theme", "theme").await, [2, 1]);
    let stored: String =
        sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'theme'"#)
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(
        body(&t, "settings:theme", "theme", 2).await,
        serde_json::from_str::<Value>(&stored).unwrap()
    );
    assert_eq!(
        body(&t, "settings:theme", "theme", 1).await["primary"],
        "#2E7D32"
    );
    // The `revisions` row is still written, as before.
    let revs: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM revisions WHERE entity = 'settings' AND entity_id = 'theme'",
    )
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(revs, 2);
}

/// Review Focus 5: rows saved before versioning get one starting version.
#[tokio::test]
async fn backfill_runs_once() {
    let t = setup().await;
    let now = "2026-12-01T00:00:00.000Z";
    for (id, slug, v) in [("old-1", "old-one", 4), ("old-2", "old-two", 1)] {
        sqlx::query(
            "INSERT INTO site_page (id, data, version, search_key, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(page(slug, slug).to_string())
        .bind(v)
        .bind(slug)
        .bind(now)
        .bind(now)
        .execute(&t.pool)
        .await
        .unwrap();
    }
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('theme', ?, 3, 'system', ?)"#,
    )
    .bind(theme("#123456").to_string())
    .bind(now)
    .execute(&t.pool)
    .await
    .unwrap();
    // One page already versioned: backfill leaves it alone.
    let fresh = create(&t, "fresh").await;

    let ctx = Ctx::system(Actor::system());
    let first = document::backfill(&t.pool, &ctx).await.unwrap();
    assert_eq!(first, 3);
    let second = document::backfill(&t.pool, &ctx).await.unwrap();
    assert_eq!(second, 0);

    assert_eq!(versions(&t, "page", "old-1").await, [4]);
    assert_eq!(versions(&t, "page", "old-2").await, [1]);
    assert_eq!(versions(&t, "page", &fresh).await, [1]);
    assert_eq!(versions(&t, "settings:theme", "theme").await, [3]);
    assert_eq!(
        body(&t, "page", "old-1", 4).await,
        page("old-one", "old-one")
    );
    assert_eq!(
        body(&t, "settings:theme", "theme", 3).await,
        theme("#123456")
    );
    let events: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT event, entity_id, after FROM event_log
         WHERE event = 'document.backfilled' ORDER BY seq",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(events.len(), 3);
    for (event, entity_id, after) in events {
        assert_eq!(event, "document.backfilled");
        let payload: Value = serde_json::from_str(&after).unwrap();
        let kind = payload["kind"].as_str().unwrap();
        let id = payload["id"].as_str().unwrap();
        let version = payload["version"].as_i64().unwrap();
        assert_eq!(entity_id, format!("{kind}:{id}"));
        let body = body(&t, kind, id, version).await;
        assert_eq!(payload["hash"], karb_core::proposal::canonical_hash(&body));
        assert!(payload.as_object().unwrap().get("body").is_none());
    }
    // The next save follows on from the backfilled version.
    t.commands
        .run(
            &t.human,
            "page.update",
            json!({"id": "old-1", "version": 4, "data": page("old-one", "پنج")}),
        )
        .await
        .unwrap();
    assert_eq!(versions(&t, "page", "old-1").await, [5, 4]);
}

#[tokio::test]
async fn backfill_on_an_empty_site_writes_nothing() {
    let t = setup().await;
    let ctx = Ctx::system(Actor::system());
    assert_eq!(document::backfill(&t.pool, &ctx).await.unwrap(), 0);
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM document")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

/// Review fix I1: a row whose version moved past its document's head (an
/// operator's edit, or saves on an older binary) still saves, and the new
/// version follows the row.
#[tokio::test]
async fn a_row_moved_past_the_head_still_saves() {
    let t = setup().await;
    let id = create(&t, "moved").await;
    sqlx::query("UPDATE site_page SET version = 5 WHERE id = ?")
        .bind(&id)
        .execute(&t.pool)
        .await
        .unwrap();
    update(&t, &id, 5, "شش").await;
    let (head, data) = row(&t, &id).await;
    assert_eq!(head, 6);
    assert_eq!(versions(&t, "page", &id).await, [6, 1]);
    assert_eq!(body(&t, "page", &id, 6).await, data);
}

/// Review fix M1: the ops are kept as the caller gave them, even when an
/// optional field is left out.
#[tokio::test]
async fn page_change_keeps_the_ops_as_given() {
    let t = setup().await;
    let id = create(&t, "home").await;
    let ops = json!([{"op": "move", "id": "hero", "parent": "section-2"}]);
    t.commands
        .run(
            &t.human,
            "page.change",
            json!({"page_id": id, "version": 1, "ops": ops}),
        )
        .await
        .unwrap();
    let stored: String = sqlx::query_scalar(
        "SELECT ops FROM document_version WHERE kind = 'page' AND id = ? AND version = 2",
    )
    .bind(&id)
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(serde_json::from_str::<Value>(&stored).unwrap(), ops);
}

/// Review fix M2: a stored row that does not parse is skipped, and the rest
/// is backfilled.
#[tokio::test]
async fn backfill_skips_a_row_that_does_not_parse() {
    let t = setup().await;
    let now = "2026-12-01T00:00:00.000Z";
    sqlx::query(
        "INSERT INTO site_page (id, data, version, search_key, created_at, updated_at)
         VALUES ('old', ?, 2, 'old', ?, ?)",
    )
    .bind(page("old", "old").to_string())
    .bind(now)
    .bind(now)
    .execute(&t.pool)
    .await
    .unwrap();
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('theme', '{not json', 3, 'system', ?)"#,
    )
    .bind(now)
    .execute(&t.pool)
    .await
    .unwrap();
    let ctx = Ctx::system(Actor::system());
    assert_eq!(document::backfill(&t.pool, &ctx).await.unwrap(), 1);
    assert_eq!(versions(&t, "page", "old").await, [2]);
    assert_eq!(
        versions(&t, "settings:theme", "theme").await,
        Vec::<i64>::new()
    );
    // Still skipped, still no error, on the next boot.
    assert_eq!(document::backfill(&t.pool, &ctx).await.unwrap(), 0);
}

/// Review fix M3: the erase and retention-purge path (`EntityStore::remove`)
/// deletes the page's history too.
#[tokio::test]
async fn removing_a_page_removes_its_history() {
    let t = setup().await;
    let id = create(&t, "purged").await;
    update(&t, &id, 1, "دو").await;
    assert_eq!(versions(&t, "page", &id).await, [2, 1]);
    let removed = t
        .entities
        .remove(&t.human, &t.page_def, &id, "purged", "retention.sweep")
        .await
        .unwrap();
    assert!(removed);
    assert_eq!(versions(&t, "page", &id).await, Vec::<i64>::new());
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM document WHERE id = ?")
        .bind(&id)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
}
