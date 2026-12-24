//! Run-once jobs (stage 3a, Task 2): written on the caller's transaction,
//! taken by the lane passes, retried with back-off, run again after a lapsed
//! lease, and never logged or evented with their input.

use chrono::{DateTime, Duration as Cd, TimeZone, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::Clock;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::ids::UuidV7;
use karb_core::jobs::{Flow, Jobs, Lane, Once, at, cancel_key, progress};
use karb_core::policy::RolePolicy;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::{Arc, Mutex};

struct MoveClock(Mutex<DateTime<Utc>>);
impl Clock for MoveClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}
impl MoveClock {
    fn advance(&self, d: Cd) {
        *self.0.lock().unwrap() += d;
    }
}

/// Each run: the command's name, the actor's kind and permissions, the cause
/// and the input.
type Seen = Arc<Mutex<Vec<(&'static str, ActorKind, Vec<String>, Option<String>, Value)>>>;

#[derive(Clone, Copy)]
enum Mode {
    Ok,
    Fail,
    Off,
}

macro_rules! named {
    ($t:ident, $n:literal, $mode:expr) => {
        struct $t(Seen);
        #[async_trait::async_trait]
        impl Command for $t {
            const NAME: &'static str = $n;
            const DESCRIPTION: &'static str = "Test run-once command.";
            const PERMISSION: &'static str = "test:system";
            const AUTONOMY: Autonomy = Autonomy::Auto;
            type Input = Value;
            type Output = Value;
            async fn execute(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
                self.0.lock().unwrap().push((
                    $n,
                    ctx.actor.kind,
                    ctx.actor.perms.clone(),
                    ctx.cause.clone(),
                    input,
                ));
                match $mode {
                    Mode::Ok => Ok(json!({"n": 1})),
                    Mode::Fail => Err(CommandError::Other(anyhow::anyhow!("failed"))),
                    Mode::Off => Err(CommandError::ModuleDisabled),
                }
            }
        }
    };
}
named!(OkCmd, "test.ok", Mode::Ok);
named!(FailCmd, "test.fail", Mode::Fail);
named!(OffCmd, "test.off", Mode::Off);

/// Reports progress, then (as a person would, meanwhile) asks for a stop, and
/// reports again. Returns what its input says: "ok" or anything else fails.
struct Stoppable(SqlitePool);
#[async_trait::async_trait]
impl Command for Stoppable {
    const NAME: &'static str = "test.stoppable";
    const DESCRIPTION: &'static str = "Test run-once command that sees a stop.";
    const PERMISSION: &'static str = "test:system";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    type Input = Value;
    type Output = Value;
    async fn execute(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
        let e = CommandError::Other;
        let id = ctx.cause.as_deref().unwrap().strip_prefix("once:").unwrap();
        assert_eq!(
            progress(&self.0, ctx, 1, Some(3), "first")
                .await
                .map_err(e)?,
            Flow::Go
        );
        sqlx::query("UPDATE job_once SET stop_requested = 1 WHERE id = ?")
            .bind(id)
            .execute(&self.0)
            .await
            .map_err(|x| CommandError::Other(x.into()))?;
        assert_eq!(
            progress(&self.0, ctx, 2, Some(3), "second")
                .await
                .map_err(CommandError::Other)?,
            Flow::Stop
        );
        if input["ret"] == "ok" {
            Ok(json!({}))
        } else {
            Err(CommandError::Other(anyhow::anyhow!("gave up")))
        }
    }
}

struct T {
    _dir: tempfile::TempDir,
    commands: Arc<Commands>,
    pool: SqlitePool,
    clock: Arc<MoveClock>,
    jobs: Jobs,
    seen: Seen,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let seen: Seen = Default::default();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(OkCmd(seen.clone()));
    commands.register(FailCmd(seen.clone()));
    commands.register(OffCmd(seen.clone()));
    commands.register(Stoppable(pool.clone()));
    commands.register(karb_core::jobs::Stop::new(pool.clone()));
    commands.register(karb_core::jobs::List::new(pool.clone()));
    let commands = Arc::new(commands);
    let clock = Arc::new(MoveClock(Mutex::new(
        Utc.with_ymd_and_hms(2026, 12, 21, 9, 0, 0).unwrap(),
    )));
    let jobs = Jobs::new(
        pool.clone(),
        clock.clone(),
        Arc::new(UuidV7),
        commands.clone(),
        vec![],
    )
    .unwrap();
    jobs.sync().await.unwrap();
    T {
        _dir: dir,
        commands,
        pool,
        clock,
        jobs,
        seen,
    }
}

fn ctx(t: &T) -> Ctx {
    Ctx {
        actor: Actor::system(),
        clock: t.clock.clone(),
        ids: Arc::new(UuidV7),
        cause: None,
        lang: None,
    }
}

fn once<'a>(key: &'a str, command: &'a str, input: &'a Value, at: DateTime<Utc>) -> Once<'a> {
    Once {
        key,
        command,
        input,
        perms: &["test:system"],
        at,
        lane: Lane::Default,
        attempts: 5,
    }
}

/// Schedules on a transaction of its own and commits it.
async fn schedule(t: &T, o: Once<'_>) -> String {
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    let id = at(&mut tx, &ctx(t), "test", o).await.unwrap();
    tx.commit().await.unwrap();
    id
}

async fn row(t: &T, id: &str) -> (String, i64, Option<String>, Option<String>) {
    sqlx::query_as("SELECT status, attempts, last_outcome, run_at FROM job_once WHERE id = ?")
        .bind(id)
        .fetch_one(&t.pool)
        .await
        .unwrap()
}

