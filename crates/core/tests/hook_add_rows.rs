//! Many side rows in one statement: the number that comes back is all or
//! some, and what is written is what a row at a time writes.

use karb_core::auth::create_user;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::module::{Capabilities, Module, ModuleBuilder, ModuleRegistry};
use karb_core::module_db::Db;
use karb_core::sdk::{Column, Entity, RecordHook, SideTable, anyhow};
use karb_core::{db, policy::RolePolicy, settings::Registry};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, SqlitePool};
use std::sync::{Arc, Mutex};

type Row<'a> = (&'a str, Vec<(&'a str, Value)>);

/// The five-minute cells a stay takes.
fn cells() -> SideTable {
    SideTable::new("rec_cell")
        .key("room", Column::Id)
        .key("at", Column::Number)
        .required("stay", Column::Id)
        .kept_for_ever("a test's")
}

/// Every kind of column, each also empty.
fn kinds(name: &'static str) -> SideTable {
    SideTable::new(name)
        .key("id", Column::Id)
        .key("second", Column::Number)
        .optional("record", Column::Id)
        .optional("moment", Column::Moment)
        .optional("day", Column::Day)
        .optional("number", Column::Number)
        .optional("flag", Column::Flag)
        .optional("word", Column::Word(&["a", "ب"]))
        .optional("hash", Column::Hash)
        .optional("machine", TEXT)
        .kept_for_ever("a test's")
}

const TEXT: Column = Column::Machine {
    max: 99,
    made_by: "a test",
};

/// A stay takes the cells `from` to `until` of a room, all or none.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Stay {
    room: String,
    from: i64,
    until: i64,
}

impl Entity for Stay {
    const TYPE: &'static str = "stay";
    const LABEL: &'static str = "اقامت";
    const LABEL_PLURAL: &'static str = "اقامت‌ها";
    const TITLE_FIELD: &'static str = "room";

    async fn created(
        hook: &mut RecordHook<'_>,
        _: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        let room = data["room"].as_str().unwrap();
        let (from, until) = (data["from"].as_i64(), data["until"].as_i64());
        let cell = |at| (room, vec![("at", json!(at)), ("stay", json!(id))]);
        let rows: Vec<Row> = (from.unwrap()..until.unwrap()).map(cell).collect();
        let added = hook.add_rows(&cells(), &rows).await?;
        anyhow::ensure!(added == rows.len() as u64, "taken");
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
        m.entity::<Stay>();
        m.setup(cells());
        m.setup(kinds("rec_single"));
        m.setup(kinds("rec_many"));
        let out = self.0.clone();
        m.command_with(move |db| {
            *out.lock().unwrap() = Some(db.clone());
            Hand
        });
    }
}

async fn site() -> (tempfile::TempDir, SqlitePool, Db, Ctx) {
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
    (dir, pool, db, Ctx::system(owner))
}

async fn stay(db: &Db, ctx: &Ctx, from: i64, until: i64) -> Result<String, CommandError> {
    let mut tx = db.write("rec.fill").await.unwrap();
    let data = json!({"room": "r1", "from": from, "until": until});
    let (id, _) = tx.create(ctx, "stay", data).await?;
    tx.commit().await?;
    Ok(id)
}

async fn count(pool: &SqlitePool, table: &str) -> i64 {
    let sql = AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}"));
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

