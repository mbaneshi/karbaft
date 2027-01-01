//! What a module can and cannot do today, as one honest test (the kernel
//! contract page, step 3). The module is defined inside this file: it names
//! no table of its own and touches no file of the server, so the test shows
//! what adding a module needs from the server (nothing), not from a real
//! module's wiring.
//!
//! The life of a module on a site: add it, switch it on, write a record,
//! restart, switch it off, remove it from the build. Each step is asserted.
//! The step that does not pass yet, a new version of a module that changes its
//! own tables, is kept below, ignored, with its reason (#605: module schemas
//! have no versions).

use karb_core::{
    auth::{Actor, create_user},
    capability::Capabilities,
    config::Config,
    ctx::Ctx,
    entity::Entity,
    module::Module,
    sdk::ModuleBuilder,
};
use karb_server::app::{AppState, build_app_with, build_state};
use karb_site::SiteModule;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::Path;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Note {
    title: String,
}

impl Entity for Note {
    const TYPE: &'static str = "note";
    const LABEL: &'static str = "یادداشت";
    const LABEL_PLURAL: &'static str = "یادداشت‌ها";
    const TITLE_FIELD: &'static str = "title";
    const INTAKE_FIELDS: &'static [&'static str] = &["title"];
}

/// Version 1: one entity and nothing else.
struct Toy;

impl Module for Toy {
    fn manifest(&self) -> &'static str {
        "id = \"toy\"\nversion = \"0.1.0\"\nlabel = \"toy\"\nkernel = \">=0.0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Note>();
        m.setup("CREATE TABLE IF NOT EXISTS toy_extra (id TEXT PRIMARY KEY)");
    }
}

/// Version 2: the same module, and its own table has one more column.
struct ToyV2;

impl Module for ToyV2 {
    fn manifest(&self) -> &'static str {
        "id = \"toy\"\nversion = \"0.2.0\"\nlabel = \"toy\"\nkernel = \">=0.0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Note>();
        m.setup("CREATE TABLE IF NOT EXISTS toy_extra (id TEXT PRIMARY KEY, note TEXT)");
    }
}

/// Starts the site on `data` with the given modules (the site module is
/// always there, as in the real program). Starting again on the same folder
/// is a restart.
async fn start(data: &Path, modules: Vec<Box<dyn Module>>) -> AppState {
    let mut all: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    all.extend(modules);
    let (_app, state) = build_app_with(
        Config::minimal(data.to_path_buf()),
        all,
        Capabilities::default(),
    )
    .await
    .expect("the site starts");
    state
}

async fn count(state: &AppState, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql)
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

fn visitor() -> Ctx {
    Ctx::system(Actor::visitor(vec!["note:intake".to_owned()]))
}

#[tokio::test]
async fn a_module_lives_through_add_write_restart_off_and_remove() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");

    // 1. Add it: the site starts with the module, and it is switched on.
    let state = start(&data, vec![Box::new(Toy)]).await;
    assert!(
        state.modules.entity("note").is_some(),
        "the entity is known"
    );
    assert!(state.modules.is_enabled("toy"), "a new module starts on");
    let admin = Ctx::system(
        create_user(&state.pool, "admin", "pw-toy-module-12345", "admin")
            .await
            .unwrap(),
    );

    // 2. Write: a visitor's intake creates one record, through the command door.
    state
        .commands
        .run(
            &visitor(),
            "note.intake",
            json!({"data": {"title": "first"}}),
        )
        .await
        .expect("the intake command writes");
    assert_eq!(count(&state, "SELECT COUNT(*) FROM toy_note").await, 1);
    drop(state);

    // 3. Restart: the same folder, the same module; the record and the switch are still there.
    let state = start(&data, vec![Box::new(Toy)]).await;
    assert!(state.modules.is_enabled("toy"));
    assert_eq!(count(&state, "SELECT COUNT(*) FROM toy_note").await, 1);

    // 4. Switch it off: its intake door closes, the data stays.
    state
        .commands
        .run(
            &admin,
            "modules.set_enabled",
            json!({"module": "toy", "enabled": false}),
        )
        .await
        .unwrap();
    assert!(!state.modules.is_enabled("toy"));
    assert!(
        !state
            .modules
            .intake_perms()
            .contains(&"note:intake".to_owned()),
        "a disabled module takes no intake"
    );
    assert_eq!(count(&state, "SELECT COUNT(*) FROM toy_note").await, 1);
    drop(state);

    // The owner's switch survives a restart.
    let state = start(&data, vec![Box::new(Toy)]).await;
    assert!(!state.modules.is_enabled("toy"), "off stays off");
    drop(state);

    // 5. Remove it from the build: the site starts without it, and the data is
    //    still in the file (nothing deletes a customer's rows because a build
    //    stopped carrying a module).
    let state = start(&data, vec![]).await;
    assert!(state.modules.entity("note").is_none(), "the entity is gone");
    assert_eq!(count(&state, "SELECT COUNT(*) FROM toy_note").await, 1);
}

