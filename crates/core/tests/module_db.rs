//! Module DDL at boot, entity hooks in the write transaction, and the
//! module `Db`/`Tx` handle (K1 for module commands).

use karb_core::auth::create_user;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::Entity;
use karb_core::events::Bus;
use karb_core::module::{Capabilities, Module, ModuleBuilder, ModuleRegistry};
use karb_core::module_db::{Audit, Db};
use karb_core::policy::RolePolicy;
use karb_core::settings::Registry;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{SqliteConnection, SqlitePool};
use std::sync::Arc;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Doc {
    title: String,
}

impl Entity for Doc {
    const TYPE: &'static str = "doc";
    const LABEL: &'static str = "سند";
    const LABEL_PLURAL: &'static str = "سندها";
    const TITLE_FIELD: &'static str = "title";
    const AUDIT_VALUES: &'static [&'static str] = &["title"];

    /// Records the update; a title "fail" fails after that write.
    async fn on_updated(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        sqlx::query("INSERT INTO kn_log (doc, what) VALUES (?, 'updated')")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        if data["title"] == "fail" {
            anyhow::bail!("hook failed");
        }
        Ok(())
    }

    /// Drops the side rows; a doc with a `keep` log row refuses.
    async fn on_deleted(tx: &mut SqliteConnection, _ctx: &Ctx, id: &str) -> anyhow::Result<()> {
        let keep: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM kn_log WHERE doc = ? AND what = 'keep'")
                .bind(id)
                .fetch_one(&mut *tx)
                .await?;
        sqlx::query("DELETE FROM kn_log WHERE doc = ?")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        if keep > 0 {
            anyhow::bail!("kept");
        }
        Ok(())
    }
}

const SETUP: &str = "
CREATE TABLE IF NOT EXISTS kn_log (doc TEXT NOT NULL, what TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS kn_pin (doc TEXT PRIMARY KEY);
CREATE VIRTUAL TABLE IF NOT EXISTS kn_fts USING fts5(id UNINDEXED, title);
CREATE TRIGGER IF NOT EXISTS kn_doc_ai AFTER INSERT ON kn_doc BEGIN
  INSERT INTO kn_fts (id, title) VALUES (new.id, json_extract(new.data, '$.title'));
END;
CREATE TRIGGER IF NOT EXISTS kn_doc_ad AFTER DELETE ON kn_doc BEGIN
  DELETE FROM kn_fts WHERE id = old.id;
END;
";

#[derive(Deserialize, JsonSchema)]
struct PinIn {
    doc: String,
    /// Skip the audit: the commit must refuse.
    #[serde(default)]
    sneak: bool,
}

/// Pins a doc (a side-table write) and creates a note doc, in one audited transaction.
struct Pin {
    db: Db,
}

#[async_trait::async_trait]
impl Command for Pin {
    const NAME: &'static str = "kn.pin";
    const DESCRIPTION: &'static str = "Pin a doc.";
    const PERMISSION: &'static str = "kn:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = PinIn;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: PinIn) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        sqlx::query("INSERT INTO kn_pin (doc) VALUES (?)")
            .bind(&input.doc)
            .execute(tx.conn())
            .await
            .map_err(anyhow::Error::from)?;
        if !input.sneak {
            tx.audit(
                ctx,
                Audit {
                    entity_type: "doc",
                    entity_id: &input.doc,
                    event: "doc.pinned",
                    changed: &["pinned"],
                },
            )
            .await?;
            let (note, _) = tx
                .create(
                    ctx,
                    "doc",
                    json!({"title": format!("pinned {}", input.doc)}),
                )
                .await?;
            return {
                tx.commit().await?;
                Ok(json!({ "note": note }))
            };
        }
        tx.commit().await?;
        Ok(json!({}))
    }
}

#[derive(Deserialize, JsonSchema)]
struct NoteIn {
    before: Value,
    after: Value,
}

/// Logs one event with the values it is given.
struct Note {
    db: Db,
}

#[async_trait::async_trait]
impl Command for Note {
    const NAME: &'static str = "kn.note";
    const DESCRIPTION: &'static str = "Log values.";
    const PERMISSION: &'static str = "kn:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = NoteIn;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: NoteIn) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        sqlx::query("INSERT INTO kn_log (doc, what) VALUES ('d', 'noted')")
            .execute(tx.conn())
            .await
            .map_err(anyhow::Error::from)?;
        let about = Audit {
            entity_type: "doc",
            entity_id: "d",
            event: "doc.noted",
            changed: &["day", "channel", "post", "count", "on"],
        };
        let some = |v: Value| (!v.is_null()).then_some(v);
        tx.audit_values(ctx, about, some(i.before), some(i.after), &["bale", "blog"])
            .await?;
        tx.commit().await?;
        Ok(json!({}))
    }
}

