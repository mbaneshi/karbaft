//! EXPERIMENT (issue #719): `faq` and `aliases`, unchanged, on a store that
//! is not SQLite. Tests named `gap_*` pass when the thing does NOT work.

use async_trait::async_trait;
use karb_core::auth::{Actor, create_user};
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::entity::port::{Logged, Records, RecordsTx, Row};
use karb_core::entity::{Entity, EntityDef, EntityStore, crud_commands};
use karb_core::events::Bus;
use karb_core::policy::RolePolicy;
use karb_module_aliases::{Alias, SETUP, lookup};
use karb_module_faq::FaqItem;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{SqliteConnection, SqlitePool};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::{Mutex, OwnedMutexGuard};

#[derive(Clone, Default)]
struct State {
    tables: BTreeMap<String, BTreeMap<String, Row>>,
    events: Vec<Logged>,
}

/// In memory, one writer at a time; a write works on a copy and replaces the
/// state on commit.
#[derive(Clone, Default)]
struct Memory(Arc<Mutex<State>>);

struct MemoryTx {
    live: OwnedMutexGuard<State>,
    staged: State,
}

fn scan(s: &State, table: &str) -> Vec<Row> {
    s.tables
        .get(table)
        .map(|t| t.values().cloned().collect())
        .unwrap_or_default()
}

#[async_trait]
impl Records for Memory {
    async fn begin(&self) -> anyhow::Result<Box<dyn RecordsTx>> {
        let live = self.0.clone().lock_owned().await;
        let staged = live.clone();
        Ok(Box::new(MemoryTx { live, staged }))
    }
    async fn get(&self, table: &str, id: &str) -> anyhow::Result<Option<Row>> {
        let s = self.0.lock().await;
        Ok(s.tables.get(table).and_then(|t| t.get(id)).cloned())
    }
    async fn scan(&self, table: &str) -> anyhow::Result<Vec<Row>> {
        Ok(scan(&*self.0.lock().await, table))
    }
}

#[async_trait]
impl RecordsTx for MemoryTx {
    async fn get(&mut self, table: &str, id: &str) -> anyhow::Result<Option<Row>> {
        Ok(self.staged.tables.get(table).and_then(|t| t.get(id)).cloned())
    }
    async fn scan(&mut self, table: &str) -> anyhow::Result<Vec<Row>> {
        Ok(scan(&self.staged, table))
    }
    async fn put(&mut self, table: &str, row: Row) -> anyhow::Result<()> {
        let t = self.staged.tables.entry(table.to_owned()).or_default();
        t.insert(row.id.clone(), row);
        Ok(())
    }
    async fn remove(&mut self, table: &str, id: &str) -> anyhow::Result<()> {
        if let Some(t) = self.staged.tables.get_mut(table) {
            t.remove(id);
        }
        Ok(())
    }
    async fn append(&mut self, event: Logged) -> anyhow::Result<()> {
        self.staged.events.push(event);
        Ok(())
    }
    async fn commit(mut self: Box<Self>) -> anyhow::Result<()> {
        *self.live = std::mem::take(&mut self.staged);
        Ok(())
    }
}

/// `faq` declares no hooks, so this record stands in to show them running.
/// Its hook writes a side row in SQLite and can be told to fail at once or at
/// the side transaction's commit.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Probe {
    mode: String,
}

impl Entity for Probe {
    const TYPE: &'static str = "probe";
    const LABEL: &'static str = "probe";
    const LABEL_PLURAL: &'static str = "probes";
    const TITLE_FIELD: &'static str = "mode";
    async fn on_created(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        sqlx::query("INSERT INTO probe_side (id) VALUES (?)")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        match data["mode"].as_str() {
            Some("hook_fails") => anyhow::bail!("hook refused"),
            // A deferred foreign key is checked at COMMIT, not here.
            Some("commit_fails") => {
                sqlx::query("INSERT INTO probe_child (parent) VALUES ('nobody')")
                    .execute(&mut *tx)
                    .await?;
            }
            _ => {}
        }
        Ok(())
    }
}

struct Site {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    memory: Memory,
    store: EntityStore,
    commands: Commands,
    ctx: Ctx,
}

fn defs() -> [EntityDef; 3] {
    [
        EntityDef::of::<FaqItem>("faq"),
        EntityDef::of::<Alias>("aliases"),
        EntityDef::of::<Probe>("probe"),
    ]
}

async fn site() -> Site {
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let password = uuid::Uuid::new_v4().to_string();
    let owner: Actor = create_user(&pool, "owner", &password, "admin")
        .await
        .unwrap();
    // What boot does for these modules on SQLite: tables, then module DDL.
    let sqlite = EntityStore::new(pool.clone(), Bus::new());
    for def in defs() {
        sqlite.ensure_table(&def).await.unwrap();
    }
    for sql in [
        SETUP,
        "CREATE TABLE probe_side (id TEXT PRIMARY KEY)",
        "CREATE TABLE probe_child (parent TEXT REFERENCES probe_side(id) DEFERRABLE INITIALLY DEFERRED)",
    ] {
        sqlx::raw_sql(sql).execute(&pool).await.unwrap();
    }
    let memory = Memory::default();
    let store = EntityStore::with_records(pool.clone(), Bus::new(), Arc::new(memory.clone()));
    let mut commands = Commands::new(Arc::new(RolePolicy));
    for def in defs() {
        for c in crud_commands(Arc::new(def), store.clone()) {
            commands.register_erased(c);
        }
    }
    Site {
        _dir: dir,
        pool,
        memory,
        store,
        commands,
        ctx: Ctx::system(owner),
    }
}

