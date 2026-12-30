//! A declared side table: its rows are checked, reach only their own module,
//! count as no event, and go with their record.

use karb_core::auth::create_user;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::module::{Capabilities, Module, ModuleBuilder, ModuleRegistry};
use karb_core::module_db::Db;
use karb_core::sdk::{Column, Entity, Find, SideTable};
use karb_core::{db, policy::RolePolicy, settings::Registry};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::{Arc, Mutex};

#[derive(Serialize, Deserialize, JsonSchema)]
struct Thing {
    phone: String,
}

impl Entity for Thing {
    const TYPE: &'static str = "thing";
    const LABEL: &'static str = "چیز";
    const LABEL_PLURAL: &'static str = "چیزها";
    const TITLE_FIELD: &'static str = "phone";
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

fn mark() -> SideTable {
    SideTable::new("rec_mark")
        .key("thing", Column::Id)
        .required("at", Column::Moment)
        .optional("by", Column::Id)
        .goes_with("thing")
}

struct Rec(Arc<Mutex<Option<Db>>>, SideTable);

impl Module for Rec {
    fn manifest(&self) -> &'static str {
        "id = \"rec\"\nversion = \"0.1.0\"\nlabel = \"rec\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Thing>();
        m.setup(self.1.clone());
        let out = self.0.clone();
        m.command_with(move |db| {
            *out.lock().unwrap() = Some(db.clone());
            Hand
        });
    }
}

async fn build(table: SideTable) -> anyhow::Result<(tempfile::TempDir, SqlitePool, Db, Ctx)> {
    let dir = tempfile::tempdir()?;
    let pool = db::open(dir.path()).await?;
    let password = format!("pw-{:016x}", rand::random::<u64>());
    let owner = create_user(&pool, "owner", &password, "admin").await?;
    let out = Arc::new(Mutex::new(None));
    ModuleRegistry::build(
        vec![],
        vec![Box::new(Rec(out.clone(), table))],
        pool.clone(),
        &mut Registry::new(),
        &mut Commands::new(Arc::new(RolePolicy)),
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        Default::default(),
    )
    .await?;
    let db = out.lock().unwrap().take().unwrap();
    Ok((dir, pool, db, Ctx::system(owner)))
}

const AT: &str = "2026-01-02T03:04:05+00:00";

