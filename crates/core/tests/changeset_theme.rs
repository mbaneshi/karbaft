//! #82: a changeset may queue a theme change; simulation validates it, the
//! view carries the draft theme for the preview, the group's version is the
//! staleness base, and approval saves it.

use ground_core::auth::{Actor, ActorKind, create_user};
use ground_core::changeset::{Changesets, Op};
use ground_core::command::{CommandError, Commands};
use ground_core::ctx::Ctx;
use ground_core::db;
use ground_core::events::Bus;
use ground_core::module::{Capabilities, ModuleRegistry};
use ground_core::policy::RolePolicy;
use ground_core::settings::commands::UpdateSettings;
use ground_core::settings::{Registry, SettingsStore};
use ground_core::site::SiteModule;
use ground_core::site::theme::ThemeSettings;
use serde_json::{Value, json};
use std::sync::Arc;

struct T {
    _dir: tempfile::TempDir,
    commands: Arc<Commands>,
    changesets: Changesets,
    store: SettingsStore,
    human: Ctx,
    agent: Ctx,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let mut registry = Registry::new();
    registry.register::<ThemeSettings>();
    let modules = ModuleRegistry::build(
        vec![Box::new(SiteModule)],
        pool.clone(),
        &mut registry,
        &mut commands,
        &Capabilities::default(),
        Arc::new(ground_core::clock::SystemClock),
        Arc::new(ground_core::ids::UuidV7),
        Bus::new(),
    )
    .await
    .unwrap();
    let store = SettingsStore::new(pool.clone(), Arc::new(registry), Bus::new());
    commands.register(UpdateSettings::new(store.clone()));
    let changesets =
        Changesets::new(pool.clone(), modules.entity("page")).with_settings(store.clone());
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
    let live: ThemeSettings = t.store.get_typed().await.unwrap();
    assert_eq!(live.preset, ground_core::site::theme::BrandPreset::Orosi);

    let out = t
        .commands
        .run(&t.human, "changeset.approve", json!({"id": id}))
        .await
        .unwrap();
    assert_eq!(out["status"], "applied");
    let live: ThemeSettings = t.store.get_typed().await.unwrap();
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