struct Kn {
    setup: &'static str,
}

impl Module for Kn {
    fn manifest(&self) -> &'static str {
        "id = \"kn\"\nversion = \"0.1.0\"\nlabel = \"kn\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Doc>();
        m.setup(self.setup);
        m.command_with(|db| Pin { db });
        m.command_with(|db| Note { db });
    }
}

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    commands: Commands,
    owner: Ctx,
}

async fn build(setup: &'static str) -> anyhow::Result<T> {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let owner = create_user(&pool, "owner", "pw-123456", "admin")
        .await
        .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    // Twice: setup must be idempotent across boots.
    for _ in 0..2 {
        commands = Commands::new(Arc::new(RolePolicy));
        ModuleRegistry::build(
            vec![],
            vec![Box::new(Kn { setup })],
            pool.clone(),
            &mut Registry::new(),
            &mut commands,
            &Capabilities::default(),
            Arc::new(karb_core::clock::SystemClock),
            Arc::new(karb_core::ids::UuidV7),
            Bus::new(),
        )
        .await?;
    }
    Ok(T {
        _dir: dir,
        pool,
        commands,
        owner: Ctx::system(owner),
    })
}

impl T {
    async fn run(&self, name: &str, input: Value) -> Result<Value, CommandError> {
        self.commands.run(&self.owner, name, input).await
    }
    async fn create(&self, title: &str) -> String {
        let out = self
            .run("doc.create", json!({"data": {"title": title}}))
            .await
            .unwrap();
        out["id"].as_str().unwrap().to_owned()
    }
    async fn count(&self, sql: &str) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }
}

#[tokio::test]
async fn setup_ddl_builds_an_fts5_index_kept_by_triggers() {
    let t = build(SETUP).await.unwrap();
    let id = t.create("راهنمای مالیات").await;
    let hit: String = sqlx::query_scalar("SELECT id FROM kn_fts WHERE kn_fts MATCH 'مالیات'")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(hit, id);
    t.run("doc.delete", json!({"id": id, "version": 1}))
        .await
        .unwrap();
    assert_eq!(t.count("SELECT COUNT(*) FROM kn_fts").await, 0);
}

#[tokio::test]
async fn setup_ddl_outside_the_module_namespace_stops_the_boot() {
    for bad in [
        "CREATE TABLE IF NOT EXISTS notes (x)",
        "CREATE TRIGGER IF NOT EXISTS kn_t AFTER INSERT ON users BEGIN SELECT 1; END",
        "CREATE TABLE kn_x (x)",
    ] {
        let err = build(bad).await.err().expect("boot must fail");
        assert!(
            format!("{err:#}").contains("module kn setup"),
            "{bad}: {err:#}"
        );
    }
}

#[tokio::test]
async fn hooks_run_inside_the_write_transaction() {
    let t = build(SETUP).await.unwrap();
    let id = t.create("یک").await;
    t.run(
        "doc.update",
        json!({"id": id, "version": 1, "data": {"title": "دو"}}),
    )
    .await
    .unwrap();
    assert_eq!(t.count("SELECT COUNT(*) FROM kn_log").await, 1);

    // The hook fails after its own write: row, event and hook write all roll back.
    let events = t.count("SELECT COUNT(*) FROM event_log").await;
    let err = t
        .run(
            "doc.update",
            json!({"id": id, "version": 2, "data": {"title": "fail"}}),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code(), "internal");
    assert_eq!(t.count("SELECT COUNT(*) FROM kn_log").await, 1);
    assert_eq!(t.count("SELECT COUNT(*) FROM event_log").await, events);
    assert_eq!(
        t.count("SELECT version FROM kn_doc").await,
        2,
        "the update itself rolled back"
    );

    // on_deleted: a refusing hook keeps the row and its side rows.
    sqlx::query("INSERT INTO kn_log (doc, what) VALUES (?, 'keep')")
        .bind(&id)
        .execute(&t.pool)
        .await
        .unwrap();
    assert!(
        t.run("doc.delete", json!({"id": id, "version": 2}))
            .await
            .is_err()
    );
    assert_eq!(t.count("SELECT COUNT(*) FROM kn_doc").await, 1);
    assert_eq!(t.count("SELECT COUNT(*) FROM kn_log").await, 2);
    sqlx::query("DELETE FROM kn_log WHERE what = 'keep'")
        .execute(&t.pool)
        .await
        .unwrap();
    t.run("doc.delete", json!({"id": id, "version": 2}))
        .await
        .unwrap();
    assert_eq!(t.count("SELECT COUNT(*) FROM kn_log").await, 0);
}

