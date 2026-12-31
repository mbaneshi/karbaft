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
        m.setup(marks());
        let out = self.0.clone();
        m.command_with(move |db| {
            *out.lock().unwrap() = Some(db.clone());
            Hand
        });
    }
}

async fn site() -> (tempfile::TempDir, Db, Ctx, SqlitePool) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let password = format!("pw-{:016x}", rand::random::<u64>());
    let owner = create_user(&pool, "owner", &password, "admin")
        .await
        .unwrap();
    let out = Arc::new(Mutex::new(None));
    ModuleRegistry::build(
        vec![],
        vec![Box::new(Rec(out.clone()))],
        pool.clone(),
        &mut Registry::new(),
        &mut Commands::new(Arc::new(RolePolicy)),
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        Default::default(),
    )
    .await
    .unwrap();
    let db = out.lock().unwrap().take().unwrap();
    (dir, db, Ctx::system(owner), pool)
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
    let (_dir, db, ctx, pool) = site().await;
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
    let (_dir, db, ctx, pool) = site().await;
    assert!(create(&db, &ctx, "fails").await.is_err());
    let mut read = db.read().await.unwrap();
    assert!(read.rows(&marks(), &Find::all()).await.unwrap().is_empty());
    assert_eq!(read.records().count("note", &Find::all()).await.unwrap(), 0);
    assert!(jobs(&pool).await.is_empty());
}

#[tokio::test]
async fn a_hook_writes_only_what_its_module_declared() {
    let (_dir, db, ctx, _) = site().await;
    let refused = create(&db, &ctx, "foreign").await.unwrap_err();
    assert!(format!("{refused:?}").contains("other_mark"), "{refused:?}");
}
