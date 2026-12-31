//! A record hook writes its module's side tables on the record's own
//! transaction.

use karb_core::auth::create_user;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::jobs::{Lane, Once};
use karb_core::module::{Capabilities, Module, ModuleBuilder, ModuleRegistry};
use karb_core::module_db::Db;
use karb_core::sdk::{Column, Entity, Find, RecordHook, SideTable, anyhow};
use karb_core::{db, policy::RolePolicy, settings::Registry};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::{Arc, Mutex};

fn marks() -> SideTable {
    SideTable::new("rec_mark")
        .key("id", Column::Id)
        .required("step", Column::Number)
        .kept_for_ever("a test's")
}

fn others() -> SideTable {
    SideTable::new("other_mark")
        .key("id", Column::Id)
        .kept_for_ever("a test's")
}

fn seen() -> SideTable {
    SideTable::new("rec_seen")
        .key("id", Column::Id)
        .kept_for_ever("a test's")
        .unlogged("what a test saw")
}

/// A second type of the module.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Place {
    name: String,
}

impl Entity for Place {
    const TYPE: &'static str = "place";
    const LABEL: &'static str = "جا";
    const LABEL_PLURAL: &'static str = "جاها";
    const TITLE_FIELD: &'static str = "name";
}

fn remind(id: &str) -> Once<'static> {
    static INPUT: Value = Value::Null;
    Once {
        key: format!("note:{id}").leak(),
        command: "rec.nothing",
        input: &INPUT,
        perms: &["rec:write"],
        at: "2027-01-01T00:00:00Z".parse().unwrap(),
        lane: Lane::Default,
        attempts: 1,
    }
}

/// The status of every job of `rec`.
async fn jobs(pool: &SqlitePool) -> Vec<String> {
    sqlx::query_scalar("SELECT status FROM job_once WHERE module = 'rec'")
        .fetch_all(pool)
        .await
        .unwrap()
}

/// `text` says what the hooks do.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Note {
    text: String,
}

impl Entity for Note {
    const TYPE: &'static str = "note";
    const LABEL: &'static str = "یادداشت";
    const LABEL_PLURAL: &'static str = "یادداشت‌ها";
    const TITLE_FIELD: &'static str = "text";
    const RETENTION_DAYS: Option<u32> = Some(30);

    async fn deleted(hook: &mut RecordHook<'_>, _: &Ctx, id: &str) -> anyhow::Result<()> {
        let row = hook
            .records()
            .find("note", &Find::all().eq("id", id))
            .await?;
        assert!(row.is_empty(), "the record is gone by now");
        if hook
            .row(&marks(), id)
            .await?
            .is_some_and(|r| r["step"] == 7)
        {
            anyhow::bail!("kept");
        }
        assert!(hook.cancel_key(&format!("note:{id}")).await?);
        hook.drop_rows(&marks(), &Find::all().eq("id", id)).await?;
        Ok(())
    }

    async fn created(
        hook: &mut RecordHook<'_>,
        _: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        if data["text"] == "foreign" {
            hook.add_row(&others(), id, &[]).await?;
        }
        let job = hook.at(remind(id)).await?;
        assert_eq!(hook.at(remind(id)).await?, job);
        assert!(hook.add_row(&marks(), id, &[("step", json!(1))]).await?);
        assert!(!hook.add_row(&marks(), id, &[("step", json!(9))]).await?);
        if data["text"] == "fails" {
            anyhow::bail!("no");
        }
        Ok(())
    }

    async fn updated(
        hook: &mut RecordHook<'_>,
        _: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        if data["text"] == "drop" {
            assert!(hook.cancel_key(&format!("note:{id}")).await?);
            assert!(!hook.cancel_key(&format!("note:{id}")).await?);
        }
        let was = hook.row(&marks(), id).await?.unwrap();
        assert_eq!(was["step"], 1);
        assert!(hook.set_row(&marks(), id, &[("step", json!(2))]).await?);
        let two = Find::all().eq("step", 2);
        assert_eq!(hook.rows(&marks(), &two).await?.len(), 1);
        assert_eq!(
            hook.set_rows(&marks(), &two, &[("step", json!(3))]).await?,
            1
        );
        if data["text"] == "drop" {
            let three = Find::all().eq("step", 3);
            assert_eq!(hook.drop_rows(&marks(), &three).await?, 1);
        }
        Ok(())
    }
}

