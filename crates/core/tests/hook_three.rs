//! A record hook's `before`, `command` and `append`.

use karb_core::auth::create_user;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::module::{Capabilities, Module, ModuleBuilder, ModuleRegistry};
use karb_core::module_db::Db;
use karb_core::sdk::{Actor, Column, Entity, Find, RecordHook, SideTable, anyhow};
use karb_core::{db, policy::RolePolicy, settings::Registry};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::{Arc, Mutex};

fn machine() -> Column {
    Column::Machine {
        max: 500,
        made_by: "a test",
    }
}

/// What each hook saw, one row a call.
fn log() -> SideTable {
    SideTable::new("rec_log")
        .counted("n")
        .required("command", machine())
        .optional("before", machine())
        .kept_for_ever("a test's")
}

fn ticks() -> SideTable {
    SideTable::new("rec_tick")
        .counted("id")
        .kept_for_ever("a test's")
        .unlogged("what a test counted")
}

fn plain() -> SideTable {
    SideTable::new("rec_plain")
        .key("id", Column::Id)
        .kept_for_ever("a test's")
}

/// `mark` is newer than the rows a test stores without it.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Note {
    #[schemars(length(max = 10))]
    text: String,
    #[serde(default)]
    mark: bool,
}

async fn saw(hook: &mut RecordHook<'_>) -> anyhow::Result<()> {
    let before = hook.before().map(Value::to_string);
    let values = [
        ("command", json!(hook.command())),
        ("before", json!(before)),
    ];
    Ok(hook.append(&log(), &values).await?)
}

impl Entity for Note {
    const TYPE: &'static str = "note";
    const LABEL: &'static str = "یادداشت";
    const LABEL_PLURAL: &'static str = "یادداشت‌ها";
    const TITLE_FIELD: &'static str = "text";
    const INTAKE_FIELDS: &'static [&'static str] = &["text"];

    async fn created(hook: &mut RecordHook<'_>, _: &Ctx, _: &str, _: &Value) -> anyhow::Result<()> {
        saw(hook).await
    }

    async fn updated(hook: &mut RecordHook<'_>, _: &Ctx, _: &str, _: &Value) -> anyhow::Result<()> {
        saw(hook).await
    }

    async fn deleted(hook: &mut RecordHook<'_>, _: &Ctx, _: &str) -> anyhow::Result<()> {
        saw(hook).await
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
        m.setup(log());
        m.setup(ticks());
        m.setup(plain());
        let out = self.0.clone();
        m.command_with(move |db| {
            *out.lock().unwrap() = Some(db.clone());
            Hand
        });
    }
}

struct Site {
    _dir: tempfile::TempDir,
    db: Db,
    owner: Ctx,
    visitor: Ctx,
    pool: SqlitePool,
    commands: Commands,
}

async fn site() -> Site {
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
    Site {
        _dir: dir,
        db,
        owner: Ctx::system(owner),
        visitor: Ctx::system(Actor::visitor(registry.intake_perms())),
        pool,
        commands,
    }
}

/// `(command, before)` of every hook call, oldest first.
async fn seen(s: &Site) -> Vec<(String, Option<Value>)> {
    let mut read = s.db.read().await.unwrap();
    let rows = read.rows(&log(), &Find::all()).await.unwrap();
    rows.iter()
        .map(|r| {
            let before = r["before"].as_str();
            let before = before.map(|b| serde_json::from_str(b).unwrap());
            (r["command"].as_str().unwrap().to_owned(), before)
        })
        .collect()
}

#[tokio::test]
async fn before_is_the_record_as_it_was_in_an_update_only() {
    let s = site().await;
    let data = json!({"data": {"text": "a"}});
    let made = s.commands.run(&s.owner, "note.create", data).await.unwrap();
    let id = made["id"].as_str().unwrap();
    // A row stored before the type had `mark`.
    sqlx::query("UPDATE rec_note SET data = '{\"text\":\"a\"}' WHERE id = ?")
        .bind(id)
        .execute(&s.pool)
        .await
        .unwrap();
    let change = json!({"id": id, "data": {"text": "b"}, "version": 1});
    s.commands
        .run(&s.owner, "note.update", change)
        .await
        .unwrap();
    let gone = json!({"id": id, "version": 2});
    s.commands.run(&s.owner, "note.delete", gone).await.unwrap();
    let before: Vec<_> = seen(&s).await.into_iter().map(|x| x.1).collect();
    assert_eq!(
        before,
        [None, Some(json!({"text": "a", "mark": false})), None]
    );
}