fn ran(t: &T) -> usize {
    t.seen.lock().unwrap().len()
}

#[tokio::test]
async fn a_job_runs_once_at_its_time_with_its_input() {
    let t = setup().await;
    let input = json!({"booking": "b-1"});
    let when = t.clock.now() + Cd::minutes(30);
    let id = schedule(&t, once("remind:b-1", "test.ok", &input, when)).await;

    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 0);
    t.clock.advance(Cd::minutes(29));
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 0);
    // Another lane does not take it.
    t.clock.advance(Cd::minutes(1));
    assert_eq!(t.jobs.run_due_in(Lane::Network).await.unwrap(), 0);
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 1);
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 0);
    t.clock.advance(Cd::hours(2));
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 0);

    assert_eq!(ran(&t), 1);
    assert_eq!(t.seen.lock().unwrap()[0].4, input);
    let (status, attempts, outcome, _) = row(&t, &id).await;
    assert_eq!(
        (status.as_str(), attempts, outcome.as_deref()),
        ("done", 1, Some("ok"))
    );
}

#[tokio::test]
async fn a_job_scheduled_in_a_rolled_back_transaction_never_runs() {
    let t = setup().await;
    let input = json!({});
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    at(
        &mut tx,
        &ctx(&t),
        "test",
        once("k", "test.ok", &input, t.clock.now()),
    )
    .await
    .unwrap();
    tx.rollback().await.unwrap();

    t.clock.advance(Cd::hours(1));
    assert_eq!(t.jobs.run_due().await.unwrap(), 0);
    assert_eq!(ran(&t), 0);
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM job_once")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    let events: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE entity_type = 'job_once'")
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!((rows, events), (0, 0));
}

#[tokio::test]
async fn the_same_key_twice_is_one_job() {
    let t = setup().await;
    let input = json!({});
    let now = t.clock.now();
    let a = schedule(&t, once("k", "test.ok", &input, now)).await;
    let b = schedule(&t, once("k", "test.ok", &input, now + Cd::hours(1))).await;
    assert_eq!(a, b);
    // The same key in another module is another job.
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    let c = at(
        &mut tx,
        &ctx(&t),
        "other",
        once("k", "test.ok", &input, now),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_ne!(a, c);

    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM job_once WHERE module = 'test'")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(rows, 1);
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 2);
}

#[tokio::test]
async fn a_finished_key_can_be_scheduled_again() {
    let t = setup().await;
    let input = json!({});
    let a = schedule(&t, once("k", "test.ok", &input, t.clock.now())).await;
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 1);
    let b = schedule(&t, once("k", "test.ok", &input, t.clock.now())).await;
    assert_ne!(a, b);
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 1);
    assert_eq!(ran(&t), 2);
    // A cancelled key too.
    let c = schedule(&t, once("j", "test.ok", &input, t.clock.now())).await;
    assert!(
        cancel_key(&mut t.pool.acquire().await.unwrap(), &ctx(&t), "test", "j")
            .await
            .unwrap()
    );
    let d = schedule(&t, once("j", "test.ok", &input, t.clock.now())).await;
    assert_ne!(c, d);
}

#[tokio::test]
async fn a_failing_job_is_retried_with_back_off_then_marked_failed() {
    let t = setup().await;
    let input = json!({});
    let id = schedule(&t, once("k", "test.fail", &input, t.clock.now())).await;

    // Attempts 1 to 4 fail and wait 30 s, 2 min, 10 min, 1 h.
    for (n, wait) in [
        Cd::seconds(30),
        Cd::minutes(2),
        Cd::minutes(10),
        Cd::hours(1),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 1);
        let (status, attempts, outcome, run_at) = row(&t, &id).await;
        assert_eq!(status, "pending");
        assert_eq!(attempts, i64::try_from(n).unwrap() + 1);
        assert_eq!(outcome.as_deref(), Some("internal"));
        assert_eq!(
            run_at.unwrap(),
            karb_core::clock::to_db(t.clock.now() + wait)
        );
        t.clock.advance(wait - Cd::seconds(1));
        assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 0);
        t.clock.advance(Cd::seconds(1));
    }
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 1);
    let (status, attempts, ..) = row(&t, &id).await;
    assert_eq!((status.as_str(), attempts), ("failed", 5));
    t.clock.advance(Cd::days(1));
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 0);
    assert_eq!(ran(&t), 5);

    // The declaring code may ask for fewer attempts.
    let mut o = once("one", "test.fail", &input, t.clock.now());
    o.attempts = 1;
    let one = schedule(&t, o).await;
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 1);
    assert_eq!(row(&t, &one).await.0, "failed");

    // A command whose module is off, or that is not registered, is not retried.
    let off = schedule(&t, once("off", "test.off", &input, t.clock.now())).await;
    let gone = schedule(&t, once("gone", "test.gone", &input, t.clock.now())).await;
    t.jobs.run_due_in(Lane::Default).await.unwrap();
    for id in [off, gone] {
        let (status, attempts, outcome, _) = row(&t, &id).await;
        assert_eq!(
            (status.as_str(), attempts, outcome.as_deref()),
            ("failed", 1, Some("skipped"))
        );
    }
}