struct Hand;

#[async_trait::async_trait]
impl Command for Hand {
    const NAME: &'static str = "rec.nothing";
    const DESCRIPTION: &'static str = "Nothing.";
    const PERMISSION: &'static str = "rec:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = Value;
    type Output = Value;
    async fn execute(&self, _: &Ctx, _: Value) -> Result<Value, CommandError> {
        Ok(Value::Null)
    }
}

struct Rec(Arc<Mutex<Option<Db>>>);

impl Module for Rec {
    fn manifest(&self) -> &'static str {
        "id = \"rec\"\nversion = \"0.1.0\"\nlabel = \"rec\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Note>();
        m.entity::<Place>();
        m.setup(marks());
        m.setup(seen());
        let out = self.0.clone();
        m.command_with(move |db| {
            *out.lock().unwrap() = Some(db.clone());
            Hand
        });
    }
}

async fn site() -> (
    tempfile::TempDir,
    Db,
    Ctx,
    SqlitePool,
    Commands,
    ModuleRegistry,
) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let password = format!("pw-{:016x}", rand::random::<u64>());
    let owner = create_user(&pool, "owner", &password, "admin")
        .await
        .unwrap();
    let out = Arc::new(Mutex::new(None));
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let registry = ModuleRegistry::build(
        vec![],
        vec![Box::new(Rec(out.clone()))],
        pool.clone(),
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        Default::default(),
    )
    .await
    .unwrap();
    let db = out.lock().unwrap().take().unwrap();
    (dir, db, Ctx::system(owner), pool, commands, registry)
}

async fn create(db: &Db, ctx: &Ctx, text: &str) -> Result<String, CommandError> {
    let mut tx = db.write("rec.fill").await.unwrap();
    let (id, _) = tx.create(ctx, "note", json!({ "text": text })).await?;
    tx.commit().await?;
    Ok(id)
}

async fn step(db: &Db, id: &str) -> Option<Value> {
    let mut read = db.read().await.unwrap();
    let row = read.row(&marks(), id).await.unwrap();
    row.map(|mut r| r["step"].take())
}

#[tokio::test]
async fn a_hook_writes_its_modules_side_rows_and_jobs() {
    let (_dir, db, ctx, pool, ..) = site().await;
    let id = create(&db, &ctx, "a").await.unwrap();
    assert_eq!(step(&db, &id).await, Some(json!(1)));
    for (version, text, then) in [(1, "b", Some(json!(3))), (2, "drop", None)] {
        // `updated` expects step 1 each time.
        let mut tx = db.write("rec.fill").await.unwrap();
        tx.set_row(&marks(), &id, &[("step", json!(1))])
            .await
            .unwrap();
        tx.update(&ctx, "note", &id, json!({ "text": text }), version)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        assert_eq!(step(&db, &id).await, then);
    }
    assert_eq!(jobs(&pool).await, ["cancelled"]);
}

#[tokio::test]
async fn a_hook_that_fails_leaves_no_row_job_or_record() {
    let (_dir, db, ctx, pool, ..) = site().await;
    assert!(create(&db, &ctx, "fails").await.is_err());
    let mut read = db.read().await.unwrap();
    assert!(read.rows(&marks(), &Find::all()).await.unwrap().is_empty());
    assert_eq!(read.records().count("note", &Find::all()).await.unwrap(), 0);
    assert!(jobs(&pool).await.is_empty());
}

#[tokio::test]
async fn a_hook_writes_only_what_its_module_declared() {
    let (_dir, db, ctx, ..) = site().await;
    let refused = create(&db, &ctx, "foreign").await.unwrap_err();
    assert!(format!("{refused:?}").contains("other_mark"), "{refused:?}");
}