/// F2's case: one field today's rules refuse must not freeze the others.
#[tokio::test]
async fn before_is_shaped_for_a_row_the_rules_refuse() {
    let s = site().await;
    let data = json!({"data": {"text": "a"}});
    let made = s.commands.run(&s.owner, "note.create", data).await.unwrap();
    let id = made["id"].as_str().unwrap();
    // No `mark`, a text longer than today's limit, and an Arabic yeh.
    sqlx::query("UPDATE rec_note SET data = ? WHERE id = ?")
        .bind(json!({"text": "علي و دیگران، همه"}).to_string())
        .bind(id)
        .execute(&s.pool)
        .await
        .unwrap();
    let change = json!({"id": id, "data": {"text": "b"}, "version": 1});
    s.commands
        .run(&s.owner, "note.update", change)
        .await
        .unwrap();
    let was = seen(&s).await.pop().unwrap().1;
    assert_eq!(
        was,
        Some(json!({"text": "علی و دیگران، همه", "mark": false}))
    );
}

#[tokio::test]
async fn command_is_the_name_the_write_is_logged_under() {
    let s = site().await;
    let data = || json!({"data": {"text": "a"}});
    s.commands
        .run(&s.owner, "note.create", data())
        .await
        .unwrap();
    s.commands
        .run(&s.visitor, "note.intake", data())
        .await
        .unwrap();
    let mut tx = s.db.write("rec.fill").await.unwrap();
    let (id, _) = tx
        .create(&s.owner, "note", json!({"text": "c"}))
        .await
        .unwrap();
    tx.delete(&s.owner, "note", &id, 1).await.unwrap();
    tx.commit().await.unwrap();
    s.commands
        .run(&s.owner, "note.erase", json!({ "id": id }))
        .await
        .unwrap_err();
    let names: Vec<_> = seen(&s).await.into_iter().map(|x| x.0).collect();
    assert_eq!(
        names,
        ["note.create", "note.intake", "rec.fill", "rec.fill"]
    );
    let logged: Vec<String> =
        sqlx::query_scalar("SELECT command FROM event_log WHERE entity_type = 'note' ORDER BY seq")
            .fetch_all(&s.pool)
            .await
            .unwrap();
    assert_eq!(logged, names);
}

#[tokio::test]
async fn append_adds_a_row_the_database_numbers() {
    let s = site().await;
    let mut tx = s.db.write("rec.fill").await.unwrap();
    tx.append(&ticks(), &[]).await.unwrap();
    tx.append(&ticks(), &[]).await.unwrap();
    tx.commit().await.unwrap();
    let mut read = s.db.read().await.unwrap();
    let rows = read.rows(&ticks(), &Find::all()).await.unwrap();
    assert_eq!(rows, [json!({"id": 1}), json!({"id": 2})]);
}

#[tokio::test]
async fn append_takes_no_number_and_only_a_counted_table() {
    let s = site().await;
    let mut tx = s.db.write("rec.fill").await.unwrap();
    let why = |e: CommandError| format!("{e:?}");
    let given = tx.append(&ticks(), &[("id", json!(9))]).await;
    assert!(why(given.unwrap_err()).contains("no column"));
    let missing = tx.append(&log(), &[]).await;
    assert!(why(missing.unwrap_err()).contains("required"));
    let uncounted = tx.append(&plain(), &[]).await;
    assert!(why(uncounted.unwrap_err()).contains("not counted"));
    let keyed = tx.add_row(&ticks(), "9", &[]).await;
    assert!(why(keyed.unwrap_err()).contains("counted"));
}