#[tokio::test]
async fn a_run_cut_short_runs_again_once_after_its_lease() {
    let t = setup().await;
    let input = json!({});
    let id = schedule(&t, once("k", "test.ok", &input, t.clock.now())).await;
    // A pass claimed it, then the process stopped before the run finished.
    sqlx::query(
        "UPDATE job_once SET status = 'running', attempts = 1, lease_until = ? WHERE id = ?",
    )
    .bind(karb_core::clock::to_db(t.clock.now() + Cd::minutes(10)))
    .bind(&id)
    .execute(&t.pool)
    .await
    .unwrap();

    t.clock.advance(Cd::minutes(9));
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 0);
    t.clock.advance(Cd::minutes(1));
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 1);
    let (status, attempts, outcome, _) = row(&t, &id).await;
    assert_eq!(
        (status.as_str(), attempts, outcome.as_deref()),
        ("done", 2, Some("ok"))
    );
    t.clock.advance(Cd::hours(1));
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 0);
    assert_eq!(ran(&t), 1);
}

#[tokio::test]
async fn a_cancelled_key_does_not_run() {
    let t = setup().await;
    let input = json!({});
    let id = schedule(&t, once("k", "test.ok", &input, t.clock.now())).await;
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    assert!(cancel_key(&mut tx, &ctx(&t), "test", "k").await.unwrap());
    tx.commit().await.unwrap();
    // Nothing left to cancel.
    let mut conn = t.pool.acquire().await.unwrap();
    assert!(!cancel_key(&mut conn, &ctx(&t), "test", "k").await.unwrap());
    assert!(
        !cancel_key(&mut conn, &ctx(&t), "test", "none")
            .await
            .unwrap()
    );
    drop(conn);

    t.clock.advance(Cd::hours(1));
    assert_eq!(t.jobs.run_due().await.unwrap(), 0);
    assert_eq!(ran(&t), 0);
    assert_eq!(row(&t, &id).await.0, "cancelled");
    let events: Vec<String> = sqlx::query_scalar(
        "SELECT event FROM event_log WHERE entity_type = 'job_once' AND entity_id = ? ORDER BY seq",
    )
    .bind(&id)
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(events, ["job_once.scheduled", "job_once.cancelled"]);
}

#[tokio::test]
async fn the_job_runs_as_the_system_with_the_given_permissions_and_cause() {
    let t = setup().await;
    let input = json!({});
    let mut o = once("k", "test.ok", &input, t.clock.now());
    o.perms = &["test:system", "test:other"];
    o.lane = Lane::Heavy;
    let id = schedule(&t, o).await;
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 0);
    assert_eq!(t.jobs.run_due_in(Lane::Heavy).await.unwrap(), 1);
    let first = t.seen.lock().unwrap()[0].clone();
    assert_eq!(first.1, ActorKind::System);
    assert_eq!(first.2, ["test:system", "test:other"]);
    assert_eq!(first.3, Some(format!("once:{id}")));
}

#[tokio::test]
async fn a_job_without_the_permission_it_needs_fails_without_retry() {
    let t = setup().await;
    let input = json!({});
    let mut o = once("nope", "test.ok", &input, t.clock.now());
    o.perms = &["test:other"];
    let nope = schedule(&t, o).await;
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 1);
    t.clock.advance(Cd::days(1));
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 0);
    assert_eq!(ran(&t), 0);
    let (status, attempts, outcome, _) = row(&t, &nope).await;
    assert_eq!(
        (status.as_str(), attempts, outcome.as_deref()),
        ("failed", 1, Some("auth.forbidden"))
    );
}

#[tokio::test]
async fn two_passes_at_once_run_a_due_job_once() {
    let t = setup().await;
    let id = schedule(&t, once("k", "test.ok", &json!({}), t.clock.now())).await;
    let (a, b) = tokio::join!(
        t.jobs.run_due_in(Lane::Default),
        t.jobs.run_due_in(Lane::Default)
    );
    assert_eq!(a.unwrap() + b.unwrap(), 1);
    assert_eq!(ran(&t), 1);
    let (status, attempts, ..) = row(&t, &id).await;
    assert_eq!((status.as_str(), attempts), ("done", 1));
}

/// A stored permission list is checked again when the job runs, by the same
/// rule as at scheduling: a row that fails it ends failed, skipped, unrun.
#[tokio::test]
async fn a_stored_permission_list_that_breaks_the_rule_is_not_run() {
    let t = setup().await;
    let nine = json!([
        "a:a",
        "a:b",
        "a:c",
        "a:d",
        "a:e",
        "a:f",
        "a:g",
        "a:h",
        "test:system"
    ]);
    let bad = [
        json!(["*:*"]),
        json!(["test:*"]),
        json!([]),
        json!(["test"]),
        nine,
        json!("test:system"),
    ];
    let mut ids = Vec::new();
    for (i, perms) in bad.iter().enumerate() {
        let id = schedule(
            &t,
            once(&format!("k{i}"), "test.ok", &json!({}), t.clock.now()),
        )
        .await;
        sqlx::query("UPDATE job_once SET perms = ? WHERE id = ?")
            .bind(perms.to_string())
            .bind(&id)
            .execute(&t.pool)
            .await
            .unwrap();
        ids.push(id);
    }
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), bad.len());
    t.clock.advance(Cd::days(1));
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 0);
    assert_eq!(ran(&t), 0);
    for id in &ids {
        let (status, attempts, outcome, _) = row(&t, id).await;
        assert_eq!(
            (status.as_str(), attempts, outcome.as_deref()),
            ("failed", 1, Some("skipped")),
            "{id}"
        );
    }
}