/// Every way a record goes: `delete`, `erase` and the daily clean-up.
#[tokio::test]
async fn a_hook_runs_on_every_removal_and_may_refuse_it() {
    let (_dir, db, ctx, pool, commands, registry) = site().await;
    let kept = create(&db, &ctx, "k").await.unwrap();
    let gone = create(&db, &ctx, "a").await.unwrap();
    let erased = create(&db, &ctx, "b").await.unwrap();
    let old = create(&db, &ctx, "c").await.unwrap();
    let mut tx = db.write("rec.fill").await.unwrap();
    tx.set_row(&marks(), &kept, &[("step", json!(7))])
        .await
        .unwrap();
    tx.create(&ctx, "note", json!({"text": "z"})).await.unwrap();
    tx.commit().await.unwrap();

    let erase = |id: &str| commands.run(&ctx, "note.erase", json!({ "id": id }));
    assert!(erase(&kept).await.is_err());
    let mut tx = db.write("rec.drop").await.unwrap();
    assert!(tx.delete(&ctx, "note", &kept, 1).await.is_err());
    drop(tx);
    assert_eq!(step(&db, &kept).await, Some(json!(7)));
    assert!(jobs(&pool).await.iter().all(|s| s == "pending"));

    let mut tx = db.write("rec.drop").await.unwrap();
    tx.delete(&ctx, "note", &gone, 1).await.unwrap();
    tx.commit().await.unwrap();
    erase(&erased).await.unwrap();
    sqlx::query("UPDATE rec_note SET created_at = '2000-01-01T00:00:00.000Z' WHERE id = ?")
        .bind(&old)
        .execute(&pool)
        .await
        .unwrap();
    let defs = registry.retained_entities();
    let clock = Arc::new(karb_core::clock::SystemClock);
    let swept = karb_core::retention::sweep(&pool, &defs, clock)
        .await
        .unwrap();
    assert_eq!(swept.purged, 1);
    for id in [&gone, &erased, &old] {
        assert_eq!(step(&db, id).await, None);
    }
    let mut left = jobs(&pool).await;
    left.sort();
    assert_eq!(
        left,
        ["cancelled", "cancelled", "cancelled", "pending", "pending"]
    );
}

/// The same key in another module is another job.
#[tokio::test]
async fn a_hook_cancels_only_its_own_modules_job() {
    let (_dir, db, ctx, pool, ..) = site().await;
    let id = create(&db, &ctx, "a").await.unwrap();
    let key = format!("note:{id}");
    sqlx::query(
        "INSERT INTO job_once (id, module, key, command, input, perms, lane, run_at, attempts,
             max_attempts, status, created_at)
         SELECT 'x', 'other', key, command, input, perms, lane, run_at, attempts,
             max_attempts, status, created_at FROM job_once WHERE key = ?",
    )
    .bind(&key)
    .execute(&pool)
    .await
    .unwrap();
    let mut tx = db.write("rec.drop").await.unwrap();
    tx.delete(&ctx, "note", &id, 1).await.unwrap();
    tx.commit().await.unwrap();
    let other: String = sqlx::query_scalar("SELECT status FROM job_once WHERE module = 'other'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(other, "pending");
    assert_eq!(jobs(&pool).await, ["cancelled"]);
}

/// A pass gets the hook's handle: every type of the module to read, the
/// module's commands for a job, and no commit without an event.
#[tokio::test]
async fn a_transaction_gets_the_hooks_handle() {
    let (_dir, db, ctx, pool, ..) = site().await;
    let mut tx = db.write("rec.fill").await.unwrap();
    let (place, _) = tx
        .create(&ctx, "place", json!({"name": "a"}))
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let id = create(&db, &ctx, "a").await.unwrap();

    let mut tx = db.write("rec.pass").await.unwrap();
    let said = tx.hook(&ctx, "nope").err().unwrap().to_string();
    assert!(said.contains("nope"), "{said}");
    let mut hook = tx.hook(&ctx, "note").unwrap();
    let all = Find::all().eq("id", place.as_str());
    assert_eq!(hook.records().find("place", &all).await.unwrap().len(), 1);
    let mut foreign = remind("x");
    foreign.command = "other.nothing";
    let said = hook.at(foreign).await.unwrap_err().to_string();
    assert!(said.contains("other.nothing"), "{said}");
    assert!(hook.add_row(&seen(), &id, &[]).await.unwrap());
    // Unlogged in the transaction's own call, counted as any write in a hook's.
    assert!(tx.commit().await.is_err());

    let mut tx = db.write("rec.pass").await.unwrap();
    assert!(tx.add_row(&seen(), &id, &[]).await.unwrap());
    tx.commit().await.unwrap();
    assert_eq!(jobs(&pool).await, ["pending"]);
}
