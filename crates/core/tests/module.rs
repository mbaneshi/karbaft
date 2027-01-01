use karb_core::auth::{ActorKind, create_user};
use karb_core::capability::FakeSms;
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::Entity;
use karb_core::module::{
    Capabilities, Entitled, Entitlements, Module, ModuleBuilder, ModuleRegistry,
};
use karb_core::policy::RolePolicy;
use karb_core::sdk::{AppMount, JobDecl, PageFuture, PageInput, PublicPage, Read};
use karb_core::settings::Registry;
use karb_core::site::SiteModule;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::SqlitePool;
use std::sync::Arc;

const BOOT_AT: &str = "2026-12-06T08:00:00.000Z";

fn clock() -> Arc<dyn karb_core::clock::Clock> {
    Arc::new(karb_core::clock::FixedClock(
        BOOT_AT.parse().expect("valid instant"),
    ))
}

fn ids() -> Arc<dyn karb_core::ids::IdGen> {
    Arc::new(karb_core::ids::UuidV7)
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Note {
    title: String,
}

impl Entity for Note {
    const TYPE: &'static str = "note";
    const LABEL: &'static str = "یادداشت";
    const LABEL_PLURAL: &'static str = "یادداشت‌ها";
    const TITLE_FIELD: &'static str = "title";
}

/// Configurable test module: manifest text and the entity type it declares.
struct Notes {
    manifest: &'static str,
    entity: fn(&mut ModuleBuilder),
}

impl Module for Notes {
    fn manifest(&self) -> &'static str {
        self.manifest
    }
    fn register(&self, m: &mut ModuleBuilder) {
        (self.entity)(m);
    }
}

const NOTES: &str = r#"
id = "notes"
version = "0.1.0"
label = "یادداشت"
kernel = ">=0.1"
requires = []
provides = []
"#;

fn notes(manifest: &'static str) -> Box<dyn Module> {
    Box::new(Notes {
        manifest,
        entity: |m| m.entity::<Note>(),
    })
}

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    commands: Commands,
    admin: Ctx,
}

async fn pool() -> (tempfile::TempDir, SqlitePool, Ctx) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    (dir, pool, Ctx::system(admin))
}

async fn try_build(
    modules: Vec<Box<dyn Module>>,
    caps: &Capabilities,
) -> (T, anyhow::Result<ModuleRegistry>) {
    try_build_beside(vec![], modules, caps).await
}

async fn try_build_beside(
    built_in: Vec<Box<dyn Module>>,
    modules: Vec<Box<dyn Module>>,
    caps: &Capabilities,
) -> (T, anyhow::Result<ModuleRegistry>) {
    let (dir, pool, admin) = pool().await;
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let mut settings = Registry::new();
    let r = ModuleRegistry::build(
        built_in,
        modules,
        pool.clone(),
        &mut settings,
        &mut commands,
        caps,
        clock(),
        ids(),
        karb_core::events::Bus::new(),
    )
    .await;
    (
        T {
            _dir: dir,
            pool,
            commands,
            admin,
        },
        r,
    )
}

fn names(commands: &Commands) -> Vec<String> {
    commands
        .list()
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn build_registers_tables_and_commands() {
    let (t, r) = try_build(vec![notes(NOTES)], &Capabilities::default()).await;
    r.unwrap();
    let n = names(&t.commands);
    for c in [
        "note.create",
        "note.update",
        "note.delete",
        "modules.set_enabled",
    ] {
        assert!(n.contains(&c.to_owned()), "missing {c}: {n:?}");
    }
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM notes_note")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(count, 0);
}

#[tokio::test]
async fn list_shape() {
    let (_t, r) = try_build(vec![notes(NOTES)], &Capabilities::default()).await;
    let r = r.unwrap();
    let l = r.list();
    assert_eq!(l[0]["id"], "notes");
    assert_eq!(l[0]["enabled"], true);
    assert!(l[0]["reason"].is_null());
    assert_eq!(l[0]["entities"][0]["type"], "note");
    assert_eq!(l[0]["entities"][0]["title_field"], "title");
    assert!(l[0]["entities"][0]["schema"].is_object());
    assert!(r.entity("note").is_some());
    assert!(r.is_enabled("notes"));
    assert!(!r.is_enabled("nope"));
}

#[tokio::test]
async fn disabled_module_commands_return_module_disabled() {
    let (t, r) = try_build(vec![notes(NOTES)], &Capabilities::default()).await;
    let r = r.unwrap();
    t.commands
        .run(&t.admin, "note.create", json!({"data": {"title": "keep"}}))
        .await
        .unwrap();
    t.commands
        .run(
            &t.admin,
            "modules.set_enabled",
            json!({"module": "notes", "enabled": false}),
        )
        .await
        .unwrap();
    assert!(!r.is_enabled("notes"));
    let err = t
        .commands
        .run(&t.admin, "note.create", json!({"data": {"title": "x"}}))
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::ModuleDisabled), "{err:?}");
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM notes_note")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(count, 1);
    // re-enable works and is logged
    t.commands
        .run(
            &t.admin,
            "modules.set_enabled",
            json!({"module": "notes", "enabled": true}),
        )
        .await
        .unwrap();
    t.commands
        .run(&t.admin, "note.create", json!({"data": {"title": "y"}}))
        .await
        .unwrap();
    let (events,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM event_log
             WHERE entity_type = 'module' AND command = 'modules.set_enabled'",
    )
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(events, 2);
}