/// Scheduling `o` is refused and writes neither a row nor an event.
async fn refused(t: &T, o: Once<'_>) {
    let mut conn = t.pool.acquire().await.unwrap();
    assert!(at(&mut conn, &ctx(t), "test", o).await.is_err());
    let written: i64 = sqlx::query_scalar(
        "SELECT (SELECT COUNT(*) FROM job_once)
              + (SELECT COUNT(*) FROM event_log WHERE entity_type = 'job_once')",
    )
    .fetch_one(&mut *conn)
    .await
    .unwrap();
    assert_eq!(written, 0);
}

#[tokio::test]
async fn a_job_cannot_be_scheduled_with_a_wildcard_permission() {
    let t = setup().await;
    let input = json!({});
    for perms in [&["*:*"][..], &["crm:*"], &["test:system", "*"]] {
        refused(
            &t,
            Once {
                perms,
                ..once("k", "test.ok", &input, t.clock.now())
            },
        )
        .await;
    }
}

#[tokio::test]
async fn a_malformed_or_empty_permission_list_is_refused() {
    let t = setup().await;
    let input = json!({});
    let nine: &'static [&'static str] = &[
        "a:a", "a:b", "a:c", "a:d", "a:e", "a:f", "a:g", "a:h", "a:i",
    ];
    for perms in [
        &[][..],
        nine,
        &["test"],
        &[":system"],
        &["test:"],
        &["Test:system"],
        &["test:sys tem"],
        &["test:system:x"],
    ] {
        refused(
            &t,
            Once {
                perms,
                ..once("k", "test.ok", &input, t.clock.now())
            },
        )
        .await;
    }
    // Eight well-formed permissions are accepted.
    let eight: &'static [&'static str] = &[
        "a:a",
        "a:b",
        "a:c",
        "a:d",
        "a:e",
        "a.b:c_d",
        "a:g",
        "test:system",
    ];
    schedule(
        &t,
        Once {
            perms: eight,
            ..once("k", "test.ok", &input, t.clock.now())
        },
    )
    .await;
}

#[tokio::test]
async fn a_key_with_other_characters_is_refused() {
    let t = setup().await;
    let input = json!({});
    let long = "k".repeat(129);
    for key in ["", long.as_str(), "Remind:b-1", "remind:علی", "a/b", "a b"] {
        refused(&t, once(key, "test.ok", &input, t.clock.now())).await;
    }
    schedule(&t, once("hold:ref-1.2_x", "test.ok", &input, t.clock.now())).await;
}

#[tokio::test]
async fn a_run_cut_short_at_its_last_attempt_is_not_run_again() {
    let t = setup().await;
    let input = json!({});
    let mut o = once("k", "test.ok", &input, t.clock.now());
    o.attempts = 2;
    let id = schedule(&t, o).await;
    // The last attempt was claimed, then the process stopped.
    sqlx::query(
        "UPDATE job_once SET status = 'running', attempts = 2, lease_until = ? WHERE id = ?",
    )
    .bind(karb_core::clock::to_db(t.clock.now() + Cd::minutes(10)))
    .bind(&id)
    .execute(&t.pool)
    .await
    .unwrap();
    t.clock.advance(Cd::minutes(10));
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 0);
    t.clock.advance(Cd::hours(1));
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 0);
    assert_eq!(ran(&t), 0);
    let (status, attempts, outcome, _) = row(&t, &id).await;
    assert_eq!(
        (status.as_str(), attempts, outcome.as_deref()),
        ("failed", 2, Some("interrupted"))
    );
}

#[tokio::test]
async fn bad_requests_are_refused() {
    let t = setup().await;
    let input = json!({});
    let long = "k".repeat(129);
    let now = t.clock.now();
    let mut conn = t.pool.acquire().await.unwrap();
    for (module, o) in [
        ("test", once("", "test.ok", &input, now)),
        ("test", once(&long, "test.ok", &input, now)),
        ("", once("k", "test.ok", &input, now)),
        ("test", once("k", "", &input, now)),
        (
            "test",
            Once {
                attempts: 0,
                ..once("k", "test.ok", &input, now)
            },
        ),
        (
            "test",
            Once {
                attempts: 6,
                ..once("k", "test.ok", &input, now)
            },
        ),
    ] {
        assert!(at(&mut conn, &ctx(&t), module, o).await.is_err());
    }
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM job_once")
        .fetch_one(&mut *conn)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}

#[tokio::test]
async fn next_wait_counts_run_once_jobs() {
    let t = setup().await;
    let input = json!({});
    assert_eq!(
        t.jobs.next_wait_in(Lane::Network).await.unwrap().as_secs(),
        60
    );
    let mut o = once("k", "test.ok", &input, t.clock.now() + Cd::seconds(7));
    o.lane = Lane::Network;
    schedule(&t, o).await;
    assert_eq!(
        t.jobs.next_wait_in(Lane::Network).await.unwrap().as_secs(),
        7
    );
    assert_eq!(
        t.jobs.next_wait_in(Lane::Default).await.unwrap().as_secs(),
        60
    );
    t.clock.advance(Cd::seconds(30));
    assert_eq!(
        t.jobs.next_wait_in(Lane::Network).await.unwrap().as_secs(),
        1
    );
}

// ------------------------------------------------- progress, stop, list

fn owner() -> Actor {
    Actor {
        sub: "owner".to_owned(),
        username: "owner".to_owned(),
        perms: vec!["*:*".to_owned()],
        kind: ActorKind::Human,
    }
}