/// Today a module's own table is made by `CREATE TABLE IF NOT EXISTS` on every
/// start, so a version that adds a column finds the old table and never gets
/// it. The test says what a safe upgrade must do; it fails until module
/// schemas have versions.
#[tokio::test]
#[ignore = "#605: module schemas have no versions, so a new version cannot change its own tables"]
async fn a_new_module_version_can_change_its_own_table() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let state = start(&data, vec![Box::new(Toy)]).await;
    drop(state);

    let state = start(&data, vec![Box::new(ToyV2)]).await;
    let has_column = count(
        &state,
        "SELECT COUNT(*) FROM pragma_table_info('toy_extra') WHERE name = 'note'",
    )
    .await;
    assert_eq!(
        has_column, 1,
        "version 2 should have its column after the upgrade"
    );
}

// ------------------------------------------- what waits, told by the module

use karb_core::sdk::{Missing, Readiness, WaitingCount, WaitingCounts};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// How often the switched-off toy was asked what waits.
static ASKED: AtomicUsize = AtomicUsize::new(0);

/// A module that says one thing waits and one setup step is missing, through
/// `WaitingCounts` and `Readiness` alone: no line of the server names it.
struct Waits;

struct WaitsWork;

#[async_trait::async_trait]
impl WaitingCounts for WaitsWork {
    fn rights(&self) -> &[&'static str] {
        &["job:read"]
    }

    async fn counts(&self, _day: &str) -> anyhow::Result<Vec<WaitingCount>> {
        Ok(vec![WaitingCount {
            count: 1,
            late: 0,
            oldest: None,
            noun: "waits.new",
            short: "waits.new_short",
            late_word: "",
            optional: false,
            href: "admin/toy",
            read: "job:read",
        }])
    }
}

#[async_trait::async_trait]
impl Readiness for WaitsWork {
    async fn missing(&self) -> anyhow::Result<Missing> {
        Ok(Missing::Step("/toy/start"))
    }
}

impl Module for Waits {
    fn manifest(&self) -> &'static str {
        "id = \"waits\"\nversion = \"0.1.0\"\nlabel = \"waits\"\nkernel = \">=0.0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.waiting(|_db| karb_core::sdk::Waits::counts(WaitsWork));
        m.readiness(|_db| WaitsWork);
        m.wording(WAITS_WORDS);
    }
}

/// The toy's words: its brief line names keys, and the server says them.
const WAITS_WORDS: &[(&str, &[(&str, &str)])] = &[(
    "fa",
    &[
        ("waits.new", "چیز تازهٔ آزمایشی"),
        ("waits.new_short", "چیز تازه"),
    ],
)];

/// A module whose count always fails.
struct Broken;

struct BrokenWork;

#[async_trait::async_trait]
impl WaitingCounts for BrokenWork {
    fn rights(&self) -> &[&'static str] {
        &[]
    }

