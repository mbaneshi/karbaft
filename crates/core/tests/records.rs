//! `Records` and `Find`: a module reads its own records by key and by simple
//! conditions, on a read snapshot and inside its own write.

use karb_core::auth::create_user;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::module::{Capabilities, Module, ModuleBuilder, ModuleRegistry};
use karb_core::module_db::Db;
use karb_core::sdk::{Entity, Find, Read};
use karb_core::{db, policy::RolePolicy, settings::Registry};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::{Arc, Mutex};

#[derive(Serialize, Deserialize, JsonSchema)]
struct Thing {
    name: String,
    size: i64,
    on: bool,
    group: Option<String>,
}

impl Entity for Thing {
    const TYPE: &'static str = "thing";
    const LABEL: &'static str = "چیز";
    const LABEL_PLURAL: &'static str = "چیزها";
    const TITLE_FIELD: &'static str = "name";
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Secret {
    name: String,
}

impl Entity for Secret {
    const TYPE: &'static str = "secret";
    const LABEL: &'static str = "راز";
    const LABEL_PLURAL: &'static str = "رازها";
    const TITLE_FIELD: &'static str = "name";
}

/// Hands the module's `Db` out to the test.
struct Hand(#[allow(dead_code)] Db);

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
        m.entity::<Thing>();
        let out = self.0.clone();
        m.command_with(move |db| {
            *out.lock().unwrap() = Some(db.clone());
            Hand(db)
        });
    }
}

struct Other;

impl Module for Other {
    fn manifest(&self) -> &'static str {
        "id = \"other\"\nversion = \"0.1.0\"\nlabel = \"other\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Secret>();
    }
}

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    db: Db,
    owner: Ctx,
}

/// Five things: sizes 3, 1, 2, 1, 5; the last has no group.
async fn build() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let owner = create_user(&pool, "owner", "pw-123456", "admin")
        .await
        .unwrap();
    let out = Arc::new(Mutex::new(None));
    ModuleRegistry::build(
        vec![],
        vec![Box::new(Rec(out.clone())), Box::new(Other)],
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
    let t = T {
        _dir: dir,
        db: out.lock().unwrap().take().unwrap(),
        owner: Ctx::system(owner),
        pool,
    };
    let mut tx = t.db.write("rec.fill").await.unwrap();
    for (name, size, on, group) in [
        ("a", 3, true, Some("x")),
        ("b", 1, false, Some("x")),
        ("c", 2, true, Some("y")),
        ("d", 1, true, Some("it's \"y\"")),
        ("e", 5, false, None),
    ] {
        let data = json!({"name": name, "size": size, "on": on, "group": group});
        tx.create(&t.owner, "thing", data).await.unwrap();
    }
    tx.commit().await.unwrap();
    t
}

async fn names(t: &T, find: Find) -> String {
    let mut read = t.db.read().await.unwrap();
    let rows = read.records().find("thing", &find).await.unwrap();
    // The count is of all that match, whatever the limit.
    let whole = find.clone().limit(1000);
    let whole = read.records().find("thing", &whole).await.unwrap().len();
    let counted = read.records().count("thing", &find).await.unwrap();
    assert_eq!(counted, whole as i64, "{find:?}");
    let name = |r: &Value| r["data"]["name"].as_str().unwrap().to_owned();
    rows.iter().map(name).collect()
}

#[tokio::test]
async fn conditions_order_and_limit() {
    let t = build().await;
    let all = Find::all;
    for (find, want) in [
        (all(), "abcde"),
        (all().descending(), "edcba"),
        (all().eq("on", true), "acd"),
        (all().eq("on", true).eq("group", "x"), "a"),
        (all().ne("group", "x"), "cde"),
        (all().eq("group", "it's \"y\""), "d"),
        (all().lt("size", 2), "bd"),
        (all().le("size", 2), "bcd"),
        (all().gt("size", 2), "ae"),
        (all().ge("size", 2).lt("size", 5), "ac"),
        (all().order_by("size"), "bdcae"),
        (all().order_by("size").descending(), "eacdb"),
        (all().order_by("size").limit(2), "bd"),
        (all().limit(0), ""),
        (all().eq("name", "' OR 1=1 --"), ""),
    ] {
        assert_eq!(names(&t, find.clone()).await, want, "{find:?}");
    }
    let mut read = t.db.read().await.unwrap();
    let on = Find::all().eq("on", true).limit(1).order_by("size");
    assert_eq!(read.records().count("thing", &on).await.unwrap(), 3);
}

#[tokio::test]
async fn a_row_by_key_is_what_db_get_gives_and_a_write_sees_itself() {
    let t = build().await;
    let mut tx = t.db.write("rec.more").await.unwrap();
    let data = json!({"name": "f", "size": 9, "on": true, "group": null});
    let (id, version) = tx.create(&t.owner, "thing", data.clone()).await.unwrap();
    let row = tx.records().get("thing", &id).await.unwrap().unwrap();
    assert_eq!(
        (&row["data"], row["version"].as_i64()),
        (&data, Some(version))
    );
    // Not outside, before the commit.
    let mut read = t.db.read().await.unwrap();
    assert!(read.records().get("thing", &id).await.unwrap().is_none());
    drop(read);
    tx.commit().await.unwrap();
    let mut row = t.db.read().await.unwrap().records().get("thing", &id).await;
    let mut row = row.as_mut().unwrap().take().unwrap();
    assert!(row.as_object_mut().unwrap().remove("created_at").is_some());
    assert_eq!(Some(row), t.db.get("thing", &id).await.unwrap());
}