/// What `add_rows` answers, in a write that is not kept.
async fn added(db: &Db, ctx: &Ctx, t: &SideTable, rows: &[Row<'_>]) -> Result<u64, String> {
    let mut tx = db.write("rec.fill").await.unwrap();
    let mut hook = tx.hook(ctx, "stay").unwrap();
    let answer = hook.add_rows(t, rows).await;
    answer.map_err(|e| format!("{e:?}"))
}

#[tokio::test]
async fn one_taken_cell_leaves_no_record_and_no_other_cell() {
    let (_dir, pool, db, ctx) = site().await;
    let first = stay(&db, &ctx, 10, 20).await.unwrap();
    // Nine free cells and one taken: nine would be added.
    let refused = stay(&db, &ctx, 19, 29).await.unwrap_err();
    assert!(format!("{refused:?}").contains("taken"), "{refused:?}");
    assert_eq!(count(&pool, "rec_cell").await, 10);
    assert_eq!(count(&pool, "rec_stay").await, 1);
    let holders: Vec<String> = sqlx::query_scalar("SELECT DISTINCT stay FROM rec_cell")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(holders, [first]);
    stay(&db, &ctx, 20, 30).await.unwrap();
    assert_eq!(count(&pool, "rec_cell").await, 20);
}

#[tokio::test]
async fn the_number_is_what_was_added() {
    let (_dir, _pool, db, ctx) = site().await;
    stay(&db, &ctx, 1, 2).await.unwrap();
    let cell = |at: i64| ("r1", vec![("at", json!(at)), ("stay", json!("s"))]);
    let of = async |rows: &[Row]| added(&db, &ctx, &cells(), rows).await.unwrap();
    assert_eq!(of(&[]).await, 0);
    assert_eq!(of(&[cell(2), cell(3)]).await, 2);
    assert_eq!(of(&[cell(1), cell(2), cell(3)]).await, 2, "one is there");
    assert_eq!(of(&[cell(4), cell(4)]).await, 1, "two alike");
    let day: Vec<Row> = (100..5_000).map(cell).collect();
    assert_eq!(of(&day).await, 4_900);
}

#[tokio::test]
async fn rows_are_checked_as_one_is() {
    let (_dir, _pool, db, ctx) = site().await;
    let cell = |at: Value| ("r1", vec![("at", at), ("stay", json!("s"))]);
    let swapped = ("r1", vec![("stay", json!("s")), ("at", json!(2))]);
    let good = cell(json!(1));
    for (rows, why) in [
        (vec![good.clone(), cell(json!("2"))], "at: not of its kind"),
        (vec![good.clone(), cell(Value::Null)], "at: not of its kind"),
        (
            vec![good.clone(), ("r 1", good.1.clone())],
            "room: not of its kind",
        ),
        (
            vec![good.clone(), ("r1", vec![("at", json!(2))])],
            "stay is required",
        ),
        (vec![good.clone(), swapped], "unlike columns"),
        (
            vec![("r1", vec![("at", json!(2)), ("name", json!("x"))])],
            "no column \"name\"",
        ),
    ] {
        let answer = added(&db, &ctx, &cells(), &rows).await.unwrap_err();
        assert!(answer.contains(why), "{why}: {answer}");
    }
    let foreign = SideTable::new("other").key("id", Column::Id);
    let answer = added(&db, &ctx, &foreign, &[]).await.unwrap_err();
    assert!(answer.contains("not a declared table"), "{answer}");
}

#[tokio::test]
async fn many_rows_are_written_byte_for_byte_as_one_is() {
    let (_dir, pool, db, ctx) = site().await;
    let texts = [
        "",
        " ",
        "0",
        "007",
        "1e5",
        "-1.50",
        "true",
        "null",
        "[1]",
        "{\"a\":1}",
        "\"",
        "\\",
        "\\u0041",
        "a\nb\r\t",
        "\u{1}\u{1f}\u{7f}",
        "a\0b",
        "\0",
        "متن ۱۲",
        "👩‍⚕️",
        "\u{2028}\u{feff}",
        "'; --",
    ];
    let numbers = [0, -1, 1 << 53, (1 << 53) + 1, i64::MAX, i64::MIN];
    let mut values: Vec<(&str, Value)> = Vec::new();
    values.extend(texts.iter().map(|t| ("machine", json!(t))));
    values.extend(numbers.iter().map(|n| ("number", json!(n))));
    values.extend([true, false].map(|f| ("flag", json!(f))));
    values.extend(["a", "ب"].map(|w| ("word", json!(w))));
    values.extend(["7", "0x1F", "۷", "a\"b\\"].map(|i| ("record", json!(i))));
    values.extend(["123456789012345678901234567890", "é/+="].map(|h| ("hash", json!(h))));
    values.extend(["2026-12-31", "0001-01-01"].map(|d| ("day", json!(d))));
    for moment in [
        "2026-12-31T08:00:00.000Z",
        "2026-12-31T08:00:00.123456789+03:30",
    ] {
        values.push(("moment", json!(moment)));
    }
    let columns = [
        "record", "moment", "day", "number", "flag", "word", "hash", "machine",
    ];
    // Each row holds one value and leaves the rest empty.
    let row = |(n, (column, value)): (usize, &(&'static str, Value))| {
        let mut row = vec![("second", json!(n))];
        let of = |c: &'static str| {
            (
                c,
                if c == *column {
                    value.clone()
                } else {
                    Value::Null
                },
            )
        };
        row.extend(columns.map(of));
        ("k\"1\\", row)
    };
    let rows: Vec<Row> = values.iter().enumerate().map(row).collect();

    let mut tx = db.write("rec.fill").await.unwrap();
    let mut hook = tx.hook(&ctx, "stay").unwrap();
    for (key, values) in &rows {
        let one = hook.add_row(&kinds("rec_single"), key, values).await;
        assert!(one.unwrap());
    }
    let many = hook.add_rows(&kinds("rec_many"), &rows).await.unwrap();
    assert_eq!(many, rows.len() as u64);
    // A record beside them, so that the write may be kept.
    let data = json!({"room": "r", "from": 0, "until": 1});
    tx.create(&ctx, "stay", data).await.unwrap();
    tx.commit().await.unwrap();

    let stored = async |table: &str| -> Vec<String> {
        let shown = |c: &str| format!("typeof({c}) || ':' || hex({c})");
        let all: Vec<String> = ["id", "second"]
            .iter()
            .chain(&columns)
            .map(|c| shown(c))
            .collect();
        let sql = format!(
            "SELECT {} FROM {table} ORDER BY second",
            all.join(" || ' ' || ")
        );
        let rows = sqlx::query_scalar(AssertSqlSafe(sql)).fetch_all(&pool);
        rows.await.unwrap()
    };
    let (single, many) = (stored("rec_single").await, stored("rec_many").await);
    assert_eq!(single.len(), values.len());
    for ((one, other), value) in single.iter().zip(&many).zip(&values) {
        assert_eq!(one, other, "{value:?}");
    }
}