#[tokio::test]
async fn set_enabled_unknown_module_and_agent_gate() {
    let (t, r) = try_build(vec![notes(NOTES)], &Capabilities::default()).await;
    r.unwrap();
    let err = t
        .commands
        .run(
            &t.admin,
            "modules.set_enabled",
            json!({"module": "ghost", "enabled": true}),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::ModuleUnknown), "{err:?}");
    let mut agent = t.admin.clone();
    agent.actor.kind = ActorKind::Agent;
    let err = t
        .commands
        .run(
            &agent,
            "modules.set_enabled",
            json!({"module": "notes", "enabled": false}),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::NeedsApproval), "{err:?}");
}

const NEEDS_SMS: &str = r#"
id = "notes"
version = "0.1.0"
label = "یادداشت"
kernel = ">=0.1"
requires = ["sms"]
provides = []
"#;

#[tokio::test]
async fn missing_capability_disables_at_boot() {
    let (t, r) = try_build(vec![notes(NEEDS_SMS)], &Capabilities::default()).await;
    let r = r.unwrap();
    let l = r.list();
    assert_eq!(l[0]["enabled"], false);
    assert_eq!(l[0]["reason"], "capability.missing:sms");
    let err = t
        .commands
        .run(
            &t.admin,
            "modules.set_enabled",
            json!({"module": "notes", "enabled": true}),
        )
        .await
        .unwrap_err();
    assert!(
        matches!(&err, CommandError::CapabilityMissing(c) if c == "sms"),
        "{err:?}"
    );
    assert!(!r.is_enabled("notes"));
}

#[tokio::test]
async fn capability_present_enables() {
    let caps = Capabilities::default().with_sms(std::sync::Arc::new(FakeSms::default()));
    let (_t, r) = try_build(vec![notes(NEEDS_SMS)], &caps).await;
    assert!(r.unwrap().is_enabled("notes"));
}

#[tokio::test]
async fn bad_manifest_id_fails_build() {
    const BAD: &str = r#"
id = "Bad-Id"
version = "0.1.0"
label = "x"
kernel = ">=0.1"
requires = []
provides = []
"#;
    let (_t, r) = try_build(vec![notes(BAD)], &Capabilities::default()).await;
    let msg = format!("{:#}", r.err().expect("must fail"));
    assert!(msg.contains("Bad-Id"), "{msg}");
}

#[tokio::test]
async fn duplicate_module_id_fails_build() {
    let (_t, r) = try_build(vec![notes(NOTES), notes(NOTES)], &Capabilities::default()).await;
    let msg = format!("{:#}", r.err().expect("must fail"));
    assert!(msg.contains("duplicate module"), "{msg}");
}

fn manifest_for(id: &str) -> &'static str {
    Box::leak(
        format!(
            "id = \"{id}\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\nrequires = []\nprovides = []\n"
        )
        .into_boxed_str(),
    )
}

#[tokio::test]
async fn reserved_table_name_fails_build() {
    // module "site" + type "modules" => "site_modules" (reserved).
    #[derive(Serialize, Deserialize, JsonSchema)]
    struct Modules {
        name: String,
    }
    impl Entity for Modules {
        const TYPE: &'static str = "modules";
        const LABEL: &'static str = "x";
        const LABEL_PLURAL: &'static str = "x";
        const TITLE_FIELD: &'static str = "name";
    }
    let m: Box<dyn Module> = Box::new(Notes {
        manifest: manifest_for("site"),
        entity: |m| m.entity::<Modules>(),
    });
    let (_t, r) = try_build(vec![m], &Capabilities::default()).await;
    let msg = format!("{:#}", r.err().expect("must fail"));
    assert!(
        msg.contains("reserved") && msg.contains("site_modules"),
        "{msg}"
    );
}

