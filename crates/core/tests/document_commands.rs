//! Stage 7 (#725), Task 3: the document commands (history, open, revert,
//! keep). Revert writes through the owner's own save path, so today's checks
//! and the owner's event apply.

use karb_core::auth::{Actor, ActorKind, create_user};
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::document::{self, Documents};
use karb_core::entity::EntityStore;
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
    docs: Documents,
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
    let policy = Arc::new(RolePolicy);
    let mut commands = Commands::new(policy.clone());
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
    document::commands::register(
        &mut commands,
        document::commands::Deps {
            pool: pool.clone(),
            policy,
            entities: EntityStore::new(pool.clone(), Bus::new()),
            page: modules.entity("page"),
            settings: store,
        },
    );
    let agent = Actor {
        sub: format!("agent:{}", admin.sub),
        username: "agent".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Agent,
    };
    T {
        _dir: dir,
        docs: Documents::new(pool.clone()),
        pool,
        commands: Arc::new(commands),
        human: Ctx::system(admin),
        agent: Ctx::system(agent),
    }
}

fn person(perms: &[&str]) -> Ctx {
    Ctx::system(Actor {
        sub: "someone".into(),
        username: "someone".into(),
        perms: perms.iter().map(|p| (*p).to_owned()).collect(),
        kind: ActorKind::Human,
    })
}

fn page(slug: &str, title: &str) -> Value {
    json!({
        "slug": slug, "title": title, "published": true,
        "doc": {"sections": [
            {"blocks": [{"id": "hero", "type": "hero", "props": {"title": "سلام"}}]},
        ]}
    })
}

fn theme(primary: &str) -> Value {
    let mut v = serde_json::to_value(ThemeSettings::default()).unwrap();
    v["preset"] = json!("custom");
    v["primary"] = json!(primary);
    v
}

async fn run(t: &T, ctx: &Ctx, name: &str, input: Value) -> Result<Value, CommandError> {
    t.commands.run(ctx, name, input).await
}

async fn create(t: &T, slug: &str) -> String {
    let out = run(
        t,
        &t.human,
        "page.create",
        json!({"data": page(slug, slug)}),
    )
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

/// Saves the page with `field` set to `value`.
async fn update(t: &T, id: &str, field: &str, value: &str) {
    let (version, mut data) = row(t, id).await;
    data[field] = json!(value);
    run(
        t,
        &t.human,
        "page.update",
        json!({"id": id, "version": version, "data": data}),
    )
    .await
    .unwrap();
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

async fn hash(t: &T, kind: &str, id: &str, v: i64) -> String {
    t.docs
        .version(kind, id, v)
        .await
        .unwrap()
        .unwrap()
        .meta
        .hash
}

async fn revert(
    t: &T,
    ctx: &Ctx,
    id: &str,
    version: i64,
    base: i64,
) -> Result<Value, CommandError> {
    run(
        t,
        ctx,
        "document.revert",
        json!({"kind": "page", "id": id, "version": version, "base": base}),
    )
    .await
}

/// A page at versions 1, 2, 3 (titles changed).
async fn three(t: &T) -> String {
    let id = create(t, "about").await;
    update(t, &id, "title", "دو").await;
    update(t, &id, "title", "سه").await;
    id
}

#[tokio::test]
async fn revert_writes_a_new_version_equal_to_the_old_one() {
    let t = setup().await;
    let id = three(&t).await;
    let v1 = t.docs.version("page", &id, 1).await.unwrap().unwrap();
    let out = revert(&t, &t.human, &id, 1, 3).await.unwrap();
    assert_eq!(out, json!({"version": 4}));
    assert_eq!(versions(&t, "page", &id).await, [4, 3, 2, 1]);
    assert_eq!(hash(&t, "page", &id, 4).await, v1.meta.hash);
    let (head, data) = row(&t, &id).await;
    assert_eq!(head, 4);
    assert_eq!(data, v1.body);
    // The owner's event and the document's, both from this command.
    let events: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT event, command FROM event_log WHERE entity_id IN (?, ?) ORDER BY seq DESC LIMIT 2",
    )
    .bind(&id)
    .bind(format!("page:{id}"))
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(
        events,
        [
            ("document.reverted".into(), Some("document.revert".into())),
            ("page.updated".into(), Some("document.revert".into())),
        ]
    );
    let after: String = sqlx::query_scalar(
        "SELECT after FROM event_log WHERE event = 'document.reverted' ORDER BY seq DESC LIMIT 1",
    )
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&after).unwrap(),
        json!({"kind": "page", "id": id, "from": 1, "to": 4, "hash": v1.meta.hash})
    );
}