fn ctx_as(t: &T, actor: Actor, cause: Option<String>) -> Ctx {
    Ctx {
        actor,
        clock: t.clock.clone(),
        ids: Arc::new(UuidV7),
        cause,
        lang: None,
    }
}

async fn make_running(t: &T, id: &str, lease: DateTime<Utc>) {
    sqlx::query(
        "UPDATE job_once SET status = 'running', attempts = 1, lease_until = ? WHERE id = ?",
    )
    .bind(karb_core::clock::to_db(lease))
    .bind(id)
    .execute(&t.pool)
    .await
    .unwrap();
}

async fn progress_row(t: &T, id: &str) -> (Option<String>, Option<String>) {
    sqlx::query_as("SELECT progress, lease_until FROM job_once WHERE id = ?")
        .bind(id)
        .fetch_one(&t.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn progress_is_recorded_and_renews_the_lease() {
    let t = setup().await;
    let input = json!({});
    let id = schedule(&t, once("k", "test.ok", &input, t.clock.now())).await;
    make_running(&t, &id, t.clock.now() + Cd::minutes(1)).await;
    let c = ctx_as(&t, Actor::system(), Some(format!("once:{id}")));

    assert_eq!(
        progress(&t.pool, &c, 2, Some(5), "copy").await.unwrap(),
        Flow::Go
    );
    let (p, lease) = progress_row(&t, &id).await;
    let p: Value = serde_json::from_str(&p.unwrap()).unwrap();
    assert_eq!(p, json!({"done": 2, "total": 5, "step": "copy"}));
    assert_eq!(
        lease.unwrap(),
        karb_core::clock::to_db(t.clock.now() + Cd::minutes(10))
    );

    // Within the same second nothing is written.
    t.clock.advance(Cd::milliseconds(500));
    assert_eq!(
        progress(&t.pool, &c, 3, None, "copy").await.unwrap(),
        Flow::Go
    );
    let (p, _) = progress_row(&t, &id).await;
    assert!(p.unwrap().contains("\"done\":2"));
    // A second later it is, with no total.
    t.clock.advance(Cd::milliseconds(500));
    progress(&t.pool, &c, 4, None, "copy").await.unwrap();
    let (p, lease) = progress_row(&t, &id).await;
    let p: Value = serde_json::from_str(&p.unwrap()).unwrap();
    assert_eq!(p, json!({"done": 4, "total": null, "step": "copy"}));
    assert_eq!(
        lease.unwrap(),
        karb_core::clock::to_db(t.clock.now() + Cd::minutes(10))
    );

    // A step outside the allowed characters, or too long, is refused.
    t.clock.advance(Cd::seconds(5));
    let long = "a".repeat(65);
    for bad in ["Copy", "نام", "a b", long.as_str()] {
        assert!(progress(&t.pool, &c, 5, None, bad).await.is_err());
    }
    // Progress writes no event.
    let events: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE entity_type = 'job_once'")
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(events, 1);
}

#[tokio::test]
async fn progress_outside_a_job_does_nothing() {
    let t = setup().await;
    let input = json!({});
    let id = schedule(&t, once("k", "test.ok", &input, t.clock.now())).await;
    make_running(&t, &id, t.clock.now() + Cd::minutes(1)).await;
    let before = progress_row(&t, &id).await;
    for cause in [None, Some("job:x".to_owned())] {
        let c = ctx_as(&t, Actor::system(), cause);
        assert_eq!(
            progress(&t.pool, &c, 1, Some(2), "x").await.unwrap(),
            Flow::Go
        );
    }
    assert_eq!(progress_row(&t, &id).await, before);
}

#[tokio::test]
async fn progress_answers_stop_for_a_job_that_is_no_longer_running() {
    let t = setup().await;
    let input = json!({});
    let now = t.clock.now();
    // A job whose row says it ended while its command was still at work: the
    // command is told to stop, on the write path and on the read path alike.
    for (i, status) in ["cancelled", "failed", "done", "pending"]
        .iter()
        .enumerate()
    {
        let id = schedule(&t, once(&format!("k{i}"), "test.ok", &input, now)).await;
        make_running(&t, &id, now + Cd::minutes(1)).await;
        let c = ctx_as(&t, Actor::system(), Some(format!("once:{id}")));
        assert_eq!(
            progress(&t.pool, &c, 1, Some(4), "a").await.unwrap(),
            Flow::Go
        );
        let before = progress_row(&t, &id).await;
        sqlx::query("UPDATE job_once SET status = ? WHERE id = ?")
            .bind(status)
            .bind(&id)
            .execute(&t.pool)
            .await
            .unwrap();
        // Within the same second: no write, the row is only read.
        assert_eq!(
            progress(&t.pool, &c, 2, Some(4), "b").await.unwrap(),
            Flow::Stop,
            "{status}, read"
        );
        t.clock.advance(Cd::seconds(2));
        assert_eq!(
            progress(&t.pool, &c, 3, Some(4), "c").await.unwrap(),
            Flow::Stop,
            "{status}, write"
        );
        // A job that is not running takes no progress and no new lease.
        assert_eq!(progress_row(&t, &id).await, before, "{status}");
    }
    // A job whose row is gone.
    let c = ctx_as(&t, Actor::system(), Some("once:nope".to_owned()));
    assert_eq!(
        progress(&t.pool, &c, 1, None, "a").await.unwrap(),
        Flow::Stop
    );
}

#[tokio::test]
async fn a_stopped_job_ends_cancelled_and_is_not_retried() {
    let t = setup().await;
    let a = schedule(
        &t,
        once(
            "a",
            "test.stoppable",
            &json!({"ret": "fail"}),
            t.clock.now(),
        ),
    )
    .await;
    let b = schedule(
        &t,
        once("b", "test.stoppable", &json!({"ret": "ok"}), t.clock.now()),
    )
    .await;
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 2);
    // An error while a stop was asked for ends cancelled; a command that
    // finished its work anyway ends done, and the row says a stop came late.
    for (id, want) in [
        (&a, ("cancelled", 1, Some("stopped"))),
        (&b, ("done", 1, Some("ok_after_stop"))),
    ] {
        let (status, attempts, outcome, _) = row(&t, id).await;
        assert_eq!((status.as_str(), attempts, outcome.as_deref()), want);
        let finished: Option<String> =
            sqlx::query_scalar("SELECT finished_at FROM job_once WHERE id = ?")
                .bind(id)
                .fetch_one(&t.pool)
                .await
                .unwrap();
        assert!(finished.is_some());
    }
    t.clock.advance(Cd::days(1));
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 0);
}

