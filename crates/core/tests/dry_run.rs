//! A command may say what it would do without writing (`dry_run`). The
//! generated record writes offer one; it runs the validation the write runs
//! and writes nothing.

use karb_core::auth::{Actor, ActorKind, create_user};
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::{Entity, EntityDef, EntityStore, crud_commands};
use karb_core::events::Bus;
use karb_core::policy::RolePolicy;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Note {
    #[schemars(length(min = 1, max = 20))]
    title: String,
    body: String,
}

impl Entity for Note {
    const TYPE: &'static str = "note";
    const LABEL: &'static str = "یادداشت";
    const LABEL_PLURAL: &'static str = "یادداشت‌ها";
    const TITLE_FIELD: &'static str = "title";
    // A record with a retention rule also gets `<type>.erase`, a `Never` command.
    const RETENTION_DAYS: Option<u32> = Some(30);
}

#[derive(Deserialize, JsonSchema)]
struct Nothing {}

/// A command that offers no dry run (the default).
struct Plain;
#[async_trait::async_trait]
impl Command for Plain {
    const NAME: &'static str = "test.plain";
    const DESCRIPTION: &'static str = "does nothing";
    const PERMISSION: &'static str = "note:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = Nothing;
    type Output = Value;
    async fn execute(&self, _ctx: &Ctx, _input: Nothing) -> Result<Value, CommandError> {
        Ok(json!({}))
    }
}

/// A password made once per test run, so no literal secret sits in the tests.
fn test_password() -> String {
    static PASSWORD: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PASSWORD
        .get_or_init(|| {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            format!("pw-{}-{nanos}", std::process::id())
        })
        .clone()
}

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    commands: Commands,
    admin: Ctx,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", &test_password(), "admin")
        .await
        .unwrap();
    let def = Arc::new(EntityDef::of::<Note>("test"));
    let store = EntityStore::new(pool.clone(), Bus::new());
    store.ensure_table(&def).await.unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    for c in crud_commands(def.clone(), store.clone()) {
        commands.register_erased(c);
    }
    commands.register(Plain);
    T {
        _dir: dir,
        pool,
        commands,
        admin: Ctx::system(admin),
    }
}

fn note(title: &str) -> Value {
    json!({"title": title, "body": "b"})
}

async fn counts(pool: &SqlitePool) -> (i64, i64) {
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM test_note")
        .fetch_one(pool)
        .await
        .unwrap();
    let events: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM event_log")
        .fetch_one(pool)
        .await
        .unwrap();
    (rows, events)
}

fn as_agent(t: &T, perms: &[&str]) -> Ctx {
    let mut actor = Actor::agent_for(&t.admin.actor);
    actor.perms = perms.iter().map(|p| (*p).to_owned()).collect();
    assert_eq!(actor.kind, ActorKind::Agent);
    Ctx::system(actor)
}

#[tokio::test]
async fn a_command_without_a_dry_run_returns_none() {
    let t = setup().await;
    let out = t
        .commands
        .dry_run(&t.admin, "test.plain", json!({}))
        .await
        .unwrap();
    assert_eq!(out, None);
    // Intake and erase offer none either.
    let out = t
        .commands
        .dry_run(&t.admin, "note.erase", json!({"id": "x"}))
        .await
        .unwrap();
    assert_eq!(out, None);
}

#[tokio::test]
async fn create_dry_run_validates_and_writes_nothing() {
    let t = setup().await;
    let before = counts(&t.pool).await;
    let out = t
        .commands
        .dry_run(&t.admin, "note.create", json!({"data": note("hello")}))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(out["before"], Value::Null);
    assert_eq!(counts(&t.pool).await, before);
    // `after` is the data as the write stores it (Arabic letters become Persian ones).
    let arabic = json!({"data": {"title": "كتاب علي", "body": "b"}});
    let dry = t
        .commands
        .dry_run(&t.admin, "note.create", arabic.clone())
        .await
        .unwrap()
        .unwrap();
    t.commands
        .run(&t.admin, "note.create", arabic)
        .await
        .unwrap();
    let stored: String = sqlx::query_scalar("SELECT data FROM test_note")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(
        dry["after"],
        serde_json::from_str::<Value>(&stored).unwrap()
    );
    assert_eq!(dry["after"]["title"], "کتاب علی");
}

