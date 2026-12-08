use chrono::{TimeZone, Utc};
use ground_core::auth::{Actor, ActorKind, create_user};
use ground_core::clock::FixedClock;
use ground_core::command::{CommandError, Commands};
use ground_core::ctx::Ctx;
use ground_core::db;
use ground_core::events::{Bus, Event};
use ground_core::ids::UuidV7;
use ground_core::policy::RolePolicy;
use ground_core::settings::commands::UpdateSettings;
use ground_core::settings::site::SiteSettings;
use ground_core::settings::{Registry, SettingsStore};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;
use tokio::sync::broadcast::{Receiver, error::TryRecvError};

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    commands: Commands,
    rx: Receiver<Event>,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let mut registry = Registry::new();
    registry.register::<SiteSettings>();
    let bus = Bus::new();
    let rx = bus.subscribe();
    let store = SettingsStore::new(pool.clone(), Arc::new(registry), bus);
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(UpdateSettings::new(store));
    T {
        _dir: dir,
        pool,
        commands,
        rx,
    }
}

fn actor(perms: &[&str], kind: ActorKind) -> Actor {
    Actor {
        sub: "actor-1".into(),
        username: "a".into(),
        perms: perms.iter().map(|p| p.to_string()).collect(),
        kind,
    }
}

fn ctx(actor: Actor) -> Ctx {
    Ctx::system(actor)
}

fn input() -> Value {
    json!({
        "group": "site",
        "version": 0,
        "value": {
            "name": "x", "tagline": "", "primary_color": "#16235A", "show_tagline": true
        }
    })
}

async fn count(pool: &SqlitePool, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn assert_nothing_written(t: &mut T) {
    assert_eq!(count(&t.pool, "settings").await, 0);
    assert_eq!(count(&t.pool, "revisions").await, 0);
    assert_eq!(count(&t.pool, "event_log").await, 0);
    assert!(matches!(t.rx.try_recv(), Err(TryRecvError::Empty)));
}

#[tokio::test]
async fn unknown_command_is_not_found() {
    let t = setup().await;
    let r = t
        .commands
        .run(
            &ctx(actor(&["*:*"], ActorKind::Human)),
            "nope.nothing",
            json!({}),
        )
        .await;
    match r {
        Err(e @ CommandError::NotFound(_)) => assert_eq!(e.code(), "command.not_found"),
        other => panic!("expected NotFound, got {other:?}"),
    }
}

#[tokio::test]
async fn forbidden_without_permission_and_no_side_effects() {
    let mut t = setup().await;
    let r = t
        .commands
        .run(
            &ctx(actor(&["posts:*"], ActorKind::Human)),
            "settings.update",
            input(),
        )
        .await;
    match r {
        Err(e @ CommandError::Forbidden { .. }) => assert_eq!(e.code(), "auth.forbidden"),
        other => panic!("expected Forbidden, got {other:?}"),
    }
    assert_nothing_written(&mut t).await;
}

#[tokio::test]
async fn forbidden_beats_input_shape() {
    let t = setup().await;
    let r = t
        .commands
        .run(
            &ctx(actor(&[], ActorKind::Human)),
            "settings.update",
            json!("garbage"),
        )
        .await;
    assert!(matches!(r, Err(CommandError::Forbidden { .. })));
}

#[tokio::test]
async fn agent_ask_command_needs_approval() {
    let mut t = setup().await;
    let r = t
        .commands
        .run(
            &ctx(actor(&["*:*"], ActorKind::Agent)),
            "settings.update",
            input(),
        )
        .await;
    match r {
        Err(e @ CommandError::NeedsApproval) => assert_eq!(e.code(), "command.needs_approval"),
        other => panic!("expected NeedsApproval, got {other:?}"),
    }
    assert_nothing_written(&mut t).await;
}

#[tokio::test]
async fn human_runs_settings_update() {
    let mut t = setup().await;
    let admin = create_user(&t.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let out = t
        .commands
        .run(&ctx(admin.clone()), "settings.update", input())
        .await
        .unwrap();
    assert_eq!(out, json!({ "version": 1 }));
    let row: (i64, String) =
        sqlx::query_as(r#"SELECT version, updated_by FROM settings WHERE "group" = 'site'"#)
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(row, (1, admin.sub.clone()));
    assert_eq!(count(&t.pool, "revisions").await, 1);
    let audit: Vec<(String, String)> =
        sqlx::query_as("SELECT actor, action FROM audit_view WHERE entity = 'settings'")
            .fetch_all(&t.pool)
            .await
            .unwrap();
    assert_eq!(audit, vec![(admin.sub, "settings.updated".to_string())]);
    assert_eq!(
        t.rx.try_recv().unwrap(),
        Event::SettingsChanged {
            group: "site".into()
        }
    );
}

#[tokio::test]
async fn fixed_clock_flows_into_audit() {
    let t = setup().await;
    let at = Utc.with_ymd_and_hms(2030, 1, 2, 3, 4, 5).unwrap();
    let c = Ctx {
        actor: actor(&["*:*"], ActorKind::Human),
        clock: Arc::new(FixedClock(at)),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    t.commands
        .run(&c, "settings.update", input())
        .await
        .unwrap();
    let stamp: String = sqlx::query_scalar("SELECT at FROM event_log")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(stamp, "2030-01-02T03:04:05.000Z");
}

#[tokio::test]
async fn invalid_input_is_invalid_with_root_key() {
    let t = setup().await;
    let r = t
        .commands
        .run(
            &ctx(actor(&["*:*"], ActorKind::Human)),
            "settings.update",
            json!({ "nope": 1 }),
        )
        .await;
    match r {
        Err(e @ CommandError::Invalid(_)) => {
            assert_eq!(e.code(), "validation.failed");
            let CommandError::Invalid(errs) = e else {
                unreachable!()
            };
            assert!(errs.contains_key(""));
        }
        other => panic!("expected Invalid, got {other:?}"),
    }
}

#[tokio::test]
async fn list_exposes_input_schema() {
    let t = setup().await;
    let list = t.commands.list();
    let first = &list[0];
    assert_eq!(first["name"], "settings.update");
    assert_eq!(first["permission"], "settings:write");
    assert_eq!(first["autonomy"], "ask");
    assert!(first["input_schema"]["properties"]["group"].is_object());
}

#[test]
#[should_panic(expected = "duplicate command")]
fn duplicate_registration_panics() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let pool = rt.block_on(db::open(dir.path())).unwrap();
    let store = SettingsStore::new(pool, Arc::new(Registry::new()), Bus::new());
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(UpdateSettings::new(store.clone()));
    commands.register(UpdateSettings::new(store));
}