#[tokio::test]
async fn revert_runs_todays_checks() {
    let t = setup().await;
    let a = create(&t, "x").await;
    update(&t, &a, "slug", "y").await;
    let _b = create(&t, "x").await;
    let r = revert(&t, &t.human, &a, 1, 2).await;
    let Err(CommandError::Invalid(e)) = &r else {
        panic!("expected the slug to be taken: {r:?}")
    };
    assert_eq!(
        e.codes.get("/data/slug").map(String::as_str),
        Some("slug.taken"),
        "{e:?}"
    );
    assert_eq!(versions(&t, "page", &a).await, [2, 1]);
    assert_eq!(row(&t, &a).await.0, 2);
    let reverted: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE event = 'document.reverted'")
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(reverted, 0);
}

#[tokio::test]
async fn two_reverts_from_one_base() {
    let t = setup().await;
    let id = three(&t).await;
    let (r1, r2) = tokio::join!(
        revert(&t, &t.human, &id, 1, 3),
        revert(&t, &t.human, &id, 2, 3)
    );
    let (ok, lost) = match (r1, r2) {
        (Ok(o), Err(e)) | (Err(e), Ok(o)) => (o, e),
        other => panic!("one must win, one must lose: {other:?}"),
    };
    assert_eq!(ok, json!({"version": 4}));
    assert!(
        matches!(lost, CommandError::EntityConflict { current: 4 }),
        "{lost:?}"
    );
    assert_eq!(versions(&t, "page", &id).await, [4, 3, 2, 1]);
}

#[tokio::test]
async fn reverting_the_theme_saves_it_again() {
    let t = setup().await;
    let set = |primary: &str, version: i64| json!({"group": "theme", "version": version, "value": theme(primary)});
    run(&t, &t.human, "settings.update", set("#112233", 0))
        .await
        .unwrap();
    run(&t, &t.human, "settings.update", set("#445566", 1))
        .await
        .unwrap();
    let input =
        |base: i64| json!({"kind": "settings:theme", "id": "theme", "version": 1, "base": base});
    let stale = run(&t, &t.human, "document.revert", input(1)).await;
    assert!(
        matches!(stale, Err(CommandError::EntityConflict { current: 2 })),
        "{stale:?}"
    );
    let out = run(&t, &t.human, "document.revert", input(2))
        .await
        .unwrap();
    assert_eq!(out, json!({"version": 3}));
    assert_eq!(versions(&t, "settings:theme", "theme").await, [3, 2, 1]);
    assert_eq!(
        hash(&t, "settings:theme", "theme", 3).await,
        hash(&t, "settings:theme", "theme", 1).await
    );
    let value: String = sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'theme'"#)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&value).unwrap()["primary"],
        "#112233"
    );
    // A theme id other than the group's is not a document.
    let r = run(
        &t,
        &t.human,
        "document.get",
        json!({"kind": "settings:theme", "id": "site", "version": 1}),
    )
    .await;
    assert!(matches!(r, Err(CommandError::EntityNotFound)), "{r:?}");
}