#[tokio::test]
async fn update_dry_run_shows_before_and_after() {
    let t = setup().await;
    let made = t
        .commands
        .run(&t.admin, "note.create", json!({"data": note("one")}))
        .await
        .unwrap();
    let before = counts(&t.pool).await;
    let out = t
        .commands
        .dry_run(
            &t.admin,
            "note.update",
            json!({"id": made["id"], "data": note("two"), "version": 1}),
        )
        .await
        .unwrap()
        .unwrap();
    assert_eq!(out["before"], note("one"));
    assert_eq!(out["after"], note("two"));
    assert_eq!(counts(&t.pool).await, before);

    let out = t
        .commands
        .dry_run(
            &t.admin,
            "note.delete",
            json!({"id": made["id"], "version": 1}),
        )
        .await
        .unwrap()
        .unwrap();
    assert_eq!(out["before"], note("one"));
    assert_eq!(out["after"], Value::Null);
    assert_eq!(counts(&t.pool).await, before);
}

#[tokio::test]
async fn update_dry_run_reports_a_version_conflict() {
    let t = setup().await;
    let made = t
        .commands
        .run(&t.admin, "note.create", json!({"data": note("one")}))
        .await
        .unwrap();
    let err = t
        .commands
        .dry_run(
            &t.admin,
            "note.update",
            json!({"id": made["id"], "data": note("two"), "version": 7}),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::EntityConflict { current: 1 }));
    let err = t
        .commands
        .dry_run(
            &t.admin,
            "note.update",
            json!({"id": "missing", "data": note("two"), "version": 1}),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::EntityNotFound));
    let err = t
        .commands
        .dry_run(
            &t.admin,
            "note.delete",
            json!({"id": made["id"], "version": 7}),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::EntityConflict { current: 1 }));
}

#[tokio::test]
async fn invalid_data_fails_the_dry_run_with_the_same_errors_as_the_write() {
    let t = setup().await;
    let bad = json!({"data": {"title": "x".repeat(40), "body": "b"}});
    let wrote = t
        .commands
        .run(&t.admin, "note.create", bad.clone())
        .await
        .unwrap_err();
    let dry = t
        .commands
        .dry_run(&t.admin, "note.create", bad)
        .await
        .unwrap_err();
    let (CommandError::Invalid(a), CommandError::Invalid(b)) = (&wrote, &dry) else {
        panic!("both should be validation errors: {wrote:?} / {dry:?}");
    };
    assert_eq!(a, b);
    // An input that does not match the command's shape fails the same way too.
    let dry = t
        .commands
        .dry_run(&t.admin, "note.create", json!({"nope": 1}))
        .await
        .unwrap_err();
    assert!(matches!(dry, CommandError::Invalid(_)));
}

#[tokio::test]
async fn a_caller_without_the_permission_is_refused() {
    let t = setup().await;
    let nobody = as_agent(&t, &[]);
    let err = t
        .commands
        .dry_run(&nobody, "note.create", json!({"data": note("a")}))
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::Forbidden { .. }));
    let err = t
        .commands
        .dry_run(&t.admin, "note.nope", json!({}))
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::NotFound(_)));
    // A visitor may dry-run only what a visitor may run.
    let visitor = Actor::visitor(vec!["note:write".to_owned()]);
    let err = t
        .commands
        .dry_run(
            &Ctx::system(visitor),
            "note.create",
            json!({"data": note("a")}),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::Forbidden { .. }));
}

#[tokio::test]
async fn an_agent_may_dry_run_an_ask_command_but_not_a_never_command() {
    let t = setup().await;
    let agent = as_agent(&t, &["note:write", "note:erase"]);
    // The write itself needs approval...
    let err = t
        .commands
        .run(&agent, "note.create", json!({"data": note("a")}))
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::NeedsApproval));
    // ...and its dry run is allowed, because it writes nothing.
    let out = t
        .commands
        .dry_run(&agent, "note.create", json!({"data": note("a")}))
        .await
        .unwrap();
    assert!(out.is_some());
    let err = t
        .commands
        .dry_run(&agent, "note.erase", json!({"id": "x"}))
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::Forbidden { .. }));
}

#[tokio::test]
async fn the_stored_data_is_shown_only_to_a_caller_who_may_read_the_type() {
    let t = setup().await;
    let made = t
        .commands
        .run(&t.admin, "note.create", json!({"data": note("one")}))
        .await
        .unwrap();
    // A role that may write notes but not read them: `after` is its own
    // input, `before` is the stored row and stays hidden.
    let mut writer = t.admin.actor.clone();
    writer.perms = vec!["note:write".to_owned()];
    let writer = Ctx::system(writer);
    let out = t
        .commands
        .dry_run(
            &writer,
            "note.update",
            json!({"id": made["id"], "data": note("two"), "version": 1}),
        )
        .await
        .unwrap()
        .unwrap();
    assert_eq!(out["before"], Value::Null);
    assert_eq!(out["after"], note("two"));
    let out = t
        .commands
        .dry_run(
            &writer,
            "note.delete",
            json!({"id": made["id"], "version": 1}),
        )
        .await
        .unwrap()
        .unwrap();
    assert_eq!(out, json!({"before": null, "after": null}));
}