    async fn counts(&self, _day: &str) -> anyhow::Result<Vec<WaitingCount>> {
        anyhow::bail!("this toy cannot be read")
    }
}

impl Module for Broken {
    fn manifest(&self) -> &'static str {
        "id = \"broken\"\nversion = \"0.1.0\"\nlabel = \"broken\"\nkernel = \">=0.0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.waiting(|_db| karb_core::sdk::Waits::counts(BrokenWork));
    }
}

/// A module that only counts how often it is asked.
struct Counted;

struct CountedWork;

#[async_trait::async_trait]
impl WaitingCounts for CountedWork {
    fn rights(&self) -> &[&'static str] {
        &[]
    }

    async fn counts(&self, _day: &str) -> anyhow::Result<Vec<WaitingCount>> {
        ASKED.fetch_add(1, Ordering::SeqCst);
        Ok(Vec::new())
    }
}

impl Module for Counted {
    fn manifest(&self) -> &'static str {
        "id = \"counted\"\nversion = \"0.1.0\"\nlabel = \"counted\"\nkernel = \">=0.0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.waiting(|_db| karb_core::sdk::Waits::counts(CountedWork));
    }
}

/// How often the counting of [`AtStart`] was called.
static COUNTED_AT_START: AtomicUsize = AtomicUsize::new(0);

/// A module that is on and has a right to name, for the start to read.
struct AtStart;

struct AtStartWork;

#[async_trait::async_trait]
impl WaitingCounts for AtStartWork {
    fn rights(&self) -> &[&'static str] {
        &[]
    }

    async fn counts(&self, _day: &str) -> anyhow::Result<Vec<WaitingCount>> {
        COUNTED_AT_START.fetch_add(1, Ordering::SeqCst);
        Ok(Vec::new())
    }
}

impl Module for AtStart {
    fn manifest(&self) -> &'static str {
        "id = \"atstart\"\nversion = \"0.1.0\"\nlabel = \"atstart\"\nkernel = \">=0.0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.waiting(|_db| karb_core::sdk::Waits::counts(AtStartWork));
    }
}