#[tokio::test]
async fn stopping_a_pending_job_cancels_it() {
    let t = setup().await;
    let secret = "secret-7f3a9c";
    let input = json!({"name": secret});
    let id = schedule(
        &t,
        once("k", "test.ok", &input, t.clock.now() + Cd::hours(1)),
    )
    .await;
    let c = ctx_as(&t, owner(), None);
    let out = t
        .commands
        .run(&c, "job.stop", json!({"id": id}))
        .await
        .unwrap();
    assert_eq!(out["status"], "cancelled");
    let (status, _, outcome, _) = row(&t, &id).await;
    assert_eq!(
        (status.as_str(), outcome.as_deref()),
        ("cancelled", Some("stopped"))
    );
    t.clock.advance(Cd::hours(2));
    assert_eq!(t.jobs.run_due_in(Lane::Default).await.unwrap(), 0);
    let ev: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT event, after FROM event_log WHERE entity_type = 'job_once' AND entity_id = ? ORDER BY seq",
    )
    .bind(&id)
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(ev[1].0, "job_once.cancelled");
    let after: Value = serde_json::from_str(ev[1].1.as_ref().unwrap()).unwrap();
    assert_eq!(
        after,
        json!({"module": "test", "key": "k", "command": "test.ok", "status": "cancelled"})
    );
    assert!(!ev[1].1.as_ref().unwrap().contains(secret));

    // A finished job is refused; an unknown id is not found.
    let r = t.commands.run(&c, "job.stop", json!({"id": id})).await;
    assert!(matches!(r, Err(CommandError::Invalid(_))));
    let r = t.commands.run(&c, "job.stop", json!({"id": "nope"})).await;
    assert!(matches!(r, Err(CommandError::NotFound(_))));
    let r = t
        .commands
        .run(&c, "job.stop", json!({"id": id, "x": 1}))
        .await;
    assert!(matches!(r, Err(CommandError::Invalid(_))));

    // A running job gets the request, and its event says so.
    let run = schedule(&t, once("r", "test.ok", &input, t.clock.now())).await;
    make_running(&t, &run, t.clock.now() + Cd::minutes(5)).await;
    let out = t
        .commands
        .run(&c, "job.stop", json!({"id": run}))
        .await
        .unwrap();
    assert_eq!(out["status"], "running");
    let flag: i64 = sqlx::query_scalar("SELECT stop_requested FROM job_once WHERE id = ?")
        .bind(&run)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(flag, 1);
    assert_eq!(row(&t, &run).await.0, "running");
    let last: String = sqlx::query_scalar(
        "SELECT event FROM event_log WHERE entity_id = ? ORDER BY seq DESC LIMIT 1",
    )
    .bind(&run)
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(last, "job_once.stop_requested");
    // The running job sees it at its next report.
    let pc = ctx_as(&t, Actor::system(), Some(format!("once:{run}")));
    assert_eq!(
        progress(&t.pool, &pc, 1, None, "x").await.unwrap(),
        Flow::Stop
    );
}

#[tokio::test]
async fn the_list_shows_run_once_jobs_without_their_input() {
    let t = setup().await;
    let secret = "secret-7f3a9c-customer-name";
    let input = json!({"name": secret});
    let now = t.clock.now();
    let pending = schedule(&t, once("p", "test.ok", &input, now + Cd::hours(1))).await;
    let running = schedule(&t, once("r", "test.ok", &input, now)).await;
    make_running(&t, &running, now + Cd::minutes(5)).await;
    let done = schedule(&t, once("d", "test.ok", &input, now)).await;
    let old = schedule(&t, once("o", "test.ok", &input, now)).await;
    // `d` and `o` run; `o` finished two days ago.
    t.jobs.run_due_in(Lane::Default).await.unwrap();
    sqlx::query("UPDATE job_once SET finished_at = ? WHERE id = ?")
        .bind(karb_core::clock::to_db(now - Cd::days(2)))
        .bind(&old)
        .execute(&t.pool)
        .await
        .unwrap();
    let c = ctx_as(&t, owner(), None);
    let out = t.commands.run(&c, "job.list", json!({})).await.unwrap();
    assert!(out["items"].as_array().unwrap().is_empty());
    let list = out["once"].as_array().unwrap();
    let ids: Vec<&str> = list.iter().map(|j| j["id"].as_str().unwrap()).collect();
    assert_eq!(list.len(), 3, "{ids:?}");
    for id in [&pending, &running, &done] {
        assert!(ids.contains(&id.as_str()));
    }
    let d = list.iter().find(|j| j["id"] == done.as_str()).unwrap();
    assert_eq!(d["status"], "done");
    assert_eq!(d["last_outcome"], "ok");
    assert_eq!(d["attempts"], 1);
    for key in ["module", "key", "command", "lane", "run_at", "progress"] {
        assert!(d.get(key).is_some(), "missing {key}");
    }
    assert!(d.get("input").is_none() && d.get("perms").is_none());
    assert!(!out.to_string().contains(secret));
}