#[tokio::test]
async fn a_row_is_added_once_set_read_and_goes_with_its_record() {
    let (_dir, pool, db, owner) = build(mark()).await.unwrap();
    let mut tx = db.write("rec.fill").await.unwrap();
    let (id, _) = tx
        .create(&owner, "thing", json!({"phone": "0912"}))
        .await
        .unwrap();
    let t = mark();
    assert!(!tx.set_row(&t, &id, &[("at", AT)]).await.unwrap());
    assert!(tx.add_row(&t, &id, &[("at", AT)]).await.unwrap());
    let later = "2027-01-01T00:00:00+00:00";
    assert!(!tx.add_row(&t, &id, &[("at", later)]).await.unwrap());
    assert_eq!(
        tx.row(&t, &id).await.unwrap(),
        Some(json!({"at": AT, "by": null}))
    );
    assert!(tx.set_row(&t, &id, &[("by", "job:one")]).await.unwrap());
    tx.commit().await.unwrap();
    let mut read = db.read().await.unwrap();
    assert_eq!(
        read.row(&t, &id).await.unwrap(),
        Some(json!({"at": AT, "by": "job:one"}))
    );
    drop(read);

    let mut tx = db.write("rec.drop").await.unwrap();
    tx.delete(&owner, "thing", &id, 1).await.unwrap();
    assert_eq!(tx.row(&t, &id).await.unwrap(), None);
    tx.commit().await.unwrap();
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM rec_mark")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

#[tokio::test]
async fn a_side_write_is_no_event() {
    let (_dir, _pool, db, owner) = build(mark()).await.unwrap();
    let mut tx = db.write("rec.quiet").await.unwrap();
    assert!(tx.add_row(&mark(), "x", &[("at", AT)]).await.unwrap());
    let refused = tx.commit().await.unwrap_err();
    assert!(format!("{refused:?}").contains("logged no event"));
    let mut read = db.read().await.unwrap();
    assert_eq!(read.row(&mark(), "x").await.unwrap(), None);
    drop(read);

    let mut tx = db.write("rec.fill").await.unwrap();
    let (id, _) = tx
        .create(&owner, "thing", json!({"phone": "0912"}))
        .await
        .unwrap();
    assert!(tx.add_row(&mark(), &id, &[("at", AT)]).await.unwrap());
    tx.commit().await.unwrap();
    let mut tx = db.write("rec.quiet").await.unwrap();
    assert!(
        tx.set_row(&mark(), &id, &[("by", "job:one")])
            .await
            .unwrap()
    );
    let refused = tx.commit().await.unwrap_err();
    assert!(format!("{refused:?}").contains("logged no event"));
    let mut read = db.read().await.unwrap();
    assert_eq!(
        read.row(&mark(), &id).await.unwrap(),
        Some(json!({"at": AT, "by": null}))
    );
}

#[tokio::test]
async fn what_a_row_may_not_hold_and_which_table_may_not_be_reached() {
    let (_dir, _pool, db, _owner) = build(mark()).await.unwrap();
    let mut tx = db.write("rec.bad").await.unwrap();
    let t = mark();
    let long = "a".repeat(101);
    for (key, values) in [
        ("two words", vec![("at", AT)]),
        ("", vec![("at", AT)]),
        (long.as_str(), vec![("at", AT)]),
        ("x", vec![]),
        ("x", vec![("at", "yesterday")]),
        ("x", vec![("at", AT), ("by", "a free note")]),
        ("x", vec![("at", AT), ("note", "n")]),
    ] {
        assert!(
            tx.add_row(&t, key, &values).await.is_err(),
            "{key:?} {values:?}"
        );
    }
    assert!(tx.set_row(&t, "x", &[]).await.is_err(), "nothing to set");
    // A table named at run time, a record table among them, is not reached.
    for name in ["rec_thing", "rec_other", "users"] {
        let other = SideTable::new(name)
            .key("id", Column::Id)
            .optional("data", Column::Id)
            .goes_with("thing");
        assert!(tx.row(&other, "x").await.is_err(), "{name}");
        assert!(tx.add_row(&other, "x", &[]).await.is_err(), "{name}");
        assert!(
            tx.set_row(&other, "x", &[("data", "{}")]).await.is_err(),
            "{name}"
        );
    }
}

#[tokio::test]
async fn a_declaration_that_stops_the_boot() {
    let base = || SideTable::new("rec_mark").key("thing", Column::Id);
    for (why, table) in [
        ("no record", base()),
        ("unknown record", base().goes_with("secret")),
        ("no key", SideTable::new("rec_mark").goes_with("thing")),
        ("a later shape", base().goes_with("thing").shape(2)),
        (
            "a bad column",
            base().required("a b", Column::Id).goes_with("thing"),
        ),
        (
            "not the module's",
            SideTable::new("users")
                .key("id", Column::Id)
                .goes_with("thing"),
        ),
        (
            "a record table",
            SideTable::new("rec_thing")
                .key("id", Column::Id)
                .goes_with("thing"),
        ),
    ] {
        assert!(build(table).await.is_err(), "{why}");
    }
}

#[tokio::test]
async fn a_phone_number_is_found_however_it_is_spaced() {
    let (_dir, _pool, db, owner) = build(mark()).await.unwrap();
    let mut tx = db.write("rec.fill").await.unwrap();
    for phone in [
        "09120000000",
        "0912 000-0000",
        "+989120000000",
        "09120000001",
    ] {
        tx.create(&owner, "thing", json!({ "phone": phone }))
            .await
            .unwrap();
    }
    let found = Find::all().phone_ends("phone", "9120000000");
    assert_eq!(tx.records().count("thing", &found).await.unwrap(), 3);
    for bad in ["", "912%", "91 2", "_"] {
        let find = Find::all().phone_ends("phone", bad);
        assert!(tx.records().count("thing", &find).await.is_err(), "{bad:?}");
    }
    let unknown = Find::all().phone_ends("nope", "1");
    assert!(tx.records().count("thing", &unknown).await.is_err());
}