/// A row in a logged table asks for an event like any other.
#[tokio::test]
async fn an_appended_row_of_a_logged_table_asks_for_an_event() {
    let s = site().await;
    let mut tx = s.db.write("rec.fill").await.unwrap();
    let values = [("command", json!("x"))];
    tx.append(&log(), &values).await.unwrap();
    assert!(tx.commit().await.is_err());
}

/// A row the type cannot read comes to the hook as stored; a row that is no
/// JSON at all fails a program's update as it did before there was a `before()`
/// (a person may write it anew: the test below).
#[tokio::test]
async fn a_broken_old_row_reaches_the_hook_as_stored() {
    let s = site().await;
    let data = json!({"data": {"text": "a"}});
    let made = s.commands.run(&s.owner, "note.create", data).await.unwrap();
    let id = made["id"].as_str().unwrap();
    let store = |text: &'static str| {
        sqlx::query("UPDATE rec_note SET data = ? WHERE id = ?")
            .bind(text)
            .bind(id)
            .execute(&s.pool)
    };
    store(r#"{"text":5}"#).await.unwrap();
    let change = json!({"id": id, "data": {"text": "b"}, "version": 1});
    s.commands
        .run(&s.owner, "note.update", change)
        .await
        .unwrap();
    assert_eq!(seen(&s).await.pop().unwrap().1, Some(json!({"text": 5})));
    store("not json").await.unwrap();
    let mut tx = s.db.write("rec.fill").await.unwrap();
    let job = Ctx::system(Actor::system());
    let out = tx.update(&job, "note", id, json!({"text": "c"}), 2).await;
    assert!(matches!(out, Err(CommandError::Other(_))), "{out:?}");
}

/// A row nobody can read is written anew by a person, whole. For its hook that
/// is no creation: `before` is an empty record, so a rule on what only a
/// program fills still sees every filled field as a change.
#[tokio::test]
async fn a_person_writes_over_a_row_nobody_can_read() {
    // The last says a thing twice, once by another spelling of its name.
    let twice = r#"{"text":"secret","mark":true,"mar\u006b":false}"#;
    let bytes: [&[u8]; 2] = [b"{bad secret", b"{\"text\":\"\xff\"}"];
    let texts = ["{bad secret", "null", "[1]", "\"secret\"", "7", twice];
    let texts = texts.map(|t| ("CAST(? AS TEXT)".to_owned(), t.as_bytes()));
    let bytes = bytes.map(|b| ("?".to_owned(), b));
    for (how, stored) in texts.into_iter().chain(bytes) {
        let s = site().await;
        let data = json!({"data": {"text": "a"}});
        let made = s.commands.run(&s.owner, "note.create", data).await.unwrap();
        let id = made["id"].as_str().unwrap();
        let sql = format!("UPDATE rec_note SET data = {how} WHERE id = ?");
        let stored_as = String::from_utf8_lossy(stored);
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(stored)
            .bind(id)
            .execute(&s.pool)
            .await
            .unwrap();
        let change =
            |data: Value, version: i64| json!({"id": id, "data": data, "version": version});
        let whole = || json!({"text": "b", "mark": true});

        // Two values have a code of their own (the test below).
        let refused = |done: &Result<i64, CommandError>| match done {
            Err(CommandError::Invalid(no)) => {
                stored == twice.as_bytes() && no.codes.contains_key("")
            }
            Err(CommandError::Other(_)) => stored != twice.as_bytes(),
            _ => false,
        };

        // A part of it, a stale version, and nobody but a person.
        let part = s
            .commands
            .run(&s.owner, "note.update", change(json!({"mark": true}), 1));
        assert!(matches!(part.await, Err(CommandError::Invalid(_))));
        let stale = s.commands.run(&s.owner, "note.update", change(whole(), 2));
        let conflict = CommandError::EntityConflict { current: 1 };
        assert_eq!(
            format!("{:?}", stale.await.unwrap_err()),
            format!("{conflict:?}")
        );
        let mut tx = s.db.write("rec.fill").await.unwrap();
        let job = Ctx::system(Actor::system());
        let done = tx.update(&job, "note", id, whole(), 1).await;
        assert!(refused(&done), "{stored_as}: {done:?}");
        // Nor a module's own write when it is a person who runs its command.
        let done = tx.update(&s.owner, "note", id, whole(), 1).await;
        assert!(refused(&done), "{stored_as}: {done:?}");
        drop(tx);
        assert_eq!(seen(&s).await.len(), 1, "{stored_as}: nothing was written");

        let input = change(whole(), 1);
        let done = s
            .commands
            .run(&s.owner, "note.update", input)
            .await
            .unwrap();
        assert_eq!(done["version"], 2);
        let (command, before) = seen(&s).await.pop().unwrap();
        assert_eq!((command.as_str(), before), ("note.update", Some(json!({}))));
        let now: String = sqlx::query_scalar("SELECT data FROM rec_note WHERE id = ?")
            .bind(id)
            .fetch_one(&s.pool)
            .await
            .unwrap();
        assert_eq!(serde_json::from_str::<Value>(&now).unwrap(), whole());
        // The usual event, and nothing of what the row held.
        let event: (String, Option<String>) = sqlx::query_as(
            "SELECT event, before FROM event_log WHERE entity_id = ? ORDER BY rowid DESC LIMIT 1",
        )
        .bind(id)
        .fetch_one(&s.pool)
        .await
        .unwrap();
        assert_eq!(event, ("note.updated".to_owned(), None), "{stored_as}");
    }
}