impl Site {
    async fn run(&self, name: &str, input: Value) -> Result<Value, CommandError> {
        self.commands.run(&self.ctx, name, input).await
    }
    async fn count(&self, table: &str) -> i64 {
        let sql = format!("SELECT COUNT(*) FROM {table}");
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }
    async fn events(&self) -> Vec<String> {
        let s = self.memory.0.lock().await;
        s.events.iter().map(|e| e.event.clone()).collect()
    }
    async fn rows(&self, table: &str) -> usize {
        scan(&*self.memory.0.lock().await, table).len()
    }
}

fn faq(question: &str) -> Value {
    json!({"question": question, "answer": "a", "position": 1, "published": true})
}

#[tokio::test]
async fn faq_create_update_list_read_delete() {
    let s = site().await;
    let [def, ..] = defs();
    let before = s.count("event_log").await;
    let a = s.run("faq_item.create", json!({"data": faq("first")})).await.unwrap();
    let id = a["id"].as_str().unwrap();
    s.run("faq_item.create", json!({"data": faq("second")})).await.unwrap();
    s.run("faq_item.update", json!({"id": id, "version": 1, "data": faq("changed")}))
        .await
        .unwrap();
    let got = s.store.get(&def, id).await.unwrap().unwrap();
    assert_eq!((&got["version"], &got["data"]["question"]), (&json!(2), &json!("changed")));
    let page = s.store.list(&def, None, None, 1).await.unwrap();
    assert_eq!(page["items"][0]["data"]["question"], "second");
    let next = page["next"].as_str().unwrap();
    let page = s.store.list(&def, None, Some(next), 1).await.unwrap();
    assert_eq!(page["items"][0]["data"]["question"], "changed");
    let found = s.store.list(&def, Some("chang"), None, 10).await.unwrap();
    assert_eq!(found["items"].as_array().unwrap().len(), 1);
    let stale = s.run("faq_item.delete", json!({"id": id, "version": 1})).await;
    assert!(matches!(stale, Err(CommandError::EntityConflict { current: 2 })));
    s.run("faq_item.delete", json!({"id": id, "version": 2})).await.unwrap();
    assert!(s.store.get(&def, id).await.unwrap().is_none());
    assert_eq!(
        s.events().await,
        ["faq_item.created", "faq_item.created", "faq_item.updated", "faq_item.deleted"]
    );
    assert_eq!(s.memory.0.lock().await.events[2].after.as_ref().unwrap()["question"], "changed");
    assert_eq!(s.count("faq_faq_item").await, 0);
    assert_eq!(s.count("event_log").await, before);
}

#[tokio::test]
async fn a_hook_runs_and_a_failed_write_leaves_nothing() {
    let s = site().await;
    s.run("probe.create", json!({"data": {"mode": "ok"}})).await.unwrap();
    assert_eq!((s.rows("probe_probe").await, s.count("probe_side").await), (1, 1));
    // Fails after the record and the event were staged.
    let failed = s.run("probe.create", json!({"data": {"mode": "hook_fails"}})).await;
    assert!(failed.is_err());
    assert_eq!((s.rows("probe_probe").await, s.count("probe_side").await), (1, 1));
    assert_eq!(s.events().await, ["probe.created"]);
    let invalid = s.run("faq_item.create", json!({"data": faq("")})).await;
    assert!(matches!(invalid, Err(CommandError::Invalid(_))));
    assert_eq!(s.rows("faq_faq_item").await, 0);
}

#[tokio::test]
async fn gap_two_commits_are_not_one() {
    let s = site().await;
    let failed = s.run("probe.create", json!({"data": {"mode": "commit_fails"}})).await;
    assert!(failed.is_err(), "the caller is told the write failed");
    assert_eq!(s.rows("probe_probe").await, 1, "but the record stayed");
    assert_eq!(s.events().await, ["probe.created"], "and so did its event");
    assert_eq!(s.count("probe_side").await, 0, "and the hook's write did not");
}

#[tokio::test]
async fn gap_aliases_loses_uniqueness_and_lookup() {
    let s = site().await;
    let data = json!({"data": {"path": "/old", "kind": "page", "target": "about"}});
    s.run("alias.create", data.clone()).await.unwrap();
    s.run("alias.create", data).await.expect("the duplicate is accepted");
    assert_eq!(s.rows("aliases_alias").await, 2);
    assert_eq!(lookup(&s.pool, "/old").await, None, "the address answers 404");
}

/// Without the empty table that boot still made above, the hook's query and
/// the module's index fail outright instead of answering from nothing.
#[tokio::test]
async fn gap_aliases_needs_its_table() {
    let s = site().await;
    sqlx::raw_sql("DROP TABLE aliases_alias").execute(&s.pool).await.unwrap();
    let data = json!({"data": {"path": "/old", "kind": "page", "target": "about"}});
    let e = s.run("alias.create", data).await.unwrap_err();
    assert!(format!("{e:?}").contains("no such table"), "{e:?}");
    assert_eq!(s.rows("aliases_alias").await, 0);
    assert!(sqlx::raw_sql(SETUP).execute(&s.pool).await.is_err());
}

#[tokio::test]
async fn gap_what_still_reads_sqlite_sees_nothing() {
    let s = site().await;
    let [def, ..] = defs();
    let a = s.run("faq_item.create", json!({"data": faq("q")})).await.unwrap();
    let id = a["id"].as_str().unwrap();
    assert!(s.store.revisions(&def, id).await.unwrap().is_empty());
    let dry = s
        .commands
        .dry_run(&s.ctx, "faq_item.delete", json!({"id": id, "version": 1}))
        .await;
    assert!(matches!(dry, Err(CommandError::EntityNotFound)));
    let removed = s.store.remove(&s.ctx, &def, id, "purged", "retention").await.unwrap();
    assert!(!removed, "erase and retention find nothing to remove");
    assert_eq!(s.rows("faq_faq_item").await, 1);
}