#[tokio::test]
async fn what_is_refused() {
    let t = build().await;
    let mut read = t.db.read().await.unwrap();
    for bad in [
        Find::all().eq("nope", 1),
        Find::all().order_by("nope"),
        Find::all().eq("size') OR 1=1 --", 1),
        Find::all().eq("", 1),
        Find::all().eq("group", Value::Null),
        Find::all().eq("group", json!(["x"])),
    ] {
        assert!(read.records().find("thing", &bad).await.is_err(), "{bad:?}");
    }
    let bad = Find::all().eq("nope", 1);
    assert!(read.records().count("thing", &bad).await.is_err());
    // Another module's records, on both handles; and every record on a read
    // that no module opened.
    let all = Find::all();
    assert!(read.records().find("secret", &all).await.is_err());
    assert!(read.records().get("secret", "x").await.is_err());
    assert!(read.records().count("secret", &all).await.is_err());
    drop(read);
    let mut tx = t.db.write("rec.look").await.unwrap();
    assert!(tx.records().find("secret", &all).await.is_err());
    drop(tx);
    let mut nobody = Read::begin(&t.pool).await.unwrap();
    assert!(nobody.records().find("thing", &all).await.is_err());
}

#[tokio::test]
async fn a_row_that_is_not_json_comes_back_without_data() {
    let t = build().await;
    sqlx::query("UPDATE rec_thing SET data = 'broken' WHERE json_extract(data, '$.name') = 'c'")
        .execute(&t.pool)
        .await
        .unwrap();
    let mut read = t.db.read().await.unwrap();
    let rows = read.records().find("thing", &Find::all()).await.unwrap();
    let bad: Vec<bool> = rows.iter().map(|r| r["data"].is_null()).collect();
    assert_eq!(bad, [false, false, true, false, false]);
}

/// Above 2^53 a fraction no longer tells two whole numbers apart.
#[tokio::test]
async fn a_large_whole_number_finds_its_own_row_and_not_the_next() {
    let t = build().await;
    let big = (1_i64 << 53) + 1;
    let mut tx = t.db.write("rec.big").await.unwrap();
    for (name, size) in [("p", big - 1), ("q", big), ("r", big + 1), ("s", i64::MAX)] {
        let data = json!({"name": name, "size": size, "on": true, "group": "big"});
        tx.create(&t.owner, "thing", data).await.unwrap();
    }
    tx.commit().await.unwrap();
    let of = || Find::all().eq("group", "big");
    for (find, want) in [
        (of().eq("size", big), "q"),
        (of().ne("size", big), "prs"),
        (of().lt("size", big), "p"),
        (of().le("size", big), "pq"),
        (of().gt("size", big), "rs"),
        (of().ge("size", big), "qrs"),
        (of().eq("size", i64::MAX), "s"),
        (of().eq("size", i64::MAX - 1), ""),
    ] {
        assert_eq!(names(&t, find.clone()).await, want, "{find:?}");
    }
}

/// Every statement sqlx ran in this process, as it was sent.
static SENT: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct Statements;

impl tracing::field::Visit for Statements {
    fn record_str(&mut self, field: &tracing::field::Field, sql: &str) {
        if field.name() == "db.statement" {
            SENT.lock().unwrap().push(sql.trim().to_owned());
        }
    }
    fn record_debug(&mut self, _: &tracing::field::Field, _: &dyn std::fmt::Debug) {}
}

impl tracing::Subscriber for Statements {
    fn enabled(&self, m: &tracing::Metadata<'_>) -> bool {
        m.target() == "sqlx::query"
    }
    fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }
    fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
    fn event(&self, e: &tracing::Event<'_>) {
        e.record(&mut Statements);
    }
    fn enter(&self, _: &tracing::span::Id) {}
    fn exit(&self, _: &tracing::span::Id) {}
}

/// The statement that carries `mark`; sqlx reports it as the query ends, on
/// its own thread, so it may come a moment after the rows.
async fn sent(mark: &str) -> String {
    for _ in 0..1000 {
        let found = SENT
            .lock()
            .unwrap()
            .iter()
            .find(|s| s.contains(mark))
            .cloned();
        if let Some(sql) = found {
            return sql;
        }
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    panic!("no statement with {mark:?} was reported");
}

/// The kernel writes a condition as modules do, so an index on it serves. The
/// plan asked for is that of the statement `find` sent, not of a copy.
#[tokio::test]
async fn an_index_on_a_field_and_the_key_serve_a_condition() {
    tracing::subscriber::set_global_default(Statements).unwrap();
    let t = build().await;
    // One connection: EXPLAIN alone does not notice an index another one made.
    let mut conn = t.pool.acquire().await.unwrap();
    sqlx::query("CREATE INDEX rec_size ON rec_thing (json_extract(data, '$.size'))")
        .execute(&mut *conn)
        .await
        .unwrap();
    // Each limit is used nowhere else in this file: it marks the statement.
    for (find, mark, by) in [
        (
            Find::all().eq("size", 1).limit(4241),
            "LIMIT 4241",
            "rec_size",
        ),
        (
            Find::all().gt("size", 1).limit(4242),
            "LIMIT 4242",
            "rec_size",
        ),
        (
            Find::all().eq("id", "x").limit(4243),
            "LIMIT 4243",
            "sqlite_autoindex",
        ),
    ] {
        let mut read = t.db.read().await.unwrap();
        read.records().find("thing", &find).await.unwrap();
        drop(read);
        let sql = sent(mark).await;
        let plan: Vec<(i64, i64, i64, String)> =
            sqlx::query_as(sqlx::AssertSqlSafe(format!("EXPLAIN QUERY PLAN {sql}")))
                .bind(1)
                .fetch_all(&mut *conn)
                .await
                .unwrap();
        assert!(plan.iter().any(|p| p.3.contains(by)), "{sql}: {plan:?}");
    }
}