#[tokio::test]
async fn duplicate_table_name_fails_build() {
    // ("a_b", "c") and ("a", "b_c") both yield a_b_c.
    #[derive(Serialize, Deserialize, JsonSchema)]
    struct C {
        name: String,
    }
    impl Entity for C {
        const TYPE: &'static str = "c";
        const LABEL: &'static str = "x";
        const LABEL_PLURAL: &'static str = "x";
        const TITLE_FIELD: &'static str = "name";
    }
    #[derive(Serialize, Deserialize, JsonSchema)]
    struct BC {
        name: String,
    }
    impl Entity for BC {
        const TYPE: &'static str = "b_c";
        const LABEL: &'static str = "x";
        const LABEL_PLURAL: &'static str = "x";
        const TITLE_FIELD: &'static str = "name";
    }
    let m1: Box<dyn Module> = Box::new(Notes {
        manifest: manifest_for("a_b"),
        entity: |m| m.entity::<C>(),
    });
    let m2: Box<dyn Module> = Box::new(Notes {
        manifest: manifest_for("a"),
        entity: |m| m.entity::<BC>(),
    });
    let (_t, r) = try_build(vec![m1, m2], &Capabilities::default()).await;
    let msg = format!("{:#}", r.err().expect("must fail"));
    assert!(msg.contains("a_b_c"), "{msg}");
}