/// A key said twice with one value is no doubt: a program writes over it, and
/// `before()` is what it says. With two values the refusal has a code of its own.
#[tokio::test]
async fn a_key_said_twice_is_a_doubt_only_with_two_values() {
    let same = r#"{"text":"a","te\u0078t":"a","mark":true,"mark":true}"#;
    let two = r#"{"text":"a","text":"b"}"#;
    for (stored, sound) in [(same, true), (two, false)] {
        let s = site().await;
        let data = json!({"data": {"text": "a"}});
        let made = s.commands.run(&s.owner, "note.create", data).await.unwrap();
        let id = made["id"].as_str().unwrap();
        sqlx::query("UPDATE rec_note SET data = ? WHERE id = ?")
            .bind(stored)
            .bind(id)
            .execute(&s.pool)
            .await
            .unwrap();
        let mut tx = s.db.write("rec.fill").await.unwrap();
        let job = Ctx::system(Actor::system());
        let done = tx.update(&job, "note", id, json!({"text": "c"}), 1).await;
        if sound {
            done.unwrap();
            tx.commit().await.unwrap();
            let before = seen(&s).await.pop().unwrap().1;
            assert_eq!(before, Some(json!({"text": "a", "mark": true})));
        } else {
            let no = done.unwrap_err();
            assert!(no.row_fault().is_some(), "a job leaves it out: {no:?}");
            let CommandError::Invalid(no) = no else {
                panic!("{no:?}")
            };
            assert_eq!(no.codes[""], "record.two_values");
        }
    }
}

/// Erasing carries nothing of the row on, so two values don't stop it: a
/// person who asked to be forgotten is, by a program too.
#[tokio::test]
async fn a_row_with_two_values_can_be_erased() {
    let s = site().await;
    let data = json!({"data": {"text": "a"}});
    let made = s.commands.run(&s.owner, "note.create", data).await.unwrap();
    let id = made["id"].as_str().unwrap();
    sqlx::query("UPDATE rec_note SET data = ? WHERE id = ?")
        .bind(r#"{"text":"name","text":"other name"}"#)
        .bind(id)
        .execute(&s.pool)
        .await
        .unwrap();
    let mut tx = s.db.write("rec.fill").await.unwrap();
    let job = Ctx::system(Actor::system());
    tx.forget(&job, "note", id, json!({"text": "-"}), 1)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let now: String = sqlx::query_scalar("SELECT data FROM rec_note WHERE id = ?")
        .bind(id)
        .fetch_one(&s.pool)
        .await
        .unwrap();
    assert!(!now.contains("name"), "{now}");
}
