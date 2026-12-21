//! Run-once jobs (stage 3a, Task 2): written on the caller's transaction,
//! taken by the lane passes, retried with back-off, run again after a lapsed
//! lease, and never logged or evented with their input.

use chrono::{DateTime, Duration as Cd, TimeZone, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::Clock;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::ids::UuidV7;
use karb_core::jobs::{Jobs, Lane, Once, at, cancel_key};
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

struct T {
    _dir: tempfile::TempDir,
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
    let clock = Arc::new(MoveClock(Mutex::new(
        Utc.with_ymd_and_hms(2026, 12, 21, 9, 0, 0).unwrap(),
    )));
    let jobs = Jobs::new(
        pool.clone(),
        clock.clone(),
        Arc::new(UuidV7),
        Arc::new(commands),
        vec![],
    )
    .unwrap();
    jobs.sync().await.unwrap();
    T {
        _dir: dir,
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
    let mut tx = t.pool.begin().await.unwrap();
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
    let mut tx = t.pool.begin().await.unwrap();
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
    let mut tx = t.pool.begin().await.unwrap();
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
    let mut tx = t.pool.begin().await.unwrap();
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
    for key in [
        "",
        long.as_str(),
        "09121234567 ",
        "Remind:b-1",
        "remind:علی",
        "a/b",
        "a b",
    ] {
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