#[tokio::test]
async fn history_and_get() {
    let t = setup().await;
    let id = three(&t).await;
    let h = |extra: Value| {
        let mut input = json!({"kind": "page", "id": id});
        input
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        input
    };
    let all = run(&t, &t.human, "document.history", h(json!({})))
        .await
        .unwrap();
    let nums: Vec<i64> = all["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["version"].as_i64().unwrap())
        .collect();
    assert_eq!(nums, [3, 2, 1]);
    let page = run(
        &t,
        &t.human,
        "document.history",
        h(json!({"before": 3, "limit": 1})),
    )
    .await
    .unwrap();
    assert_eq!(page["items"].as_array().unwrap().len(), 1);
    assert_eq!(page["items"][0]["version"], 2);
    let too_many = run(&t, &t.human, "document.history", h(json!({"limit": 101}))).await;
    assert!(
        matches!(too_many, Err(CommandError::Invalid(_))),
        "{too_many:?}"
    );

    let got = run(
        &t,
        &t.human,
        "document.get",
        json!({"kind": "page", "id": id, "version": 2}),
    )
    .await
    .unwrap();
    assert_eq!(got["meta"]["version"], 2);
    assert_eq!(got["body"]["title"], "دو");
    let missing = run(
        &t,
        &t.human,
        "document.get",
        json!({"kind": "page", "id": id, "version": 9}),
    )
    .await;
    assert!(
        matches!(missing, Err(CommandError::EntityNotFound)),
        "{missing:?}"
    );
    let unknown = run(
        &t,
        &t.human,
        "document.history",
        json!({"kind": "piece", "id": id}),
    )
    .await;
    assert!(
        matches!(unknown, Err(CommandError::EntityNotFound)),
        "{unknown:?}"
    );
}

#[tokio::test]
async fn pins_survive_prune_and_unpin_releases() {
    let t = setup().await;
    let id = create(&t, "long").await;
    for n in 2..=25 {
        update(&t, &id, "title", &format!("نسخه {n}")).await;
    }
    let pin = run(
        &t,
        &t.human,
        "document.pin",
        json!({"kind": "page", "id": id, "version": 2, "label": "پیش از تغییر"}),
    )
    .await
    .unwrap();
    assert_eq!(pin["version"], 2);
    let meta = t.docs.version("page", &id, 2).await.unwrap().unwrap().meta;
    let pinned = meta.pinned.expect("pinned");
    assert_eq!(pinned.label.as_deref(), Some("پیش از تغییر"));

    let later = chrono::Utc::now() + chrono::Duration::days(200);
    let mut conn = t.pool.acquire().await.unwrap();
    document::prune(&mut conn, later).await.unwrap();
    let kept = versions(&t, "page", &id).await;
    assert_eq!(kept.len(), 21, "{kept:?}");
    assert!(kept.contains(&2) && !kept.contains(&1) && !kept.contains(&3));

    run(
        &t,
        &t.human,
        "document.unpin",
        json!({"kind": "page", "id": id, "version": 2}),
    )
    .await
    .unwrap();
    // Unpinning a version that is not pinned is not found.
    let again = run(
        &t,
        &t.human,
        "document.unpin",
        json!({"kind": "page", "id": id, "version": 2}),
    )
    .await;
    assert!(
        matches!(again, Err(CommandError::EntityNotFound)),
        "{again:?}"
    );
    document::prune(&mut conn, later).await.unwrap();
    assert!(!versions(&t, "page", &id).await.contains(&2));

    let long = run(
        &t,
        &t.human,
        "document.pin",
        json!({"kind": "page", "id": id, "version": 25, "label": "x".repeat(61)}),
    )
    .await;
    assert!(matches!(long, Err(CommandError::Invalid(_))), "{long:?}");
}

#[tokio::test]
async fn an_agent_gets_needs_approval() {
    let t = setup().await;
    let id = three(&t).await;
    let r = revert(&t, &t.agent, &id, 1, 3).await;
    assert!(matches!(r, Err(CommandError::NeedsApproval)), "{r:?}");
    let r = run(
        &t,
        &t.agent,
        "document.pin",
        json!({"kind": "page", "id": id, "version": 1}),
    )
    .await;
    assert!(matches!(r, Err(CommandError::NeedsApproval)), "{r:?}");
    assert_eq!(versions(&t, "page", &id).await, [3, 2, 1]);
}

#[tokio::test]
async fn reads_need_the_kinds_read_permission() {
    let t = setup().await;
    let id = three(&t).await;
    let input = json!({"kind": "page", "id": id});
    let r = run(
        &t,
        &person(&["settings:read"]),
        "document.history",
        input.clone(),
    )
    .await;
    assert!(matches!(r, Err(CommandError::Forbidden { .. })), "{r:?}");
    let ok = run(&t, &person(&["page:read"]), "document.history", input).await;
    assert!(ok.is_ok(), "{ok:?}");
    // The theme's history needs the theme's own read permission.
    let theme = json!({"kind": "settings:theme", "id": "theme"});
    let r = run(
        &t,
        &person(&["page:read"]),
        "document.history",
        theme.clone(),
    )
    .await;
    assert!(matches!(r, Err(CommandError::Forbidden { .. })), "{r:?}");
    let ok = run(
        &t,
        &person(&["page:read", "settings:read"]),
        "document.history",
        theme,
    )
    .await;
    assert!(ok.is_ok(), "{ok:?}");
    // Writing needs the kind's write permission.
    let r = revert(&t, &person(&["page:read"]), &id, 1, 3).await;
    assert!(matches!(r, Err(CommandError::Forbidden { .. })), "{r:?}");
}

#[tokio::test]
async fn events_carry_no_body() {
    let t = setup().await;
    let id = three(&t).await;
    revert(&t, &t.human, &id, 1, 3).await.unwrap();
    run(
        &t,
        &t.human,
        "document.pin",
        json!({"kind": "page", "id": id, "version": 4, "label": "خوب"}),
    )
    .await
    .unwrap();
    run(
        &t,
        &t.human,
        "document.unpin",
        json!({"kind": "page", "id": id, "version": 4}),
    )
    .await
    .unwrap();
    let rows: Vec<(String, String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT event, entity_type, before, after FROM event_log
         WHERE event LIKE 'document.%' ORDER BY seq",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    let names: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
    assert_eq!(
        names,
        ["document.reverted", "document.pinned", "document.unpinned"]
    );
    let body = row(&t, &id).await.1;
    let mut strings = Vec::new();
    leaves(&body, &mut strings);
    assert!(!strings.is_empty());
    let expected: [&[&str]; 3] = [
        &["from", "hash", "id", "kind", "to"],
        &["hash", "id", "kind", "label", "version"],
        &["hash", "id", "kind", "version"],
    ];
    for ((event, entity_type, before, after), keys) in rows.iter().zip(expected) {
        assert_eq!(entity_type, "document");
        assert_eq!(before, &None, "{event} has a before");
        let text = after.as_deref().expect("an after");
        let v: Value = serde_json::from_str(text).unwrap();
        let mut got: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
        got.sort();
        assert_eq!(got, keys, "{event}: {v}");
        if *event == "document.unpinned" {
            let version_hash: String = sqlx::query_scalar(
                "SELECT hash FROM document_version WHERE kind = 'page' AND id = ? AND version = 4",
            )
            .bind(&id)
            .fetch_one(&t.pool)
            .await
            .unwrap();
            assert_eq!(
                v["hash"], version_hash,
                "{event} hash does not identify the version"
            );
        }
        for s in &strings {
            assert!(!text.contains(s.as_str()), "{event} carries {s:?}: {text}");
        }
    }
}

/// Every string value in `v`.
fn leaves(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) => out.push(s.clone()),
        Value::Array(a) => a.iter().for_each(|x| leaves(x, out)),
        Value::Object(o) => o.values().for_each(|x| leaves(x, out)),
        _ => {}
    }
}