#[tokio::test]
async fn a_module_command_writes_atomically_with_its_audit() {
    let t = build(SETUP).await.unwrap();
    let doc = t.create("سند").await;
    let out = t.run("kn.pin", json!({"doc": doc})).await.unwrap();
    assert_eq!(t.count("SELECT COUNT(*) FROM kn_pin").await, 1);
    let note = out["note"].as_str().unwrap();
    // Both events carry the module command; the audit names fields, never values.
    type Row = (String, Option<String>, Option<String>, Option<String>);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT event, command, changed, after FROM event_log WHERE command = 'kn.pin' ORDER BY seq",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(rows[0].0, "doc.pinned");
    assert_eq!(rows[0].2.as_deref(), Some("[\"pinned\"]"));
    assert_eq!(rows[0].3, None);
    assert_eq!(rows[1].0, "doc.created");
    assert!(
        t.count(&format!("SELECT COUNT(*) FROM kn_doc WHERE id = '{note}'"))
            .await
            == 1
    );
}

#[tokio::test]
async fn an_unaudited_module_write_is_refused_and_rolled_back() {
    let t = build(SETUP).await.unwrap();
    let doc = t.create("سند").await;
    let events = t.count("SELECT COUNT(*) FROM event_log").await;
    let err = t
        .run("kn.pin", json!({"doc": doc, "sneak": true}))
        .await
        .unwrap_err();
    assert!(err.to_string().contains("K1"), "{err}");
    assert_eq!(t.count("SELECT COUNT(*) FROM kn_pin").await, 0);
    assert_eq!(t.count("SELECT COUNT(*) FROM event_log").await, events);
}

type Noted = (Option<String>, Option<String>, Option<String>);

async fn noted(t: &T) -> Vec<Noted> {
    sqlx::query_as(
        "SELECT before, after, changed FROM event_log WHERE event = 'doc.noted' ORDER BY seq",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap()
}

/// An id, a day, a stored moment, a declared word, a number, yes/no and nothing:
/// no free text. A number is kept as it is, whatever it stands for.
#[tokio::test]
async fn an_event_keeps_ids_days_declared_words_and_numbers() {
    let t = build(SETUP).await.unwrap();
    let after = json!({"day": "2026-12-28", "channel": "bale", "count": 3, "on": true,
        "post": "01937b1e-7c5a-7d3e-8f00-0123456789ab"});
    let input = json!({"before": {"day": "2026-12-27", "post": null}, "after": after});
    t.run("kn.note", input).await.unwrap();
    // A removal: no `after`, and it still names what it took out.
    let input = json!({"before": {"day": "2026-12-28T10:00:00.000Z"}, "after": null});
    t.run("kn.note", input).await.unwrap();

    let rows = noted(&t).await;
    let read =
        |s: &Option<String>| -> Value { serde_json::from_str(s.as_deref().unwrap()).unwrap() };
    assert_eq!(read(&rows[0].0), json!({"day": "2026-12-27", "post": null}));
    assert_eq!(read(&rows[0].1), after);
    assert_eq!(read(&rows[1].0), json!({"day": "2026-12-28T10:00:00.000Z"}));
    assert_eq!(rows[1].1, None);
    let names = json!(["day", "channel", "post", "count", "on"]);
    assert_eq!(read(&rows[1].2), names);
}

/// The key is allowed and the text is not: nothing of the command stays, and
/// the refusal names the field, never what stood in it.
#[tokio::test]
async fn free_text_under_an_allowed_key_is_refused() {
    let t = build(SETUP).await.unwrap();
    for bad in [
        json!({"channel": "به مریم زنگ بزن"}),
        json!({"channel": "Bale"}),
        json!({"post": "09121234567"}),
        json!({"post": "01937b1e7c5a7d3e8f000123456789ab"}),
        json!({"day": "2026-13-40"}),
        json!({"day": "+2026-01-2"}),
        json!({"day": "2026- 1- 2"}),
        // 36 letters are no id.
        json!({"post": "abcdefghijklmnopqrstuvwxyzabcdefghij"}),
        json!({"day": "2026-1-2"}),
        json!({"day": "2026-12-28 مریم"}),
        json!({"day": "2026-12-28T10:00:00.000Z مریم"}),
        // A moment in another form than the stored one.
        json!({"day": "2026-12-28T10:00:00Z"}),
        json!({"day": "2026-12-28T13:30:00.000+03:30"}),
        json!({"channel": ["مریم"]}),
        json!({"channel": {"name": "مریم"}}),
        json!({"channel": ""}),
        json!({"title": 1}),
        json!("مریم"),
    ] {
        for (before, after) in [(bad.clone(), Value::Null), (Value::Null, bad.clone())] {
            let err = t
                .run("kn.note", json!({"before": before, "after": after}))
                .await
                .expect_err(&bad.to_string());
            assert!(!format!("{err:?}").contains("مریم"), "{err:?}");
        }
    }
    assert!(noted(&t).await.is_empty());
    assert_eq!(t.count("SELECT COUNT(*) FROM kn_log").await, 0);
}