async fn rebuild(pool: &SqlitePool, manifest: &'static str, caps: &Capabilities) -> ModuleRegistry {
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let mut settings = Registry::new();
    ModuleRegistry::build(
        vec![],
        vec![notes(manifest)],
        pool.clone(),
        &mut settings,
        &mut commands,
        caps,
        clock(),
        ids(),
        karb_core::events::Bus::new(),
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn capability_removed_disables_at_next_boot() {
    let (_dir, pool, _admin) = pool().await;
    let r = rebuild(
        &pool,
        NEEDS_SMS,
        &Capabilities::default().with_sms(std::sync::Arc::new(FakeSms::default())),
    )
    .await;
    assert!(r.is_enabled("notes"));
    let r = rebuild(&pool, NEEDS_SMS, &Capabilities::default()).await;
    let l = r.list();
    assert_eq!(l[0]["enabled"], false);
    assert_eq!(l[0]["reason"], "capability.missing:sms");
    let (e, reason): (i64, Option<String>) =
        sqlx::query_as("SELECT enabled, reason FROM site_modules WHERE module = 'notes'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((e, reason.as_deref()), (0, Some("capability.missing:sms")));
}

#[tokio::test]
async fn capability_restored_reenables_auto_disabled() {
    let (_dir, pool, _admin) = pool().await;
    let r = rebuild(&pool, NEEDS_SMS, &Capabilities::default()).await;
    assert!(!r.is_enabled("notes"));
    let r = rebuild(
        &pool,
        NEEDS_SMS,
        &Capabilities::default().with_sms(std::sync::Arc::new(FakeSms::default())),
    )
    .await;
    assert!(r.is_enabled("notes"));
    assert!(r.list()[0]["reason"].is_null());
}

#[tokio::test]
async fn owner_disabled_stays_disabled_across_boot() {
    let (_dir, pool, admin) = pool().await;
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let mut settings = Registry::new();
    ModuleRegistry::build(
        vec![],
        vec![notes(NEEDS_SMS)],
        pool.clone(),
        &mut settings,
        &mut commands,
        &Capabilities::default().with_sms(std::sync::Arc::new(FakeSms::default())),
        clock(),
        ids(),
        karb_core::events::Bus::new(),
    )
    .await
    .unwrap();
    commands
        .run(
            &admin,
            "modules.set_enabled",
            json!({"module": "notes", "enabled": false}),
        )
        .await
        .unwrap();
    let r = rebuild(
        &pool,
        NEEDS_SMS,
        &Capabilities::default().with_sms(std::sync::Arc::new(FakeSms::default())),
    )
    .await;
    assert!(!r.is_enabled("notes"));
    assert!(r.list()[0]["reason"].is_null());
}

#[tokio::test]
async fn unknown_manifest_key_fails_build() {
    const TYPO: &str = r#"
id = "notes"
version = "0.1.0"
label = "x"
kernel = ">=0.1"
require = ["sms"]
"#;
    let (_t, r) = try_build(vec![notes(TYPO)], &Capabilities::default()).await;
    let msg = format!("{:#}", r.err().expect("must fail"));
    assert!(msg.contains("require"), "{msg}");
    assert!(msg.contains("notes"), "{msg}");
}

#[tokio::test]
async fn owner_disable_survives_capability_blip() {
    let sms = || Capabilities::default().with_sms(std::sync::Arc::new(FakeSms::default()));
    let (_dir, pool, admin) = pool().await;
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let mut settings = Registry::new();
    ModuleRegistry::build(
        vec![],
        vec![notes(NEEDS_SMS)],
        pool.clone(),
        &mut settings,
        &mut commands,
        &sms(),
        clock(),
        ids(),
        karb_core::events::Bus::new(),
    )
    .await
    .unwrap();
    commands
        .run(
            &admin,
            "modules.set_enabled",
            json!({"module": "notes", "enabled": false}),
        )
        .await
        .unwrap();
    let r = rebuild(&pool, NEEDS_SMS, &Capabilities::default()).await;
    assert!(!r.is_enabled("notes"));
    let (e, reason): (i64, Option<String>) =
        sqlx::query_as("SELECT enabled, reason FROM site_modules WHERE module = 'notes'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((e, reason), (0, None));
    let r = rebuild(&pool, NEEDS_SMS, &sms()).await;
    assert!(!r.is_enabled("notes"));
    assert!(r.list()[0]["reason"].is_null());
}

#[derive(Serialize, Deserialize, JsonSchema, Default)]
struct NoteSettings {
    footer: String,
}

impl karb_core::settings::SettingsGroup for NoteSettings {
    const GROUP: &'static str = "notes";
    const LABEL: &'static str = "یادداشت";
}

/// A registry with `notes` and its settings group, and the store over it.
async fn with_group() -> (
    T,
    karb_core::settings::SettingsStore,
    Arc<Registry>,
    ModuleRegistry,
) {
    let (dir, pool, admin) = pool().await;
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let mut registry = Registry::new();
    let m: Box<dyn Module> = Box::new(Notes {
        manifest: NOTES,
        entity: |m| m.settings::<NoteSettings>(),
    });
    let modules = ModuleRegistry::build(
        vec![],
        vec![m],
        pool.clone(),
        &mut registry,
        &mut commands,
        &Capabilities::default(),
        clock(),
        ids(),
        karb_core::events::Bus::new(),
    )
    .await
    .unwrap();
    let registry = Arc::new(registry);
    let bus = karb_core::events::Bus::new();
    let store = karb_core::settings::SettingsStore::new(pool.clone(), registry.clone(), bus);
    store.register_commands(&mut commands);
    let t = T {
        _dir: dir,
        pool,
        commands,
        admin,
    };
    (t, store, registry, modules)
}

#[tokio::test]
async fn a_group_of_a_module_that_is_off_is_closed_and_its_row_stays() {
    let (t, store, registry, _) = with_group().await;
    let listed = |r: &Registry| r.schemas()["groups"].as_array().unwrap().len();
    let save = json!({"group": "notes", "version": 0, "value": {"footer": "x"}});
    t.commands
        .run(&t.admin, "settings.update", save)
        .await
        .unwrap();
    assert_eq!(listed(&registry), 1);

    let off = json!({"module": "notes", "enabled": false});
    t.commands
        .run(&t.admin, "modules.set_enabled", off)
        .await
        .unwrap();
    assert_eq!(listed(&registry), 0);
    assert!(store.get("notes").await.is_err());
    let again = json!({"group": "notes", "version": 1, "value": {"footer": "y"}});
    let refused = t.commands.run(&t.admin, "settings.update", again).await;
    assert!(refused.is_err());
    let row: String = sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'notes'"#)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(row, r#"{"footer":"x"}"#);
}

#[tokio::test]
async fn a_module_reads_its_own_group_typed() {
    let (t, _, _, modules) = with_group().await;
    let read = async |module: &str| {
        let mut read = modules.read(module, &t.pool).await.unwrap();
        read.settings::<NoteSettings>().await.map(|s| s.footer)
    };
    let row = async |value: &str| {
        sqlx::query(
            r#"INSERT OR REPLACE INTO settings ("group", value, version) VALUES ('notes', ?, 1)"#,
        )
        .bind(value)
        .execute(&t.pool)
        .await
        .unwrap();
    };
    assert_eq!(read("notes").await.unwrap(), "");
    row(r#"{"footer":"x"}"#).await;
    assert_eq!(read("notes").await.unwrap(), "x");
    assert!(read("other").await.is_err(), "not another module's to read");
    row("not json").await;
    assert!(read("notes").await.is_err());
    // The snapshot's other reads do not care.
    let mut other = modules.read("notes", &t.pool).await.unwrap();
    other.site().await.unwrap();
}

#[derive(Serialize, Deserialize, JsonSchema, Default)]
struct Elsewhere {
    footer: String,
}

impl karb_core::settings::SettingsGroup for Elsewhere {
    const GROUP: &'static str = "site";
    const LABEL: &'static str = "سایت";
}

#[tokio::test]
async fn a_module_cannot_take_a_group_not_named_for_it() {
    let m: Box<dyn Module> = Box::new(Notes {
        manifest: NOTES,
        entity: |m| m.settings::<Elsewhere>(),
    });
    let (_t, r) = try_build(vec![m], &Capabilities::default()).await;
    let msg = format!("{:#}", r.err().expect("must fail"));
    assert!(msg.contains("notes") && msg.contains("site"), "{msg}");
}

#[test]
#[should_panic(expected = "two settings groups named notes")]
fn two_groups_of_one_name_stop_the_start() {
    let mut registry = Registry::new();
    registry.register::<NoteSettings>();
    registry.register::<NoteSettings>();
}

async fn module_events(
    pool: &SqlitePool,
) -> Vec<(
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    String,
)> {
    sqlx::query_as(
        "SELECT entity_id, event, actor_kind, command, before, after, at
         FROM event_log WHERE entity_type = 'module' ORDER BY seq",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn boot_reconciliation_writes_event_log() {
    let sms = || Capabilities::default().with_sms(std::sync::Arc::new(FakeSms::default()));
    let (_dir, pool, _admin) = pool().await;
    rebuild(&pool, NEEDS_SMS, &sms()).await;
    let ev = module_events(&pool).await;
    assert_eq!(ev.len(), 1, "first install seeds once: {ev:?}");
    assert_eq!((ev[0].0.as_str(), ev[0].1.as_str()), ("notes", "enabled"));
    assert_eq!(ev[0].2.as_deref(), Some("system"));
    assert_eq!(ev[0].3, None);
    assert_eq!(ev[0].4, None);
    assert_eq!(ev[0].6, BOOT_AT, "time comes from the injected clock");
    rebuild(&pool, NEEDS_SMS, &sms()).await;
    assert_eq!(module_events(&pool).await.len(), 1, "no change, no event");
    rebuild(&pool, NEEDS_SMS, &Capabilities::default()).await;
    let ev = module_events(&pool).await;
    assert_eq!(ev.len(), 2, "auto-disable writes exactly one: {ev:?}");
    assert_eq!(ev[1].1, "disabled");
    let before: serde_json::Value = serde_json::from_str(ev[1].4.as_deref().unwrap()).unwrap();
    let after: serde_json::Value = serde_json::from_str(ev[1].5.as_deref().unwrap()).unwrap();
    assert_eq!(before, json!({"enabled": true, "reason": null}));
    assert_eq!(
        after,
        json!({"enabled": false, "reason": "capability.missing:sms"})
    );
    rebuild(&pool, NEEDS_SMS, &Capabilities::default()).await;
    assert_eq!(module_events(&pool).await.len(), 2, "no change, no event");
    rebuild(&pool, NEEDS_SMS, &sms()).await;
    let ev = module_events(&pool).await;
    assert_eq!(ev.len(), 3);
    assert_eq!(ev[2].1, "enabled");
    let v = karb_core::eventlog::verify(&pool).await.unwrap();
    assert_eq!(v.first_bad_seq, None);
}

#[tokio::test]
async fn an_entity_on_a_kernel_migration_table_fails_build() {
    // ("wallet", "hold") would map onto the kernel's `wallet_hold`.
    #[derive(Serialize, Deserialize, JsonSchema)]
    struct Hold {
        name: String,
    }
    impl Entity for Hold {
        const TYPE: &'static str = "hold";
        const LABEL: &'static str = "x";
        const LABEL_PLURAL: &'static str = "x";
        const TITLE_FIELD: &'static str = "name";
    }
    let m: Box<dyn Module> = Box::new(Notes {
        manifest: manifest_for("wallet"),
        entity: |m| m.entity::<Hold>(),
    });
    let (_t, r) = try_build(vec![m], &Capabilities::default()).await;
    let msg = format!("{:#}", r.err().expect("must fail"));
    assert!(
        msg.contains("reserved") && msg.contains("wallet_hold"),
        "{msg}"
    );
}

#[tokio::test]
async fn a_bad_retention_where_fails_build() {
    #[derive(Serialize, Deserialize, JsonSchema)]
    struct Bad {
        name: String,
    }
    impl Entity for Bad {
        const TYPE: &'static str = "bad";
        const LABEL: &'static str = "x";
        const LABEL_PLURAL: &'static str = "x";
        const TITLE_FIELD: &'static str = "name";
        const RETENTION_DAYS: Option<u32> = Some(30);
        const RETENTION_WHERE: Option<&'static str> = Some("t.no_such_column < ?1");
    }
    let m: Box<dyn Module> = Box::new(Notes {
        manifest: manifest_for("notes"),
        entity: |m| m.entity::<Bad>(),
    });
    let (_t, r) = try_build(vec![m], &Capabilities::default()).await;
    let msg = format!("{:#}", r.err().expect("must fail"));
    assert!(msg.contains("RETENTION_WHERE"), "{msg}");
}

// App mounts (ADR 0027).

fn mounting(manifest: &'static str, entity: fn(&mut ModuleBuilder)) -> Box<dyn Module> {
    Box::new(Notes { manifest, entity })
}

const OTHER: &str = r#"
id = "other"
version = "0.1.0"
label = "x"
kernel = ">=0.1"
"#;

async fn mount_error(modules: Vec<Box<dyn Module>>) -> String {
    let (_t, r) = try_build(modules, &Capabilities::default()).await;
    format!("{:#}", r.err().expect("boot should fail"))
}

fn nothing(_: &mut Read, _: PageInput) -> PageFuture<'_> {
    Box::pin(async { Ok(json!({})) })
}

fn mount_tool(m: &mut ModuleBuilder) {
    m.app_mount(AppMount { prefix: "tool" });
}

#[tokio::test]
async fn app_mount_is_listed() {
    let (_t, r) = try_build(vec![mounting(NOTES, mount_tool)], &Capabilities::default()).await;
    let mounts = r.unwrap().app_mounts();
    let listed: Vec<_> = mounts.iter().map(|(m, a)| (m.as_str(), a.prefix)).collect();
    assert_eq!(listed, [("notes", "tool")]);
}

#[tokio::test]
async fn app_mount_on_reserved_prefix_stops_boot() {
    let e = mount_error(vec![mounting(NOTES, |m| {
        m.app_mount(AppMount { prefix: "admin" })
    })])
    .await;
    assert!(e.contains("/admin") && e.contains("reserved"), "{e}");
    let e = mount_error(vec![mounting(NOTES, |m| {
        m.app_mount(AppMount { prefix: "a/b" })
    })])
    .await;
    assert!(e.contains("a/b"), "{e}");
}

#[tokio::test]
async fn app_mount_clashing_with_public_page_stops_boot() {
    let page = |m: &mut ModuleBuilder| {
        m.address(PublicPage {
            path: "/tool",
            load: nothing,
            template: "other/x.html",
            intake: None,
        });
        m.templates(&[("other/x.html", "")]);
    };
    // Either order of registration.
    for modules in [
        vec![mounting(NOTES, mount_tool), mounting(OTHER, page)],
        vec![mounting(OTHER, page), mounting(NOTES, mount_tool)],
        vec![mounting(NOTES, mount_tool), mounting(OTHER, mount_tool)],
    ] {
        let e = mount_error(modules).await;
        assert!(e.contains("/tool") && e.contains("claimed"), "{e}");
    }
    // Nor may one module both mount an address and serve a page on it.
    let e = mount_error(vec![mounting(OTHER, |m| {
        m.address(PublicPage {
            path: "/tool",
            load: nothing,
            template: "other/x.html",
            intake: None,
        });
        m.templates(&[("other/x.html", "")]);
        mount_tool(m);
    })])
    .await;
    assert!(e.contains("claimed"), "{e}");
}

#[tokio::test]
async fn page_slug_cannot_take_app_prefix() {
    let (t, r) = try_build_beside(
        vec![Box::new(SiteModule)],
        vec![mounting(NOTES, mount_tool)],
        &Capabilities::default(),
    )
    .await;
    r.unwrap();
    let page = json!({"data": {"slug": "tool", "title": "x", "published": true,
        "doc": {"sections": []}}});
    let err = t
        .commands
        .run(&t.admin, "page.create", page)
        .await
        .unwrap_err();
    match err {
        CommandError::Invalid(f) => assert!(
            f.codes
                .iter()
                .any(|(p, c)| p == "/data/slug" && c == "slug"),
            "{f:?}"
        ),
        other => panic!("{other:?}"),
    }
}

const TICK: JobDecl = JobDecl {
    name: "t.tick",
    command: "t.tick",
    every: std::time::Duration::from_secs(60),
    perms: &["t:system"],
    lane: karb_core::sdk::Lane::Default,
};

fn declare_tick(m: &mut ModuleBuilder) {
    m.job(TICK);
}

#[tokio::test]
async fn a_module_declares_a_job_and_the_registry_lists_it() {
    let (_t, r) = try_build(
        vec![mounting(manifest_for("t"), declare_tick)],
        &Capabilities::default(),
    )
    .await;
    assert_eq!(r.unwrap().jobs(), [("t".to_owned(), TICK)]);
}

#[tokio::test]
async fn a_switched_off_module_still_lists_its_job() {
    let (t, r) = try_build(
        vec![mounting(manifest_for("t"), declare_tick)],
        &Capabilities::default(),
    )
    .await;
    let r = r.unwrap();
    t.commands
        .run(
            &t.admin,
            "modules.set_enabled",
            json!({"module": "t", "enabled": false}),
        )
        .await
        .unwrap();
    assert!(!r.is_enabled("t"));
    assert_eq!(r.jobs().len(), 1);
}

struct FakeSource {
    name: &'static str,
}

#[async_trait::async_trait]
impl karb_core::sdk::InboxSource for FakeSource {
    fn name(&self) -> &'static str {
        self.name
    }
    async fn waiting(&self, _: &Ctx, _: u32) -> anyhow::Result<Vec<karb_core::sdk::InboxItem>> {
        Ok(vec![karb_core::sdk::InboxItem {
            source: self.name,
            id: "1".into(),
            summary: "waiting".into(),
            created_at: BOOT_AT.into(),
            expires_at: None,
            href: "/t",
            approve: None,
            reject: None,
            detail: json!({}),
        }])
    }
    async fn count(&self) -> anyhow::Result<u64> {
        Ok(1)
    }
}

fn declare_source(m: &mut ModuleBuilder) {
    m.waiting(|_db| karb_core::owner_work::Waits::decisions(FakeSource { name: "t_source" }));
}

#[tokio::test]
async fn a_module_declares_an_inbox_source() {
    let (t, r) = try_build(
        vec![mounting(manifest_for("t"), declare_source)],
        &Capabilities::default(),
    )
    .await;
    let sources = r.unwrap().inbox_sources();
    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].name(), "t_source");
    assert_eq!(sources[0].waiting(&t.admin, 10).await.unwrap().len(), 1);
    assert_eq!(sources[0].count().await.unwrap(), 1);
}

#[tokio::test]
async fn a_disabled_modules_source_is_left_out() {
    let (t, r) = try_build(
        vec![mounting(manifest_for("t"), declare_source)],
        &Capabilities::default(),
    )
    .await;
    let sources = r.unwrap().inbox_sources();
    t.commands
        .run(
            &t.admin,
            "modules.set_enabled",
            json!({"module": "t", "enabled": false}),
        )
        .await
        .unwrap();
    assert!(sources[0].waiting(&t.admin, 10).await.unwrap().is_empty());
    assert_eq!(sources[0].count().await.unwrap(), 0);
}

struct Says {
    read: &'static str,
}

#[async_trait::async_trait]
impl karb_core::sdk::WaitingCounts for Says {
    fn rights(&self) -> &[&'static str] {
        std::slice::from_ref(&self.read)
    }

    async fn counts(&self, _day: &str) -> anyhow::Result<Vec<karb_core::sdk::WaitingCount>> {
        Ok(vec![karb_core::sdk::WaitingCount {
            count: 0,
            late: 0,
            oldest: None,
            noun: "t.n",
            short: "t.n",
            late_word: "",
            optional: false,
            href: "admin/t",
            read: self.read,
        }])
    }
}

#[async_trait::async_trait]
impl karb_core::sdk::Readiness for Says {
    async fn missing(&self) -> anyhow::Result<karb_core::sdk::Missing> {
        Ok(karb_core::sdk::Missing::Nothing)
    }
}

fn says_a_right_nothing_asks_for(m: &mut ModuleBuilder) {
    m.waiting(|_db| karb_core::sdk::Waits::counts(Says { read: "nope:read" }));
}

#[tokio::test]
async fn a_waiting_count_with_an_unknown_right_stops_the_boot_and_names_the_module() {
    let (t, r) = try_build(
        vec![mounting(manifest_for("t"), says_a_right_nothing_asks_for)],
        &Capabilities::default(),
    )
    .await;
    let checked = r.unwrap().check_waiting_rights(&t.commands);
    let e = format!("{:#}", checked.expect_err("the start must stop"));
    assert!(
        e.contains("module t:") && e.contains("\"nope:read\""),
        "{e}"
    );
}

fn says_what_it_lacks_twice(m: &mut ModuleBuilder) {
    m.readiness(|_db| Says { read: "" });
    m.readiness(|_db| Says { read: "" });
}

#[tokio::test]
async fn what_a_module_lacks_is_said_once() {
    let (_t, r) = try_build(
        vec![mounting(manifest_for("t"), says_what_it_lacks_twice)],
        &Capabilities::default(),
    )
    .await;
    let e = format!("{:#}", r.err().expect("the boot must stop"));
    assert!(e.contains("says what it lacks twice"), "{e}");
}

fn says_a_right_of_its_own_records(m: &mut ModuleBuilder) {
    m.entity::<Note>();
    m.waiting(|_db| karb_core::sdk::Waits::counts(Says { read: "note:read" }));
}

#[tokio::test]
async fn a_waiting_count_with_the_modules_own_right_boots() {
    let (t, r) = try_build(
        vec![mounting(NOTES, says_a_right_of_its_own_records)],
        &Capabilities::default(),
    )
    .await;
    let modules = r.unwrap();
    modules.check_waiting_rights(&t.commands).unwrap();
    assert_eq!(modules.waiting_counts().len(), 1);
}

#[tokio::test]
async fn a_module_that_says_its_counts_twice_stops_boot() {
    let e = mount_error(vec![mounting(NOTES, |m| {
        m.waiting(|_| karb_core::sdk::Waits::counts(Says { read: "note:read" }));
        m.waiting(|_| karb_core::sdk::Waits::counts(Says { read: "note:read" }));
    })])
    .await;
    assert!(e.contains("notes") && e.contains("counts twice"), "{e}");
}

/// Its counting must not run at the start.
struct CountedOnAsking;

#[async_trait::async_trait]
impl karb_core::sdk::WaitingCounts for CountedOnAsking {
    fn rights(&self) -> &[&'static str] {
        &["note:read"]
    }

    async fn counts(&self, _day: &str) -> anyhow::Result<Vec<karb_core::sdk::WaitingCount>> {
        panic!("counted at start")
    }
}

#[tokio::test]
async fn the_start_counts_nothing() {
    let (t, r) = try_build(
        vec![mounting(NOTES, |m| {
            m.entity::<Note>();
            m.waiting(|_| karb_core::sdk::Waits::counts(CountedOnAsking));
        })],
        &Capabilities::default(),
    )
    .await;
    r.unwrap().check_waiting_rights(&t.commands).unwrap();
}

/// Nothing is entitled: every module is locked.
struct Closed;

#[async_trait::async_trait]
impl Entitlements for Closed {
    fn entitled(&self, _: &str) -> Entitled {
        Entitled::No {
            unit: "month".to_owned(),
            expired: true,
        }
    }
}

/// The site a built-in part starts on: it lacks the part's capability, has
/// paid for nothing, and an older release left it switched off.
#[tokio::test]
async fn a_built_in_part_is_switched_off_by_nothing() {
    let (_dir, pool, admin) = pool().await;
    let old = "('notes', 0, NULL, '2026-11-01T08:00:00.000Z')";
    let sql =
        format!("INSERT INTO site_modules (module, enabled, reason, updated_at) VALUES {old}");
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .execute(&pool)
        .await
        .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let r = ModuleRegistry::build_gated(
        vec![notes(NEEDS_SMS)],
        vec![],
        pool.clone(),
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        clock(),
        ids(),
        karb_core::events::Bus::new(),
        Arc::new(Closed),
    )
    .await
    .unwrap();
    assert!(r.is_built_in("notes") && r.is_enabled("notes") && !r.withheld("notes"));
    let note = json!({"data": {"title": "x"}});
    commands.run(&admin, "note.create", note).await.unwrap();
    assert!(r.list()[0].get("locked").is_none());

    // No key: refused both ways, as a module that is not there.
    for enabled in [false, true] {
        let input = json!({"module": "notes", "enabled": enabled});
        let e = commands.run(&admin, "modules.set_enabled", input).await;
        assert!(matches!(e, Err(CommandError::ModuleUnknown)), "{e:?}");
    }
    assert!(r.is_enabled("notes"));

    // The old row stands as it was, and no event says anything was switched.
    let row: (i64, Option<String>, String) =
        sqlx::query_as("SELECT enabled, reason, updated_at FROM site_modules")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(row, (0, None, "2026-11-01T08:00:00.000Z".to_owned()));
    let events: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE entity_type = 'module'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(events, 0);
}

/// The place in the host's lists says it, not the manifest: the same module
/// among the modules has a switch, a row and a price.
#[tokio::test]
async fn a_module_cannot_call_itself_built_in() {
    let (t, r) = try_build(vec![notes(NOTES)], &Capabilities::default()).await;
    assert!(!r.unwrap().is_built_in("notes"));
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM site_modules")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(rows, 1);
    let claims =
        "id = \"notes\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\nbuilt_in = true";
    let (_t, r) = try_build(vec![notes(claims)], &Capabilities::default()).await;
    assert!(format!("{:#}", r.err().unwrap()).contains("built_in"));
    let (_t, r) = try_build_beside(
        vec![notes(NOTES)],
        vec![notes(NOTES)],
        &Capabilities::default(),
    )
    .await;
    assert!(format!("{:#}", r.err().unwrap()).contains("duplicate module id"));
}

/// The list is read for the records: a built-in part without any is not there.
#[tokio::test]
async fn a_built_in_part_without_records_is_not_listed() {
    let bare = Box::new(Notes {
        manifest: "id = \"bare\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"",
        entity: |_| {},
    });
    let (_t, r) =
        try_build_beside(vec![bare, notes(NOTES)], vec![], &Capabilities::default()).await;
    let list = r.unwrap().list();
    let ids: Vec<_> = list.as_array().unwrap().iter().map(|m| &m["id"]).collect();
    assert_eq!(ids, ["notes"]);
}

/// A manifest gives a ready role only its module's own rights, and only to
/// one of the three.
#[tokio::test]
async fn a_manifest_gives_a_ready_role_only_its_own_rights() {
    const OWN: &str = "id = \"notes\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n[roles]\nsecretary = [\"note:read\"]\n";
    const OTHERS: &str = "id = \"notes\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n[roles]\nsecretary = [\"lead:read\"]\n";
    const NEW_ROLE: &str = "id = \"notes\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n[roles]\nhelper = [\"note:read\"]\n";
    let (_t, r) = try_build(vec![notes(OWN)], &Capabilities::default()).await;
    let roles = r.expect("its own right").ready_roles();
    assert!(roles["secretary"].contains("note:read"), "{roles:?}");
    assert!(roles["orders"].is_empty());
    for (manifest, says) in [
        (OTHERS, "not a right of its own"),
        (NEW_ROLE, "is no ready role"),
    ] {
        let (_t, r) = try_build(vec![notes(manifest)], &Capabilities::default()).await;
        let said = format!("{:#}", r.err().expect("must fail"));
        assert!(said.contains(says), "{said}");
    }
}