/// Rows in the document tables and the event log.
async fn counts(t: &T) -> [i64; 3] {
    let mut out = [0; 3];
    for (n, table) in ["document_version", "document_pin", "event_log"]
        .iter()
        .enumerate()
    {
        out[n] = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
            .fetch_one(&t.pool)
            .await
            .unwrap();
    }
    out
}

async fn two_themes(t: &T) {
    for (primary, version) in [("#112233", 0), ("#445566", 1)] {
        run(
            t,
            &t.human,
            "settings.update",
            json!({"group": "theme", "version": version, "value": theme(primary)}),
        )
        .await
        .unwrap();
    }
}

#[tokio::test]
async fn theme_writes_need_settings_write() {
    let t = setup().await;
    two_themes(&t).await;
    let before = counts(&t).await;
    let who = person(&["page:write", "settings:read"]);
    let r = run(
        &t,
        &who,
        "document.revert",
        json!({"kind": "settings:theme", "id": "theme", "version": 1, "base": 2}),
    )
    .await;
    assert!(matches!(r, Err(CommandError::Forbidden { .. })), "{r:?}");
    let r = run(
        &t,
        &who,
        "document.pin",
        json!({"kind": "settings:theme", "id": "theme", "version": 1}),
    )
    .await;
    assert!(matches!(r, Err(CommandError::Forbidden { .. })), "{r:?}");
    assert_eq!(counts(&t).await, before);
}

#[tokio::test]
async fn missing_versions_are_not_found() {
    let t = setup().await;
    // A pruned version.
    let id = create(&t, "long").await;
    for n in 2..=25 {
        update(&t, &id, "title", &format!("نسخه {n}")).await;
    }
    let later = chrono::Utc::now() + chrono::Duration::days(200);
    let mut conn = t.pool.acquire().await.unwrap();
    document::prune(&mut conn, later).await.unwrap();
    drop(conn);
    assert!(!versions(&t, "page", &id).await.contains(&1));
    let before = counts(&t).await;
    let r = revert(&t, &t.human, &id, 1, 25).await;
    assert!(matches!(r, Err(CommandError::EntityNotFound)), "{r:?}");
    // A version above head.
    let r = revert(&t, &t.human, &id, 26, 25).await;
    assert!(matches!(r, Err(CommandError::EntityNotFound)), "{r:?}");
    assert_eq!(counts(&t).await, before);
    // A deleted page's version.
    let gone = create(&t, "gone").await;
    run(
        &t,
        &t.human,
        "page.delete",
        json!({"id": gone, "version": 1}),
    )
    .await
    .unwrap();
    let before = counts(&t).await;
    let r = run(
        &t,
        &t.human,
        "document.pin",
        json!({"kind": "page", "id": gone, "version": 1}),
    )
    .await;
    assert!(matches!(r, Err(CommandError::EntityNotFound)), "{r:?}");
    assert_eq!(counts(&t).await, before);
}

