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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    note: Option<String>,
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

/// A second table, an ordinary one.
fn plain() -> SideTable {
    SideTable::new("rec_plain")
        .key("id", Column::Id)
        .kept_for_ever("a test's")
}

struct Rec(Arc<Mutex<Option<Db>>>, SideTable);

impl Module for Rec {
    fn manifest(&self) -> &'static str {
        "id = \"rec\"\nversion = \"0.1.0\"\nlabel = \"rec\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Thing>();
        m.setup(self.1.clone());
        m.setup(plain());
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
    let db = start(&pool, table).await?;
    Ok((dir, pool, db, Ctx::system(owner)))
}

async fn start(pool: &SqlitePool, table: SideTable) -> anyhow::Result<Db> {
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
    Ok(db)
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
    assert!(!tx.set_row(&t, &id, &[("at", json!(AT))]).await.unwrap());
    assert!(tx.add_row(&t, &id, &[("at", json!(AT))]).await.unwrap());
    let later = "2027-01-01T00:00:00+00:00";
    assert!(!tx.add_row(&t, &id, &[("at", json!(later))]).await.unwrap());
    assert_eq!(
        tx.row(&t, &id).await.unwrap(),
        Some(json!({"at": AT, "by": null}))
    );
    assert!(
        tx.set_row(&t, &id, &[("by", json!("job:one"))])
            .await
            .unwrap()
    );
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
    assert!(
        tx.add_row(&mark(), "x", &[("at", json!(AT))])
            .await
            .unwrap()
    );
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
    assert!(
        tx.add_row(&mark(), &id, &[("at", json!(AT))])
            .await
            .unwrap()
    );
    tx.commit().await.unwrap();
    let mut tx = db.write("rec.quiet").await.unwrap();
    assert!(
        tx.set_row(&mark(), &id, &[("by", json!("job:one"))])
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
        ("two words", vec![("at", json!(AT))]),
        ("", vec![("at", json!(AT))]),
        (long.as_str(), vec![("at", json!(AT))]),
        ("x", vec![]),
        ("x", vec![("at", json!("yesterday"))]),
        ("x", vec![("at", json!(AT)), ("by", json!("a free note"))]),
        ("x", vec![("at", json!(AT)), ("note", json!("n"))]),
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
            tx.set_row(&other, "x", &[("data", json!("{}"))])
                .await
                .is_err(),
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

fn days() -> SideTable {
    SideTable::new("rec_day")
        .key("host", Column::Id)
        .key("day", Column::Day)
        .required("hits", Column::Number)
        .optional("up", Column::Flag)
        .optional("state", Column::Word(&["new", "done"]))
        .optional("mark", Column::Hash)
        .unique(&["host", "hits"])
        .kept_for_ever("a test")
}

#[tokio::test]
async fn rows_under_several_key_columns_are_listed_set_and_dropped() {
    let (_dir, _pool, db, owner) = build(days()).await.unwrap();
    let mut tx = db.write("rec.fill").await.unwrap();
    let t = days();
    let today = chrono::Utc::now().date_naive();
    let day = |back: u64| json!((today - chrono::Days::new(back)).to_string());
    for (host, back, n) in [("b", 1, 2), ("a", 1, 1), ("a", 2, 9)] {
        let values = [("day", day(back)), ("hits", json!(n))];
        assert!(tx.add_row(&t, host, &values).await.unwrap());
        assert!(!tx.add_row(&t, host, &values).await.unwrap(), "once");
    }
    let hits = |rows: Vec<Value>| rows.iter().map(|r| r["hits"].clone()).collect::<Vec<_>>();
    // Equal ones come by the key columns, in the same direction.
    let all = tx.rows(&t, &Find::all()).await.unwrap();
    assert_eq!(hits(all), [json!(9), json!(1), json!(2)]);
    let top = Find::all().ge("hits", 2).order_by("hits").descending();
    let top = tx.rows(&t, &top.limit(1)).await.unwrap();
    assert_eq!(hits(top), [json!(9)]);

    let done = [("state", json!("done"))];
    let of_a = Find::all().eq("host", "a").eq("up", true);
    assert_eq!(tx.set_rows(&t, &of_a, &done).await.unwrap(), 0, "none yet");
    let of_a = Find::all().eq("host", "a");
    assert_eq!(tx.set_rows(&t, &of_a, &done).await.unwrap(), 2);
    let found = Find::all().eq("state", "done");
    assert_eq!(tx.rows(&t, &found).await.unwrap().len(), 2);
    for refused in [Find::all(), Find::all().eq("host", "a").limit(1)] {
        assert!(
            tx.set_rows(&t, &refused, &done).await.is_err(),
            "{refused:?}"
        );
    }
    let moved = [("host", json!("c"))];
    assert!(tx.set_rows(&t, &of_a, &moved).await.is_err(), "a key stays");
    let one = Find::all().eq("host", "b");
    for (column, bad) in [
        ("hits", json!(1.5)),
        ("hits", json!("1")),
        ("hits", Value::Null),
        ("up", json!(1)),
        ("state", json!("half")),
        ("state", json!("")),
        ("mark", json!("a b")),
    ] {
        let mut values = vec![("day", day(9)), ("hits", json!(5))];
        values.retain(|v| v.0 != column);
        values.push((column, bad));
        let refused = tx.add_row(&t, "c", &values).await;
        assert!(refused.is_err(), "{values:?}");
    }
    // Without a condition nothing goes.
    assert!(tx.drop_rows(&t, &Find::all()).await.is_err());
    let limited = Find::all().eq("host", "a").limit(1);
    assert!(tx.drop_rows(&t, &limited).await.is_err());
    let no_day = [("hits", json!(1))];
    assert!(tx.add_row(&t, "c", &no_day).await.is_err(), "no day");
    assert!(tx.row(&t, "a").await.is_err(), "one key is not enough");
    let down = [("up", json!(false))];
    assert!(tx.set_row(&t, "a", &down).await.is_err(), "nor to set");
    assert!(tx.rows(&t, &Find::all().eq("nope", 1)).await.is_err());
    assert!(tx.rows(&t, &Find::all().order_by("nope")).await.is_err());
    assert_eq!(tx.drop_rows(&t, &one).await.unwrap(), 1);
    let all_a = Find::all().eq("host", "a");
    assert_eq!(tx.drop_rows(&t, &all_a).await.unwrap(), 2);

    tx.create(&owner, "thing", json!({"phone": "0912"}))
        .await
        .unwrap();
    tx.commit().await.unwrap();
}

#[tokio::test]
async fn a_table_says_how_long_its_rows_stay() {
    let base = || SideTable::new("rec_mark").key("thing", Column::Id);
    let kept = base().kept_for_ever("the list of kinds");
    assert!(build(kept).await.is_ok());
    let two = || base().key("day", Column::Day);
    let four = two().key("a", Column::Id).key("b", Column::Id);
    let nobody = Column::Machine {
        max: 9,
        made_by: "",
    };
    for (why, table) in [
        ("no reason", base().kept_for_ever("")),
        ("two keys go with no record", two().goes_with("thing")),
        ("four keys", four.kept_for_ever("x")),
        (
            "text from nobody",
            base().optional("note", nobody).kept_for_ever("x"),
        ),
    ] {
        assert!(build(table).await.is_err(), "{why}");
    }
}

/// A site's table made earlier, however it was written, is taken when it means
/// what is declared, and stops the start when it does not.
#[tokio::test]
async fn the_table_a_site_has_must_agree_with_the_declaration() {
    let declared = || {
        SideTable::new("rec_mark")
            .key("thing", Column::Id)
            .required("n", Column::Number)
            .optional("by", Column::Id)
            .unique(&["n", "by"])
            .kept_for_ever("a test")
    };
    const KEY: &str = "thing text primary key";
    let cases = [
        (
            "",
            "by text, n integer not null, thing text primary key, unique(n, by)".to_owned(),
        ),
        ("column by", format!("{KEY}, n integer not null")),
        (
            "column n",
            format!("{KEY}, n text not null, by text, unique(n, by)"),
        ),
        (
            "column n",
            format!("{KEY}, n integer, by text, unique(n, by)"),
        ),
        (
            "column thing",
            "thing text, n integer not null, by text, unique(n, by)".to_owned(),
        ),
        (
            "",
            format!("{KEY}, n integer not null, by text, more text, unique(n, by)"),
        ),
        (
            "",
            format!(
                "{KEY}, n integer not null, by text, more text not null default '', unique(n, by)"
            ),
        ),
        (
            "column more",
            format!("{KEY}, n integer not null, by text, more text not null, unique(n, by)"),
        ),
        (
            "unique (n,by)",
            format!("{KEY}, n integer not null, by text"),
        ),
        (
            "unique (by)",
            format!("{KEY}, n integer not null, by text unique, unique(n, by)"),
        ),
    ];
    for (named, columns) in cases {
        let dir = tempfile::tempdir().unwrap();
        let pool = db::open(dir.path()).await.unwrap();
        let ddl = format!("create table rec_mark({columns})");
        let made = sqlx::query(sqlx::AssertSqlSafe(ddl)).execute(&pool).await;
        made.unwrap();
        match start(&pool, declared()).await {
            Ok(_) => assert_eq!(named, "", "{columns} was taken"),
            Err(e) => {
                let said = format!("{e:#}");
                assert!(
                    !named.is_empty() && said.contains(named),
                    "{columns}: {said}"
                );
            }
        }
    }
}

fn quiet() -> SideTable {
    mark().unlogged("a claim: who does the work now")
}

#[tokio::test]
async fn an_unlogged_table_commits_without_an_event() {
    let (_dir, pool, db, _owner) = build(quiet()).await.unwrap();
    let t = quiet();
    let mut tx = db.write("rec.claim").await.unwrap();
    assert!(tx.add_row(&t, "x", &[("at", json!(AT))]).await.unwrap());
    assert!(!tx.add_row(&t, "x", &[("at", json!(AT))]).await.unwrap());
    tx.commit().await.unwrap();

    // Taking it back only while nobody finished it: the number says whether.
    let free = Find::all().eq("thing", "x").empty("by");
    let mut tx = db.write("rec.claim").await.unwrap();
    let by = [("by", json!("job:one"))];
    assert_eq!(tx.set_rows(&t, &free, &by).await.unwrap(), 1);
    assert_eq!(tx.set_rows(&t, &free, &by).await.unwrap(), 0);
    assert_eq!(tx.drop_rows(&t, &free).await.unwrap(), 0);
    tx.commit().await.unwrap();

    let mut tx = db.write("rec.claim").await.unwrap();
    let mine = Find::all().eq("thing", "x");
    assert_eq!(tx.drop_rows(&t, &mine).await.unwrap(), 1);
    tx.commit().await.unwrap();
    let events: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE command = ?")
        .bind("rec.claim")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(events, 0);
}

#[tokio::test]
async fn any_other_change_beside_it_still_asks_for_an_event() {
    let (_dir, pool, db, _owner) = build(quiet()).await.unwrap();
    sqlx::query("CREATE TABLE rec_loose (n INTEGER)")
        .execute(&pool)
        .await
        .unwrap();
    let mut tx = db.write("rec.claim").await.unwrap();
    assert!(
        tx.add_row(&quiet(), "x", &[("at", json!(AT))])
            .await
            .unwrap()
    );
    sqlx::query("INSERT INTO rec_loose (n) VALUES (1)")
        .execute(tx.conn())
        .await
        .unwrap();
    let refused = tx.commit().await.unwrap_err();
    assert!(format!("{refused:?}").contains("logged no event"));
    let mut read = db.read().await.unwrap();
    assert_eq!(read.row(&quiet(), "x").await.unwrap(), None, "all of it");
}

#[tokio::test]
async fn what_needs_no_event_is_what_the_module_declared_at_start() {
    let (_dir, _pool, db, _owner) = build(mark()).await.unwrap();
    let mut tx = db.write("rec.claim").await.unwrap();
    assert!(
        tx.add_row(&quiet(), "x", &[("at", json!(AT))])
            .await
            .unwrap()
    );
    let refused = tx.commit().await.unwrap_err();
    assert!(format!("{refused:?}").contains("logged no event"));
}

#[tokio::test]
async fn an_unlogged_table_says_why() {
    let refused = build(mark().unlogged("")).await.err().expect("no start");
    assert!(format!("{refused:#}").contains("need no event"));
}

#[tokio::test]
async fn a_record_without_the_field_or_with_null_is_empty() {
    let (_dir, _pool, db, owner) = build(mark()).await.unwrap();
    let mut tx = db.write("rec.fill").await.unwrap();
    tx.create(&owner, "thing", json!({"phone": "0912"}))
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let mut read = db.read().await.unwrap();
    let mut records = read.records();
    let none = records
        .find("thing", &Find::all().empty("phone"))
        .await
        .unwrap();
    assert!(none.is_empty(), "a text is something");
    let one = records
        .find("thing", &Find::all().empty("note").eq("phone", "0912"))
        .await
        .unwrap();
    assert_eq!(one.len(), 1);
}

#[tokio::test]
async fn a_side_call_is_checked_against_the_starts_declaration() {
    let (_dir, pool, db, _owner) = build(mark()).await.unwrap();
    // The same name, other columns and kinds: only the name counts.
    let other = SideTable::new("rec_mark")
        .key("thing", Column::Id)
        .required(
            "at",
            Column::Machine {
                max: 200,
                made_by: "a test",
            },
        )
        .optional(
            "by",
            Column::Machine {
                max: 200,
                made_by: "a test",
            },
        )
        .goes_with("thing");
    let mut tx = db.write("rec.other").await.unwrap();
    let words = json!("not a moment, not an id");
    assert!(
        tx.add_row(&other, "x", &[("at", words.clone())])
            .await
            .is_err()
    );
    let good = [("at", json!(AT))];
    assert!(tx.add_row(&other, "x", &good).await.unwrap());
    assert!(tx.set_row(&other, "x", &[("by", words)]).await.is_err());
    drop(tx);
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM rec_mark")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}

#[tokio::test]
async fn a_trigger_that_writes_elsewhere_asks_for_an_event() {
    let (_dir, pool, db, _owner) = build(quiet()).await.unwrap();
    for sql in [
        "CREATE TABLE rec_loose (n INTEGER)",
        "CREATE TRIGGER rec_mark_loose AFTER INSERT ON rec_mark \
         BEGIN INSERT INTO rec_loose (n) VALUES (1); END",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    let mut tx = db.write("rec.claim").await.unwrap();
    let good = [("at", json!(AT))];
    assert!(tx.add_row(&quiet(), "x", &good).await.unwrap());
    let refused = tx.commit().await.unwrap_err();
    assert!(format!("{refused:?}").contains("logged no event"));
}

#[tokio::test]
async fn an_ordinary_table_beside_an_unlogged_one_asks_for_an_event() {
    let (_dir, _pool, db, _owner) = build(quiet()).await.unwrap();
    let mut tx = db.write("rec.claim").await.unwrap();
    let good = [("at", json!(AT))];
    assert!(tx.add_row(&quiet(), "x", &good).await.unwrap());
    assert!(tx.add_row(&plain(), "y", &[]).await.unwrap());
    let refused = tx.commit().await.unwrap_err();
    assert!(format!("{refused:?}").contains("logged no event"));
    let mut read = db.read().await.unwrap();
    assert_eq!(read.row(&quiet(), "x").await.unwrap(), None);
}

#[tokio::test]
async fn a_table_declared_twice_stops_the_boot() {
    let refused = build(plain()).await.err().expect("no start");
    assert!(
        format!("{refused:#}").contains("declared twice"),
        "{refused:#}"
    );
}

#[tokio::test]
async fn a_key_that_is_a_number_takes_rows() {
    let numbered = || {
        SideTable::new("rec_mark")
            .key("number", Column::Number)
            .required("at", Column::Moment)
            .kept_for_ever("a test's")
    };
    let (_dir, _pool, db, _owner) = build(numbered()).await.unwrap();
    let mut tx = db.write("rec.fill").await.unwrap();
    let t = numbered();
    let at = [("at", json!(AT))];
    assert!(tx.add_row(&t, "7", &at).await.unwrap());
    assert!(!tx.add_row(&t, "7", &at).await.unwrap());
    assert!(tx.set_row(&t, "7", &at).await.unwrap());
    assert_eq!(tx.row(&t, "7").await.unwrap(), Some(json!({"at": AT})));
    assert!(tx.add_row(&t, "seven", &at).await.is_err());
}
