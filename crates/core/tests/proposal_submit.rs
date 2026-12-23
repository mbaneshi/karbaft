//! `submit`: the door for a non-human. A command it may run runs; an `Ask`
//! command that offers a dry run becomes a proposal a person decides; a
//! `Never` command is refused.

use karb_core::auth::{Actor, create_user};
use karb_core::clock::SystemClock;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::{Entity, EntityDef, EntityStore, crud_commands};
use karb_core::events::Bus;
use karb_core::inbox::InboxSource as _;
use karb_core::policy::RolePolicy;
use karb_core::proposal::{Proposals, Provenance, Submitted, Why};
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
    const RETENTION_DAYS: Option<u32> = Some(30);
}

#[derive(Deserialize, JsonSchema)]
struct Nothing {}

/// An `Auto` command: an agent runs it itself.
struct Peek;
#[async_trait::async_trait]
impl Command for Peek {
    const NAME: &'static str = "test.peek";
    const DESCRIPTION: &'static str = "reads nothing";
    const PERMISSION: &'static str = "note:write";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    type Input = Nothing;
    type Output = Value;
    async fn execute(&self, _ctx: &Ctx, _input: Nothing) -> Result<Value, CommandError> {
        Ok(json!({"peeked": true}))
    }
}

/// An `Ask` command that offers no dry run.
struct Blind;
#[async_trait::async_trait]
impl Command for Blind {
    const NAME: &'static str = "test.blind";
    const DESCRIPTION: &'static str = "writes without a preview";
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
    commands: Arc<Commands>,
    props: Proposals,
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
    let props = Proposals::new(pool.clone(), Arc::new(SystemClock));
    let mut commands = Commands::new(Arc::new(RolePolicy));
    for c in crud_commands(def.clone(), store.clone()) {
        commands.register_erased(c);
    }
    commands.register(Peek);
    commands.register(Blind);
    props.register_commands(&mut commands);
    let commands = Arc::new(commands);
    props.bind(&commands);
    T {
        _dir: dir,
        pool,
        commands,
        props,
        admin: Ctx::system(admin),
    }
}

fn agent(t: &T, perms: &[&str]) -> Ctx {
    let mut actor = Actor::agent_for(&t.admin.actor);
    actor.perms = perms.iter().map(|p| (*p).to_owned()).collect();
    Ctx::system(actor)
}

fn why(key: &str) -> Why<'_> {
    Why {
        origin: "assistant",
        key,
        summary: "یک یادداشت تازه",
        provenance: Provenance::Internal,
    }
}

fn note(title: &str) -> Value {
    json!({"data": {"title": title, "body": "b"}})
}

async fn rows(pool: &SqlitePool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM test_note")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn pending(t: &T) -> usize {
    t.props.pending(Some("assistant")).await.unwrap().len()
}

#[tokio::test]
async fn a_person_submitting_runs_the_command() {
    let t = setup().await;
    let out = t
        .props
        .submit(&t.admin, "note.create", note("a"), why("k1"))
        .await
        .unwrap();
    assert!(matches!(out, Submitted::Ran(ref v) if v["version"] == 1));
    assert_eq!(rows(&t.pool).await, 1);
    assert_eq!(pending(&t).await, 0);
}

#[tokio::test]
async fn an_agent_submitting_an_auto_command_runs_it() {
    let t = setup().await;
    let out = t
        .props
        .submit(
            &agent(&t, &["note:write"]),
            "test.peek",
            json!({}),
            why("k1"),
        )
        .await
        .unwrap();
    assert_eq!(out, Submitted::Ran(json!({"peeked": true})));
    assert_eq!(pending(&t).await, 0);
}

#[tokio::test]
async fn an_agent_submitting_an_ask_command_files_a_proposal() {
    let t = setup().await;
    let out = t
        .props
        .submit(
            &agent(&t, &["note:write"]),
            "note.create",
            note("a"),
            why("k1"),
        )
        .await
        .unwrap();
    let Submitted::Proposed(id) = out else {
        panic!("expected a proposal, got {out:?}");
    };
    // Nothing is written to the record; one proposal waits with the exact input.
    assert_eq!(rows(&t.pool).await, 0);
    let waiting = t.props.pending(Some("assistant")).await.unwrap();
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].id, id);
    assert_eq!(waiting[0].command, "note.create");
    assert_eq!(waiting[0].input, note("a"));
    assert_eq!(waiting[0].provenance, "internal");
    // The same request again is the same proposal.
    let again = t
        .props
        .submit(
            &agent(&t, &["note:write"]),
            "note.create",
            note("a"),
            why("k1"),
        )
        .await
        .unwrap();
    assert_eq!(again, Submitted::Proposed(id));
    assert_eq!(pending(&t).await, 1);
}

#[tokio::test]
async fn an_agent_submitting_a_never_command_is_refused() {
    let t = setup().await;
    let err = t
        .props
        .submit(
            &agent(&t, &["note:write", "note:erase"]),
            "note.erase",
            json!({"id": "x"}),
            why("k1"),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::Forbidden { .. }));
    assert_eq!(pending(&t).await, 0);
}

