use karb_core::auth::{ActorKind, create_user};
use karb_core::capability::FakeSms;
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::Entity;
use karb_core::module::{Capabilities, Module, ModuleBuilder, ModuleRegistry};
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
    let (dir, pool, admin) = pool().await;
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let mut settings = Registry::new();
    let r = ModuleRegistry::build(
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

#[tokio::test]
async fn module_settings_group_fails_build() {
    let m: Box<dyn Module> = Box::new(Notes {
        manifest: NOTES,
        entity: |m| m.settings::<NoteSettings>(),
    });
    let (_t, r) = try_build(vec![m], &Capabilities::default()).await;
    let msg = format!("{:#}", r.err().expect("must fail"));
    assert!(msg.contains("notes"), "{msg}");
    assert!(msg.contains("settings"), "{msg}");
    assert!(msg.contains("enablement"), "{msg}");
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
        m.public_page(PublicPage {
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
        m.public_page(PublicPage {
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
    let (t, r) = try_build(
        vec![Box::new(SiteModule), mounting(NOTES, mount_tool)],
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
    m.inbox_with(|_db| FakeSource { name: "t_source" });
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

/// Two modules; `extra` is the one a later build brings.
async fn boot_with(pool: &SqlitePool, extra: Option<&'static str>, caps: &Capabilities) -> T2 {
    let mut modules = vec![notes(NOTES)];
    if let Some(manifest) = extra {
        modules.push(Box::new(Notes {
            manifest,
            entity: |_| {},
        }));
    }
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let registry = ModuleRegistry::build(
        modules,
        pool.clone(),
        &mut Registry::new(),
        &mut commands,
        caps,
        clock(),
        ids(),
        karb_core::events::Bus::new(),
    )
    .await
    .unwrap();
    T2 { registry, commands }
}

struct T2 {
    registry: ModuleRegistry,
    commands: Commands,
}

async fn row(pool: &SqlitePool, module: &str) -> (i64, Option<String>) {
    sqlx::query_as("SELECT enabled, reason FROM site_modules WHERE module = ?")
        .bind(module)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// `(event, after)` of one module's rows in the log.
async fn events_of(pool: &SqlitePool, module: &str) -> Vec<(String, String)> {
    let all = module_events(pool).await.into_iter();
    all.filter(|e| e.0 == module)
        .map(|e| (e.1, e.5.expect("a module event says its new state")))
        .collect()
}

const OFF_NEW: (i64, Option<&str>) = (0, Some("new"));

fn shown(row: &(i64, Option<String>)) -> (i64, Option<&str>) {
    (row.0, row.1.as_deref())
}

#[tokio::test]
async fn a_new_site_starts_with_every_module_on() {
    let (_dir, pool, _admin) = pool().await;
    let s = boot_with(&pool, Some(manifest_for("extra")), &Capabilities::default()).await;
    assert!(s.registry.is_enabled("notes") && s.registry.is_enabled("extra"));
    assert_eq!(shown(&row(&pool, "extra").await), (1, None));
}

#[tokio::test]
async fn a_module_an_older_site_never_had_starts_off_and_stays_off() {
    let (_dir, pool, _admin) = pool().await;
    boot_with(&pool, None, &Capabilities::default()).await;
    let s = boot_with(&pool, Some(manifest_for("extra")), &Capabilities::default()).await;
    assert!(s.registry.is_enabled("notes"), "what was on stays on");
    assert!(!s.registry.is_enabled("extra"));
    assert_eq!(s.registry.list()[1]["reason"], "new");
    assert_eq!(shown(&row(&pool, "extra").await), OFF_NEW);
    let events = events_of(&pool, "extra").await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].0, "disabled");
    let after: serde_json::Value = serde_json::from_str(&events[0].1).unwrap();
    assert_eq!(after, json!({"enabled": false, "reason": "new"}));

    let s = boot_with(&pool, Some(manifest_for("extra")), &Capabilities::default()).await;
    assert!(
        !s.registry.is_enabled("extra"),
        "a second start changes nothing"
    );
    assert_eq!(shown(&row(&pool, "extra").await), OFF_NEW);
    assert_eq!(events_of(&pool, "extra").await.len(), 1);
}

#[tokio::test]
async fn a_new_module_switched_on_by_hand_stays_on() {
    let (_dir, pool, admin) = pool().await;
    boot_with(&pool, None, &Capabilities::default()).await;
    let s = boot_with(&pool, Some(manifest_for("extra")), &Capabilities::default()).await;
    s.commands
        .run(
            &admin,
            "modules.set_enabled",
            json!({"module": "extra", "enabled": true}),
        )
        .await
        .unwrap();
    assert!(s.registry.is_enabled("extra"));
    let s = boot_with(&pool, Some(manifest_for("extra")), &Capabilities::default()).await;
    assert!(s.registry.is_enabled("extra"));
    assert_eq!(shown(&row(&pool, "extra").await), (1, None));
}

#[tokio::test]
async fn a_new_module_that_lacks_a_capability_is_not_switched_on_when_it_arrives() {
    let (_dir, pool, _admin) = pool().await;
    let needs: &'static str = "id = \"extra\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\nrequires = [\"sms\"]\n";
    boot_with(&pool, None, &Capabilities::default()).await;
    boot_with(&pool, Some(needs), &Capabilities::default()).await;
    assert_eq!(shown(&row(&pool, "extra").await), OFF_NEW);
    boot_with(&pool, Some(needs), &Capabilities::default()).await;
    assert_eq!(shown(&row(&pool, "extra").await), OFF_NEW);
    let caps = Capabilities::default().with_sms(Arc::new(FakeSms::default()));
    let s = boot_with(&pool, Some(needs), &caps).await;
    assert!(!s.registry.is_enabled("extra"));
    assert_eq!(shown(&row(&pool, "extra").await), OFF_NEW);
}
