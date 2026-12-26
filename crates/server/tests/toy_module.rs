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
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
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