#[tokio::test]
async fn pin_labels_are_trimmed_and_checked() {
    let t = setup().await;
    let id = three(&t).await;
    let pin = |version: i64, label: &str| json!({"kind": "page", "id": id, "version": version, "label": label});
    run(&t, &t.human, "document.pin", pin(1, "  نسخه خوب \t"))
        .await
        .unwrap();
    let meta = t.docs.version("page", &id, 1).await.unwrap().unwrap().meta;
    assert_eq!(meta.pinned.unwrap().label.as_deref(), Some("نسخه خوب"));
    // Empty after trimming: kept with no label, and the event has none.
    run(&t, &t.human, "document.pin", pin(2, "   "))
        .await
        .unwrap();
    let meta = t.docs.version("page", &id, 2).await.unwrap().unwrap().meta;
    assert_eq!(meta.pinned.unwrap().label, None);
    let after: String = sqlx::query_scalar(
        "SELECT after FROM event_log WHERE event = 'document.pinned' ORDER BY seq DESC LIMIT 1",
    )
    .fetch_one(&t.pool)
    .await
    .unwrap();
    let after: Value = serde_json::from_str(&after).unwrap();
    assert!(after.get("label").is_none(), "{after}");
    let before = counts(&t).await;
    for bad in [
        "a\u{202E}b",
        "a\u{2066}b",
        "a\u{202A}b",
        "a\nb",
        "a\u{0007}b",
    ] {
        let r = run(&t, &t.human, "document.pin", pin(3, bad)).await;
        let Err(CommandError::Invalid(e)) = &r else {
            panic!("{bad:?} must be refused: {r:?}")
        };
        assert_eq!(
            e.codes.get("/label").map(String::as_str),
            Some("label.invalid")
        );
    }
    assert_eq!(counts(&t).await, before);
}

#[tokio::test]
async fn reverting_to_the_head_is_refused() {
    let t = setup().await;
    let id = three(&t).await;
    let before = counts(&t).await;
    let r = revert(&t, &t.human, &id, 3, 3).await;
    let Err(CommandError::Invalid(e)) = &r else {
        panic!("expected version.is_head: {r:?}")
    };
    assert_eq!(
        e.codes.get("/version").map(String::as_str),
        Some("version.is_head")
    );
    assert_eq!(counts(&t).await, before);
}

#[tokio::test]
async fn history_names_authors_and_their_kind() {
    let t = setup().await;
    let id = three(&t).await;
    let admin = t.human.actor.sub.clone();
    for (v, author) in [
        (1, "system".to_owned()),
        (2, format!("agent:{admin}")),
        (3, "gone-user".to_owned()),
    ] {
        sqlx::query("UPDATE document_version SET author = ? WHERE id = ? AND version = ?")
            .bind(author)
            .bind(&id)
            .bind(v)
            .execute(&t.pool)
            .await
            .unwrap();
    }
    let h = run(
        &t,
        &t.human,
        "document.history",
        json!({"kind": "page", "id": id}),
    )
    .await
    .unwrap();
    let by = |v: usize| (&h["items"][v]["author_kind"], &h["items"][v]["author_name"]);
    assert_eq!(by(2), (&json!("system"), &Value::Null));
    assert_eq!(by(1), (&json!("agent"), &json!("admin")));
    assert_eq!(by(0), (&json!("human"), &Value::Null));
    // A person's own version carries their username.
    update(&t, &id, "title", "چهار").await;
    let h = run(
        &t,
        &t.human,
        "document.history",
        json!({"kind": "page", "id": id, "limit": 1}),
    )
    .await
    .unwrap();
    assert_eq!(h["items"][0]["author_kind"], "human");
    assert_eq!(h["items"][0]["author_name"], "admin");
    // A keep names who kept it.
    run(
        &t,
        &t.human,
        "document.pin",
        json!({"kind": "page", "id": id, "version": 4}),
    )
    .await
    .unwrap();
    let got = run(
        &t,
        &t.human,
        "document.get",
        json!({"kind": "page", "id": id, "version": 4}),
    )
    .await
    .unwrap();
    assert_eq!(got["meta"]["pinned"]["pinned_by_name"], "admin");
}