#[tokio::test]
async fn the_start_of_a_site_counts_no_module() {
    let dir = tempfile::tempdir().unwrap();
    let (config, all, caps) = brief_parts(dir.path(), vec![Box::new(AtStart)]);
    let (_app, state) = build_app_with(config, all, caps)
        .await
        .expect("the site starts");
    switch_the_brief_on(&state).await;
    assert!(state.modules.is_enabled("atstart"));
    assert_eq!(COUNTED_AT_START.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn a_module_behind_one_that_cannot_be_read_still_reaches_the_brief() {
    let dir = tempfile::tempdir().unwrap();
    let state = brief_site(dir.path(), vec![Box::new(Broken), Box::new(Waits)]).await;
    let text = the_brief(&state).await;
    assert!(text.contains("۱ چیز تازهٔ آزمایشی"), "{text}");
    assert_eq!(text.matches("بخشی خوانده نشد").count(), 1, "{text}");
}

/// 08:00 on 2026-12-23 in Tehran.
const EIGHT: &str = "2026-12-23T04:30:00Z";

fn owner_at(now: &str) -> Ctx {
    Ctx {
        clock: Arc::new(karb_core::clock::FixedClock(now.parse().unwrap())),
        ..Ctx::system(Actor {
            sub: "owner-1".into(),
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind: karb_core::auth::ActorKind::Human,
        })
    }
}

fn brief_parts(
    data: &Path,
    modules: Vec<Box<dyn Module>>,
) -> (Config, Vec<Box<dyn Module>>, Capabilities) {
    let mut all: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    all.extend(modules);
    let caps = Capabilities::default()
        .with_messenger(Arc::new(karb_core::capability::FakeMessenger::default()));
    (Config::minimal(data.to_path_buf()), all, caps)
}

/// No background jobs: `outbox.send` runs every 5 s by the real clock and
/// drops a brief of an earlier day, which the one of [`EIGHT`] always is.
async fn brief_site(data: &Path, modules: Vec<Box<dyn Module>>) -> AppState {
    let (config, all, caps) = brief_parts(data, modules);
    let state = build_state(config, all, caps)
        .await
        .expect("the site is built");
    switch_the_brief_on(&state).await;
    state
}

async fn switch_the_brief_on(state: &AppState) {
    for (group, value) in [
        ("notify", json!({"bale_chat_id": "777"})),
        (
            "brief",
            json!({"enabled": true, "hour": 8, "quiet_line": false}),
        ),
    ] {
        state
            .commands
            .run(
                &owner_at(EIGHT),
                "settings.update",
                json!({"group": group, "version": 0, "value": value}),
            )
            .await
            .unwrap();
    }
}

async fn the_brief(state: &AppState) -> String {
    state
        .commands
        .run(&owner_at(EIGHT), "brief.send", json!({}))
        .await
        .unwrap();
    sqlx::query_scalar("SELECT body FROM outbox WHERE body LIKE 'گزارش صبح%' ORDER BY rowid DESC")
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_new_module_reaches_the_brief_and_the_setup_list_with_no_server_change() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    // The site's price list sells it, so the setup check asks it.
    {
        let pool = karb_core::db::open(&data).await.unwrap();
        let list = karb_core::wallet::PriceList {
            units: vec![karb_core::wallet::UnitPrice {
                capability: "feature:module:waits".into(),
                unit: "30d".into(),
                rial_per_unit: 1_000,
            }],
            ..karb_core::wallet::PriceList::default()
        };
        let ctx = Ctx::system(Actor::system());
        karb_core::wallet::set_prices(&karb_core::wallet::WalletCtx::new(&pool, &ctx), &list)
            .await
            .unwrap();
        pool.close().await;
    }
    let state = brief_site(&data, vec![Box::new(Waits)]).await;
    // Sold modules start locked: the operator grants it, as a purchase would.
    state
        .commands
        .run(
            &Ctx::system(Actor::job(&["entitlement:grant"])),
            "entitlement.grant",
            json!({"feature": "module:waits"}),
        )
        .await
        .unwrap();
    assert!(state.modules.is_enabled("waits"));
    let text = the_brief(&state).await;
    assert!(text.contains("۱ چیز تازهٔ آزمایشی"), "{text}");
    assert!(text.contains("admin/toy"), "{text}");
    let mut list = state.modules.list();
    karb_server::readiness::describe(&state, &mut list).await;
    let waits = list
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == "waits")
        .unwrap()
        .clone();
    assert_eq!(waits["setup"], json!({"path": "/toy/start"}));
}

#[tokio::test]
async fn a_module_that_cannot_be_read_costs_only_its_own_line() {
    let dir = tempfile::tempdir().unwrap();
    let state = brief_site(dir.path(), vec![Box::new(Waits), Box::new(Broken)]).await;
    let text = the_brief(&state).await;
    assert!(text.contains("۱ چیز تازهٔ آزمایشی"), "{text}");
    assert_eq!(text.matches("بخشی خوانده نشد").count(), 1, "{text}");
}

#[tokio::test]
async fn a_switched_off_module_is_not_asked() {
    let dir = tempfile::tempdir().unwrap();
    let state = brief_site(dir.path(), vec![Box::new(Counted)]).await;
    state
        .commands
        .run(
            &owner_at(EIGHT),
            "modules.set_enabled",
            json!({"module": "counted", "enabled": false}),
        )
        .await
        .unwrap();
    let before = ASKED.load(Ordering::SeqCst);
    state
        .commands
        .run(&owner_at(EIGHT), "brief.send", json!({}))
        .await
        .unwrap();
    assert_eq!(
        ASKED.load(Ordering::SeqCst),
        before,
        "a switched-off module was asked"
    );
}
