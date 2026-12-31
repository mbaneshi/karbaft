//! #82: a changeset may queue a theme change; simulation validates it, the
//! view carries the draft theme for the preview, the group's version is the
//! staleness base, and approval saves it.

use karb_core::auth::{Actor, ActorKind, create_user};
use karb_core::changeset::{Changesets, Op};
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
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
    changesets: Changesets,
    store: SettingsStore,
    human: Ctx,
    agent: Ctx,
}

async fn setup() -> T {
    karb_module_blocks::install();
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", "pw-123456", "admin")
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
        pool,
        commands,
        changesets,
        store,
        human: Ctx::system(admin),
        agent: Ctx::system(agent),
    }
}

fn theme(primary: &str) -> Value {
    let mut v = serde_json::to_value(ThemeSettings::default()).unwrap();
    v["preset"] = json!("custom");
    v["primary"] = json!(primary);
    v
}

fn set_theme(primary: &str, version: i64) -> Op {
    Op {
        command: "settings.update".into(),
        input: json!({"group": "theme", "value": theme(primary), "version": version}),
    }
}

#[tokio::test]
async fn a_theme_draft_is_simulated_previewed_and_applied() {
    let t = setup().await;
    let id = t
        .changesets
        .propose(&t.agent, "رنگ تازه", vec![set_theme("#2E7D32", 0)], None)
        .await
        .unwrap();
    let view = t.changesets.get(&id).await.unwrap().unwrap();
    assert_eq!(view.settings.len(), 1);
    assert_eq!(view.settings[0].group, "theme");
    assert_eq!(view.settings[0].base_version, 0);
    assert_eq!(view.settings[0].after["primary"], "#2E7D32");
    assert_eq!(view.settings[0].before["preset"], "orosi");
    assert!(!view.stale);
    // Live is unchanged until approval.
    let live = t.store.get_typed::<ThemeGroup>().await.unwrap().0;
    assert_eq!(live.preset, karb_core::site::theme::BrandPreset::Orosi);

    let out = t
        .commands
        .run(&t.human, "changeset.approve", json!({"id": id}))
        .await
        .unwrap();
    assert_eq!(out["status"], "applied");
    let live = t.store.get_typed::<ThemeGroup>().await.unwrap().0;
    assert_eq!(live.primary, "#2E7D32");
}

#[tokio::test]
async fn a_theme_saved_since_makes_the_draft_stale() {
    let t = setup().await;
    let id = t
        .changesets
        .propose(&t.agent, "رنگ", vec![set_theme("#2E7D32", 0)], None)
        .await
        .unwrap();
    t.commands
        .run(
            &t.human,
            "settings.update",
            json!({"group": "theme", "value": theme("#000000"), "version": 0}),
        )
        .await
        .unwrap();
    let view = t.changesets.get(&id).await.unwrap().unwrap();
    assert!(view.stale);
    let err = t
        .commands
        .run(&t.human, "changeset.approve", json!({"id": id}))
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::ChangesetStale), "{err:?}");
}

#[tokio::test]
async fn invalid_or_other_groups_are_refused_with_pointers() {
    let t = setup().await;
    let err = t
        .changesets
        .propose(&t.agent, "x", vec![set_theme("red", 0)], None)
        .await
        .unwrap_err();
    let CommandError::Invalid(e) = err else {
        panic!("{err:?}")
    };
    assert_eq!(
        e.codes
            .get("/ops/0/input/value/primary")
            .map(String::as_str),
        Some("pattern")
    );
    let other = Op {
        command: "settings.update".into(),
        input: json!({"group": "site", "value": {}, "version": 0}),
    };
    let CommandError::Invalid(e) = t
        .changesets
        .propose(&t.agent, "x", vec![other], None)
        .await
        .unwrap_err()
    else {
        panic!()
    };
    assert_eq!(
        e.codes.get("/ops/0/command").map(String::as_str),
        Some("command.forbidden")
    );
    // Two ops on the theme: the second carries the bumped version.
    t.changesets
        .propose(
            &t.agent,
            "دو",
            vec![set_theme("#111111", 0), set_theme("#222222", 1)],
            None,
        )
        .await
        .unwrap();
}

fn home() -> Value {
    karb_module_blocks::install();
    json!({
        "slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [
            {"blocks": [{"id": "hero", "type": "hero", "props": {"title": "سلام"}}]},
        ]}
    })
}

/// Audit delta 2026-12-13 item 1: approval applies every op or none. The
/// approver may edit pages but not settings, so op 1 is refused after op 0
/// has run; op 0's edit and its event must be rolled back with it.
#[tokio::test]
async fn a_failing_second_op_leaves_nothing_applied() {
    let t = setup().await;
    let out = t
        .commands
        .run(&t.human, "page.create", json!({"data": home()}))
        .await
        .unwrap();
    let page_id = out["id"].as_str().unwrap().to_owned();
    let set_title = Op {
        command: "page.set_block".into(),
        input: json!({"page_id": page_id, "version": 1, "block_id": "hero",
                      "props": {"title": "تیتر تازه"}}),
    };
    let id = t
        .changesets
        .propose(
            &t.agent,
            "تیتر و رنگ",
            vec![set_title, set_theme("#2E7D32", 0)],
            None,
        )
        .await
        .unwrap();
    let editor = Ctx::system(Actor {
        sub: t.human.actor.sub.clone(),
        username: "editor".into(),
        perms: vec!["changeset:approve".into(), "page:write".into()],
        kind: ActorKind::Human,
    });

    let err = t
        .commands
        .run(&editor, "changeset.approve", json!({"id": id}))
        .await
        .unwrap_err();
    assert_eq!(err.code(), "auth.forbidden", "{err:?}");
    let msg = err.to_string();
    assert!(
        msg.contains("operation 1") && msg.contains("settings.update"),
        "the error names the failing op: {msg}"
    );

    // Op 0's edit is not there.
    let (version, data): (i64, String) =
        sqlx::query_as("SELECT version, data FROM site_page WHERE id = ?")
            .bind(&page_id)
            .fetch_one(&t.pool)
            .await
            .unwrap();
    let data: Value = serde_json::from_str(&data).unwrap();
    assert_eq!(version, 1);
    assert_eq!(
        data["doc"]["sections"][0]["blocks"][0]["props"]["title"],
        "سلام"
    );
    let live = t.store.get_typed::<ThemeGroup>().await.unwrap().0;
    assert_eq!(live.preset, karb_core::site::theme::BrandPreset::Orosi);
    // Still proposed, so a person with both permissions can approve it.
    let status: String = sqlx::query_scalar("SELECT status FROM changeset WHERE id = ?")
        .bind(&id)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(status, "proposed");
    // No event for the rolled-back op, and no decision event.
    let caused: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE cause = ?")
        .bind(format!("changeset:{id}"))
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(caused, 0);
    let decided: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM event_log WHERE entity_type = 'changeset' AND event <> 'changeset.proposed'",
    )
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(decided, 0);
    assert_eq!(
        karb_core::eventlog::verify(&t.pool)
            .await
            .unwrap()
            .first_bad_seq,
        None
    );

    // The owner, who holds both, applies both in one go.
    let out = t
        .commands
        .run(&t.human, "changeset.approve", json!({"id": id}))
        .await
        .unwrap();
    assert_eq!(out["status"], "applied");
    let live = t.store.get_typed::<ThemeGroup>().await.unwrap().0;
    assert_eq!(live.primary, "#2E7D32");
    let caused: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE cause = ?")
        .bind(format!("changeset:{id}"))
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(caused, 2, "page.updated and settings.updated");
}