#[tokio::test]
async fn an_agent_can_neither_stop_nor_list() {
    let t = setup().await;
    let id = schedule(&t, once("k", "test.ok", &json!({}), t.clock.now())).await;
    let c = ctx_as(&t, Actor::agent_for(&owner()), None);
    let r = t.commands.run(&c, "job.stop", json!({"id": id})).await;
    assert!(matches!(r, Err(CommandError::Forbidden { .. })));
    let r = t.commands.run(&c, "job.list", json!({})).await;
    assert!(matches!(r, Err(CommandError::Forbidden { .. })));
    assert_eq!(row(&t, &id).await.0, "pending");
}

#[tokio::test]
async fn a_stopped_job_cut_short_is_cancelled_not_run_again() {
    let t = setup().await;
    let input = json!({});
    let a = schedule(&t, once("a", "test.ok", &input, t.clock.now())).await;
    let b = schedule(&t, once("b", "test.ok", &input, t.clock.now())).await;
    for (id, attempts) in [(&a, 1), (&b, 5)] {
        sqlx::query(
            "UPDATE job_once SET status = 'running', attempts = ?, stop_requested = 1,
             lease_until = ? WHERE id = ?",
        )
        .bind(attempts)
        .bind(karb_core::clock::to_db(t.clock.now() + Cd::minutes(10)))
        .bind(id)
        .execute(&t.pool)
        .await
        .unwrap();
    }
    t.clock.advance(Cd::minutes(11));
    t.jobs.run_due_in(Lane::Default).await.unwrap();
    t.clock.advance(Cd::hours(1));
    t.jobs.run_due_in(Lane::Default).await.unwrap();
    assert_eq!(ran(&t), 0);
    for (id, attempts) in [(&a, 1), (&b, 5)] {
        let (status, n, outcome, _) = row(&t, id).await;
        assert_eq!(
            (status.as_str(), n, outcome.as_deref()),
            ("cancelled", attempts, Some("stopped"))
        );
        let (finished, lease): (Option<String>, Option<String>) =
            sqlx::query_as("SELECT finished_at, lease_until FROM job_once WHERE id = ?")
                .bind(id)
                .fetch_one(&t.pool)
                .await
                .unwrap();
        assert!(finished.is_some() && lease.is_none());
    }
}

#[tokio::test]
async fn progress_on_a_job_that_is_not_running_changes_nothing() {
    let t = setup().await;
    let input = json!({});
    let pending = schedule(
        &t,
        once("p", "test.ok", &input, t.clock.now() + Cd::hours(1)),
    )
    .await;
    let done = schedule(&t, once("d", "test.ok", &input, t.clock.now())).await;
    t.jobs.run_due_in(Lane::Default).await.unwrap();
    assert_eq!(row(&t, &done).await.0, "done");
    for id in [&pending, &done] {
        let before = progress_row(&t, id).await;
        let c = ctx_as(&t, Actor::system(), Some(format!("once:{id}")));
        assert_eq!(
            progress(&t.pool, &c, 1, Some(2), "x").await.unwrap(),
            Flow::Stop
        );
        assert_eq!(progress_row(&t, id).await, before);
    }
}

#[tokio::test]
async fn running_jobs_stay_in_the_list_behind_a_large_backlog() {
    let t = setup().await;
    let now = t.clock.now();
    let running = schedule(&t, once("r", "test.ok", &json!({}), now)).await;
    make_running(&t, &running, now + Cd::minutes(5)).await;
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    for i in 0..600 {
        sqlx::query(
            "INSERT INTO job_once (id, module, key, command, input, perms, lane, status,
                                   run_at, max_attempts, created_at)
             VALUES (?, 'test', ?, 'test.ok', '{}', '[\"test:system\"]', 'default', 'pending',
                     ?, 5, ?)",
        )
        .bind(format!("f{i}"))
        .bind(format!("f{i}"))
        .bind(karb_core::clock::to_db(now + Cd::days(30) + Cd::minutes(i)))
        .bind(karb_core::clock::to_db(now))
        .execute(&mut *tx)
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();
    let c = ctx_as(&t, owner(), None);
    let out = t.commands.run(&c, "job.list", json!({})).await.unwrap();
    let list = out["once"].as_array().unwrap();
    assert_eq!(list[0]["id"], running.as_str());
    assert_eq!(list.len(), 300);
}

/// Rows written straight to the table: `n` jobs of one status, with ids and
/// keys `<prefix><i>`, each a minute after the one before.
async fn fill(t: &T, prefix: &str, n: i64, status: &str, first: DateTime<Utc>) {
    let finished = status != "pending";
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    for i in 0..n {
        let at = karb_core::clock::to_db(first + Cd::minutes(i));
        sqlx::query(
            "INSERT INTO job_once (id, module, key, command, input, perms, lane, status,
                                   run_at, max_attempts, created_at, finished_at)
             VALUES (?, 'test', ?, 'test.ok', '{}', '[\"test:system\"]', 'default', ?,
                     ?, 5, ?, ?)",
        )
        .bind(format!("{prefix}{i}"))
        .bind(format!("{prefix}{i}"))
        .bind(status)
        .bind(&at)
        .bind(&at)
        .bind(finished.then_some(&at))
        .execute(&mut *tx)
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();
}