#[tokio::test]
async fn an_agent_without_the_permission_is_refused_and_nothing_is_filed() {
    let t = setup().await;
    let err = t
        .props
        .submit(&agent(&t, &[]), "note.create", note("a"), why("k1"))
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::Forbidden { .. }));
    let err = t
        .props
        .submit(
            &agent(&t, &["note:write"]),
            "note.nope",
            json!({}),
            why("k2"),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::NotFound(_)));
    assert_eq!(pending(&t).await, 0);
}

#[tokio::test]
async fn an_ask_command_without_a_dry_run_cannot_be_proposed() {
    let t = setup().await;
    let err = t
        .props
        .submit(
            &agent(&t, &["note:write"]),
            "test.blind",
            json!({}),
            why("k1"),
        )
        .await
        .unwrap_err();
    let CommandError::Forbidden { reason } = err else {
        panic!("expected a refusal, got {err:?}");
    };
    assert_eq!(
        reason,
        "test.blind cannot be proposed: it offers no dry run"
    );
    assert_eq!(pending(&t).await, 0);
}

#[tokio::test]
async fn invalid_input_is_refused_at_submit_with_the_commands_own_errors() {
    let t = setup().await;
    let bad = note(&"x".repeat(40));
    let wrote = t
        .commands
        .run(&t.admin, "note.create", bad.clone())
        .await
        .unwrap_err();
    let err = t
        .props
        .submit(&agent(&t, &["note:write"]), "note.create", bad, why("k1"))
        .await
        .unwrap_err();
    let (CommandError::Invalid(a), CommandError::Invalid(b)) = (&wrote, &err) else {
        panic!("both should be validation errors: {wrote:?} / {err:?}");
    };
    assert_eq!(a, b);
    assert_eq!(pending(&t).await, 0);
}

#[tokio::test]
async fn a_full_queue_is_refused_by_name() {
    let t = setup().await;
    t.props.limit("assistant", 1);
    let a = agent(&t, &["note:write"]);
    t.props
        .submit(&a, "note.create", note("a"), why("k1"))
        .await
        .unwrap();
    let err = t
        .props
        .submit(&a, "note.create", note("b"), why("k2"))
        .await
        .unwrap_err();
    let CommandError::Invalid(errors) = err else {
        panic!("expected the queue-full error, got {err:?}");
    };
    assert!(format!("{errors:?}").contains("approval.queue_full"));
}

#[tokio::test]
async fn the_approved_proposal_writes_the_record_as_the_person() {
    let t = setup().await;
    let out = t
        .props
        .submit(
            &agent(&t, &["note:write"]),
            "note.create",
            note("a"),
            why("k1"),
        )
        .await
        .unwrap();
    let Submitted::Proposed(id) = out else {
        panic!("expected a proposal");
    };
    t.commands
        .run(
            &t.admin,
            "proposal.decide",
            json!({"id": id, "approve": true}),
        )
        .await
        .unwrap();
    assert_eq!(rows(&t.pool).await, 1);
    // The record's event names the approver, under the proposal's cause.
    let (actor, cause): (String, Option<String>) = sqlx::query_as(
        "SELECT actor, cause FROM event_log WHERE event = 'note.created' ORDER BY seq DESC LIMIT 1",
    )
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(actor, t.admin.actor.sub);
    assert_eq!(cause.as_deref(), Some(format!("proposal:{id}").as_str()));
}

#[tokio::test]
async fn a_card_names_the_asking_person_and_nothing_else_about_them() {
    let t = setup().await;
    let sara = create_user(&t.pool, "sara", &test_password(), "admin")
        .await
        .unwrap();
    let asking = Ctx::system(Actor::agent_for(&sara));
    t.props
        .submit(&asking, "note.create", note("a"), why("k1"))
        .await
        .unwrap();
    let items = t.props.waiting(&t.admin, 10).await.unwrap();
    assert_eq!(items[0].detail["asked_by"], "sara");
    assert!(!items[0].detail.to_string().contains(&sara.sub));
}

#[tokio::test]
async fn a_card_of_a_person_who_is_gone_says_so_in_the_sites_language() {
    let t = setup().await;
    let mut gone = agent(&t, &["note:write"]);
    gone.actor.sub = "agent:no-such-person".to_owned();
    t.props
        .submit(&gone, "note.create", note("a"), why("k1"))
        .await
        .unwrap();
    let asked_by =
        async || t.props.waiting(&t.admin, 10).await.unwrap()[0].detail["asked_by"].clone();
    assert_eq!(asked_by().await, "کسی که دیگر اینجا نیست");
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version) VALUES ('languages', '{"base":"en"}', 1)"#,
    )
    .execute(&t.pool)
    .await
    .unwrap();
    assert_eq!(asked_by().await, "someone who has left");
}