async fn listed(t: &T) -> Vec<(String, String)> {
    let c = ctx_as(t, owner(), None);
    let out = t.commands.run(&c, "job.list", json!({})).await.unwrap();
    out["once"]
        .as_array()
        .unwrap()
        .iter()
        .map(|j| {
            (
                j["id"].as_str().unwrap().to_owned(),
                j["status"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[tokio::test]
async fn a_long_queue_of_waiting_jobs_does_not_hide_the_finished_ones() {
    let t = setup().await;
    let now = t.clock.now();
    fill(&t, "w", 600, "pending", now + Cd::days(30)).await;
    fill(&t, "d", 3, "done", now - Cd::hours(2)).await;
    fill(&t, "x", 2, "failed", now - Cd::hours(1)).await;
    let list = listed(&t).await;
    let ended: Vec<&str> = list
        .iter()
        .filter(|(_, s)| s != "pending")
        .map(|(id, _)| id.as_str())
        .collect();
    // Every finished job is there, the newest first, after the waiting ones.
    assert_eq!(ended, ["x1", "x0", "d2", "d1", "d0"]);
    let waiting = list.iter().take_while(|(_, s)| s == "pending").count();
    assert_eq!(waiting, list.len() - 5);
    // The waiting ones shown are the next to run.
    assert_eq!(list[0].0, "w0");
    assert_eq!(waiting, 300);
}

#[tokio::test]
async fn many_finished_jobs_do_not_hide_the_waiting_ones() {
    let t = setup().await;
    let now = t.clock.now();
    fill(&t, "d", 700, "done", now - Cd::hours(20)).await;
    fill(&t, "w", 2, "pending", now + Cd::hours(1)).await;
    let list = listed(&t).await;
    assert_eq!(list[0].0, "w0");
    assert_eq!(list[1].0, "w1");
    // The finished ones shown are the latest, and they have a limit of their own.
    assert_eq!(list[2].0, "d699");
    let done = list.len() - 2;
    assert_eq!(done, 200);
    assert!(list[2..].iter().all(|(_, s)| s == "done"));
}

// ---------------------------------------------------------------- logs

/// Every log event of this test binary, with the thread that wrote it.
static LOGS: Mutex<Vec<(std::thread::ThreadId, String)>> = Mutex::new(Vec::new());

/// The process-wide subscriber, installed once. A global one, because a
/// thread-scoped subscriber misses log lines whose interest another test's
/// thread cached first, with no subscriber.
struct Rec;

struct Fields<'a>(&'a mut String);
impl tracing::field::Visit for Fields<'_> {
    fn record_debug(&mut self, f: &tracing::field::Field, v: &dyn std::fmt::Debug) {
        use std::fmt::Write;
        let _ = write!(self.0, "{}={:?} ", f.name(), v);
    }
}

impl tracing::Subscriber for Rec {
    fn enabled(&self, _: &tracing::Metadata<'_>) -> bool {
        true
    }
    fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }
    fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
    fn event(&self, e: &tracing::Event<'_>) {
        let mut s = String::new();
        e.record(&mut Fields(&mut s));
        LOGS.lock().unwrap().push((std::thread::current().id(), s));
    }
    fn enter(&self, _: &tracing::span::Id) {}
    fn exit(&self, _: &tracing::span::Id) {}
}

#[tokio::test]
async fn no_event_or_log_carries_the_input() {
    tracing::subscriber::set_global_default(Rec).unwrap();
    let t = setup().await;
    let secret = "secret-7f3a9c-customer-name";
    let input = json!({"name": secret});
    let mut o = once("fail", "test.fail", &input, t.clock.now());
    o.attempts = 2;
    schedule(&t, o).await;
    schedule(&t, once("ok", "test.ok", &input, t.clock.now())).await;
    schedule(&t, once("off", "test.off", &input, t.clock.now())).await;
    schedule(&t, once("gone", "test.gone", &input, t.clock.now())).await;
    let c = once("cancel", "test.ok", &input, t.clock.now() + Cd::hours(1));
    schedule(&t, c).await;
    let mut conn = t.pool.acquire().await.unwrap();
    cancel_key(&mut conn, &ctx(&t), "test", "cancel")
        .await
        .unwrap();
    drop(conn);
    t.jobs.run_due_in(Lane::Default).await.unwrap();
    t.clock.advance(Cd::minutes(1));
    t.jobs.run_due_in(Lane::Default).await.unwrap();

    let events: Vec<(String, Option<String>, Option<String>)> =
        sqlx::query_as("SELECT event, before, after FROM event_log")
            .fetch_all(&t.pool)
            .await
            .unwrap();
    assert!(events.iter().any(|e| e.0 == "job_once.scheduled"));
    for e in &events {
        assert!(
            !format!("{e:?}").contains(secret),
            "event carries the input: {e:?}"
        );
    }
    let logs = LOGS.lock().unwrap();
    let me = std::thread::current().id();
    assert!(
        logs.iter()
            .any(|(t, l)| *t == me && l.contains("test.fail")),
        "the pass logged nothing: {logs:?}"
    );
    assert!(
        logs.iter().all(|(_, l)| !l.contains(secret)),
        "a log carries the input: {logs:?}"
    );
}
