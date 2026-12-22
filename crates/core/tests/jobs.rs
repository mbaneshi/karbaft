use chrono::{DateTime, Duration as Cd, TimeZone, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::Clock;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::ids::UuidV7;
use karb_core::jobs::{JobDecl, Jobs, Lane, counts};
use karb_core::policy::RolePolicy;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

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

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct Empty {}

type Seen = Arc<Mutex<Vec<(ActorKind, Vec<String>, Option<String>)>>>;

#[derive(Clone, Copy)]
enum Mode {
    Count,
    Fail,
    Panic,
    Off,
    /// Reads the job's own row while it runs.
    Peek,
    /// Waits on `GATE` before it finishes.
    Gate,
    /// Counts how many runs overlap, in `ACTIVE` and `MAX_ACTIVE`.
    Overlap,
}

static GATE: tokio::sync::Notify = tokio::sync::Notify::const_new();
static ACTIVE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static MAX_ACTIVE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[derive(Clone)]
struct Probe {
    mode: Mode,
    seen: Seen,
    pool: SqlitePool,
    peeked: Peeked,
}

type Peeked = Arc<Mutex<Vec<Option<String>>>>;

impl Probe {
    async fn execute(&self, ctx: &Ctx, _input: Empty) -> Result<Value, CommandError> {
        self.seen.lock().unwrap().push((
            ctx.actor.kind,
            ctx.actor.perms.clone(),
            ctx.cause.clone(),
        ));
        match self.mode {
            Mode::Count => Ok(json!({"n": 1})),
            Mode::Fail => Err(CommandError::Other(anyhow::anyhow!("failed"))),
            Mode::Panic => panic!("boom"),
            Mode::Off => Err(CommandError::ModuleDisabled),
            Mode::Gate => {
                GATE.notified().await;
                Ok(json!({"n": 1}))
            }
            Mode::Overlap => {
                use std::sync::atomic::Ordering::SeqCst;
                let now = ACTIVE.fetch_add(1, SeqCst) + 1;
                MAX_ACTIVE.fetch_max(now, SeqCst);
                tokio::time::sleep(Duration::from_millis(50)).await;
                ACTIVE.fetch_sub(1, SeqCst);
                Ok(json!({"n": 1}))
            }
            Mode::Peek => {
                let o: Option<String> = sqlx::query_scalar(
                    "SELECT last_outcome FROM job_state WHERE name = 'test.count'",
                )
                .fetch_one(&self.pool)
                .await
                .unwrap();
                self.peeked.lock().unwrap().push(o);
                Ok(json!({"n": 1}))
            }
        }
    }
}

// Each registered command needs its own type for a distinct NAME.
macro_rules! named {
    ($t:ident, $n:literal) => {
        #[derive(Clone)]
        struct $t(Probe);
        #[async_trait::async_trait]
        impl Command for $t {
            const NAME: &'static str = $n;
            const DESCRIPTION: &'static str = "Test job command.";
            const PERMISSION: &'static str = "test:system";
            const AUTONOMY: Autonomy = Autonomy::Auto;
            type Input = Empty;
            type Output = Value;
            async fn execute(&self, ctx: &Ctx, i: Empty) -> Result<Value, CommandError> {
                self.0.execute(ctx, i).await
            }
        }
    };
}
named!(A, "test.a");
named!(B, "test.b");

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    clock: Arc<MoveClock>,
    commands: Arc<Commands>,
    seen_a: Seen,
    seen_b: Seen,
    peeked: Peeked,
}

async fn setup(a: Mode, b: Mode) -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let seen_a: Seen = Default::default();
    let seen_b: Seen = Default::default();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let peeked: Peeked = Default::default();
    commands.register(A(Probe {
        mode: a,
        seen: seen_a.clone(),
        pool: pool.clone(),
        peeked: peeked.clone(),
    }));
    commands.register(B(Probe {
        mode: b,
        seen: seen_b.clone(),
        pool: pool.clone(),
        peeked: peeked.clone(),
    }));
    commands.register(karb_core::jobs::Pause::new(pool.clone()));
    commands.register(karb_core::jobs::List::new(pool.clone()));
    T {
        _dir: dir,
        pool,
        clock: Arc::new(MoveClock(Mutex::new(
            Utc.with_ymd_and_hms(2026, 12, 20, 9, 0, 0).unwrap(),
        ))),
        commands: Arc::new(commands),
        seen_a,
        seen_b,
        peeked,
    }
}

fn decl(name: &'static str, command: &'static str, secs: u64) -> (String, JobDecl) {
    (
        "test".to_owned(),
        JobDecl {
            name,
            command,
            every: Duration::from_secs(secs),
            perms: &["test:system"],
            lane: Lane::Default,
        },
    )
}

fn decl_in(name: &'static str, command: &'static str, secs: u64, lane: Lane) -> (String, JobDecl) {
    let (m, d) = decl(name, command, secs);
    (m, JobDecl { lane, ..d })
}

fn build(t: &T, decls: Vec<(String, JobDecl)>) -> anyhow::Result<Jobs> {
    Jobs::new(
        t.pool.clone(),
        t.clock.clone(),
        Arc::new(UuidV7),
        t.commands.clone(),
        decls,
    )
}

/// What the server's start does: validate, then write the rows.
async fn boot(t: &T, decls: Vec<(String, JobDecl)>) -> anyhow::Result<Jobs> {
    let jobs = build(t, decls)?;
    jobs.sync().await?;
    Ok(jobs)
}

fn ran(s: &Seen) -> usize {
    s.lock().unwrap().len()
}

#[tokio::test]
async fn a_new_job_is_due_at_once_and_then_after_its_interval() {
    let t = setup(Mode::Count, Mode::Count).await;
    let jobs = boot(&t, vec![decl("test.count", "test.a", 300)])
        .await
        .unwrap();
    assert_eq!(jobs.run_due().await.unwrap(), 1);
    assert_eq!(jobs.run_due().await.unwrap(), 0);
    t.clock.advance(Cd::minutes(5));
    assert_eq!(jobs.run_due().await.unwrap(), 1);
    assert_eq!(ran(&t.seen_a), 2);
}

#[tokio::test]
async fn a_restart_does_not_rerun_a_job_that_is_not_due() {
    let t = setup(Mode::Count, Mode::Count).await;
    let d = vec![decl("test.count", "test.a", 300)];
    assert_eq!(
        boot(&t, d.clone()).await.unwrap().run_due().await.unwrap(),
        1
    );
    assert_eq!(boot(&t, d).await.unwrap().run_due().await.unwrap(), 0);
}

#[tokio::test]
async fn a_long_stop_runs_the_job_once() {
    let t = setup(Mode::Count, Mode::Count).await;
    let jobs = boot(&t, vec![decl("test.count", "test.a", 300)])
        .await
        .unwrap();
    assert_eq!(jobs.run_due().await.unwrap(), 1);
    t.clock.advance(Cd::hours(24));
    assert_eq!(jobs.run_due().await.unwrap(), 1);
    assert_eq!(jobs.run_due().await.unwrap(), 0);
}

#[tokio::test]
async fn a_job_runs_as_the_system_with_its_permissions_and_its_cause() {
    let t = setup(Mode::Count, Mode::Count).await;
    let jobs = boot(&t, vec![decl("test.count", "test.a", 300)])
        .await
        .unwrap();
    jobs.run_due().await.unwrap();
    let seen = t.seen_a.lock().unwrap();
    assert_eq!(
        seen[0],
        (
            ActorKind::System,
            vec!["test:system".to_owned()],
            Some("job:test.count".to_owned())
        )
    );
}

#[tokio::test]
async fn a_failing_job_records_its_code_and_the_next_job_still_runs() {
    let t = setup(Mode::Fail, Mode::Count).await;
    let jobs = boot(
        &t,
        vec![decl("a.fail", "test.a", 60), decl("b.ok", "test.b", 60)],
    )
    .await
    .unwrap();
    assert_eq!(jobs.run_due().await.unwrap(), 2);
    let s = jobs.states().await.unwrap();
    assert_eq!(s[0].last_outcome.as_deref(), Some("internal"));
    assert_eq!(s[0].failures, 1);
    assert_eq!(s[1].last_outcome.as_deref(), Some("ok"));
    assert_eq!(s[1].failures, 0);
}

#[tokio::test]
async fn a_job_that_panics_is_recorded_and_waits_for_its_next_interval() {
    let t = setup(Mode::Panic, Mode::Count).await;
    let jobs = boot(
        &t,
        vec![decl("a.boom", "test.a", 60), decl("b.ok", "test.b", 60)],
    )
    .await
    .unwrap();
    assert_eq!(jobs.run_due().await.unwrap(), 2);
    let s = jobs.states().await.unwrap();
    assert_eq!(s[0].last_outcome.as_deref(), Some("panicked"));
    assert_eq!(s[0].failures, 1);
    assert_eq!(jobs.run_due().await.unwrap(), 0);
    assert_eq!(ran(&t.seen_b), 1);
}

#[tokio::test]
async fn a_job_whose_module_is_off_is_skipped_and_counts_as_no_failure() {
    let t = setup(Mode::Off, Mode::Count).await;
    let jobs = boot(&t, vec![decl("a.off", "test.a", 60)]).await.unwrap();
    jobs.run_due().await.unwrap();
    let s = jobs.states().await.unwrap();
    assert_eq!(s[0].last_outcome.as_deref(), Some("skipped"));
    assert_eq!(s[0].failures, 0);
}

#[tokio::test]
async fn a_paused_job_does_not_run() {
    let t = setup(Mode::Count, Mode::Count).await;
    let jobs = boot(&t, vec![decl("a.p", "test.a", 60)]).await.unwrap();
    sqlx::query("UPDATE job_state SET paused = 1")
        .execute(&t.pool)
        .await
        .unwrap();
    assert_eq!(jobs.run_due().await.unwrap(), 0);
    assert_eq!(jobs.next_wait().await.unwrap(), Duration::from_secs(60));
    assert!(jobs.states().await.unwrap()[0].paused);
}

#[tokio::test]
async fn bad_declarations_stop_the_boot() {
    let t = setup(Mode::Count, Mode::Count).await;
    assert!(
        boot(
            &t,
            vec![decl("same", "test.a", 60), decl("same", "test.b", 60)]
        )
        .await
        .is_err()
    );
    assert!(
        boot(&t, vec![decl("Bad Name", "test.a", 60)])
            .await
            .is_err()
    );
    assert!(boot(&t, vec![decl("zero", "test.a", 0)]).await.is_err());
    let year = 366 * 24 * 3600;
    assert!(boot(&t, vec![decl("long", "test.a", year)]).await.is_ok());
    assert!(
        boot(&t, vec![decl("longer", "test.a", year + 1)])
            .await
            .is_err()
    );
    assert!(
        boot(&t, vec![decl("huge", "test.a", u64::MAX)])
            .await
            .is_err()
    );
    assert!(
        boot(&t, vec![decl("nocmd", "test.missing", 60)])
            .await
            .is_err()
    );
}

#[tokio::test]
async fn a_job_no_longer_declared_loses_its_row() {
    let t = setup(Mode::Count, Mode::Count).await;
    boot(&t, vec![decl("a", "test.a", 60), decl("b", "test.b", 60)])
        .await
        .unwrap();
    let jobs = boot(&t, vec![decl("a", "test.a", 60)]).await.unwrap();
    let names: Vec<String> = jobs
        .states()
        .await
        .unwrap()
        .into_iter()
        .map(|s| s.name)
        .collect();
    assert_eq!(names, ["a"]);
}

#[tokio::test]
async fn next_wait_is_between_one_and_sixty_seconds() {
    let t = setup(Mode::Count, Mode::Count).await;
    let none = boot(&t, vec![]).await.unwrap();
    assert_eq!(none.next_wait().await.unwrap(), Duration::from_secs(60));
    let jobs = boot(&t, vec![decl("a", "test.a", 600)]).await.unwrap();
    jobs.run_due().await.unwrap();
    assert_eq!(jobs.next_wait().await.unwrap(), Duration::from_secs(60));
    t.clock.advance(Cd::seconds(580));
    assert_eq!(jobs.next_wait().await.unwrap(), Duration::from_secs(20));
    t.clock.advance(Cd::seconds(100));
    assert_eq!(jobs.next_wait().await.unwrap(), Duration::from_secs(1));
}

#[test]
fn counts_keeps_top_level_numbers_only() {
    let c =
        counts(&json!({"drafted": 2, "name": "مریم", "ok": true, "inner": {"n": 1}, "list": [1]}));
    assert_eq!(Value::Object(c), json!({"drafted": 2}));
    let c = counts(&json!({"ok_1": 1, "Bad": 2, "a b": 3, "نام": 4, "x\"y": 5, "": 6}));
    assert_eq!(Value::Object(c), json!({"ok_1": 1}));
}

fn owner() -> Actor {
    Actor {
        sub: "owner".to_owned(),
        username: "owner".to_owned(),
        perms: vec!["*:*".to_owned()],
        kind: ActorKind::Human,
    }
}

fn ctx_for(t: &T, actor: Actor, cause: Option<&str>) -> Ctx {
    Ctx {
        actor,
        clock: t.clock.clone(),
        ids: Arc::new(UuidV7),
        cause: cause.map(str::to_owned),
        lang: None,
    }
}

#[tokio::test]
async fn pausing_stops_a_job_and_resuming_starts_it() {
    let t = setup(Mode::Count, Mode::Count).await;
    let jobs = boot(&t, vec![decl("test.count", "test.a", 60)])
        .await
        .unwrap();
    let ctx = ctx_for(&t, owner(), None);
    let out = t
        .commands
        .run(&ctx, "job.pause", json!({"name": "test.count", "on": true}))
        .await
        .unwrap();
    assert_eq!(out, json!({"name": "test.count", "paused": true}));
    assert_eq!(jobs.run_due().await.unwrap(), 0);
    t.commands
        .run(
            &ctx,
            "job.pause",
            json!({"name": "test.count", "on": false}),
        )
        .await
        .unwrap();
    assert_eq!(jobs.run_due().await.unwrap(), 1);
}

#[tokio::test]
async fn pausing_writes_one_event() {
    let t = setup(Mode::Count, Mode::Count).await;
    boot(&t, vec![decl("test.count", "test.a", 60)])
        .await
        .unwrap();
    let ctx = ctx_for(&t, owner(), Some("manual"));
    t.commands
        .run(&ctx, "job.pause", json!({"name": "test.count", "on": true}))
        .await
        .unwrap();
    let rows: Vec<(String, String, String, Option<String>)> = sqlx::query_as(
        "SELECT event, entity_type, entity_id, cause FROM event_log WHERE entity_type = 'job'",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(
        rows,
        [(
            "job.paused".to_owned(),
            "job".to_owned(),
            "test.count".to_owned(),
            Some("manual".to_owned())
        )]
    );
}

#[tokio::test]
async fn an_unknown_job_is_not_found() {
    let t = setup(Mode::Count, Mode::Count).await;
    boot(&t, vec![decl("test.count", "test.a", 60)])
        .await
        .unwrap();
    let ctx = ctx_for(&t, owner(), None);
    let r = t
        .commands
        .run(&ctx, "job.pause", json!({"name": "nope", "on": true}))
        .await;
    assert!(matches!(r, Err(CommandError::NotFound(_))));
}

#[tokio::test]
async fn an_agent_can_neither_pause_nor_list() {
    let t = setup(Mode::Count, Mode::Count).await;
    boot(&t, vec![decl("test.count", "test.a", 60)])
        .await
        .unwrap();
    let ctx = ctx_for(&t, Actor::agent_for(&owner()), None);
    let p = t
        .commands
        .run(&ctx, "job.pause", json!({"name": "test.count", "on": true}))
        .await;
    assert!(matches!(p, Err(CommandError::Forbidden { .. })));
    let l = t.commands.run(&ctx, "job.list", json!({})).await;
    assert!(matches!(l, Err(CommandError::Forbidden { .. })));
}

#[tokio::test]
async fn list_shows_the_state_of_each_job() {
    let t = setup(Mode::Count, Mode::Count).await;
    let jobs = boot(&t, vec![decl("test.count", "test.a", 300)])
        .await
        .unwrap();
    jobs.run_due().await.unwrap();
    let ctx = ctx_for(&t, owner(), None);
    let out = t.commands.run(&ctx, "job.list", json!({})).await.unwrap();
    let items = out["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["name"], "test.count");
    assert_eq!(items[0]["every_secs"], 300);
    assert_eq!(items[0]["last_outcome"], "ok");
}

#[tokio::test]
async fn a_clock_stepped_back_does_not_stall_a_job() {
    let t = setup(Mode::Count, Mode::Count).await;
    let jobs = boot(&t, vec![decl("test.count", "test.a", 300)])
        .await
        .unwrap();
    assert_eq!(jobs.run_due().await.unwrap(), 1);
    t.clock.advance(Cd::days(-1));
    assert_eq!(jobs.next_wait().await.unwrap(), Duration::from_secs(1));
    assert_eq!(jobs.run_due().await.unwrap(), 1);
    assert_eq!(jobs.run_due().await.unwrap(), 0);
}

#[tokio::test]
async fn a_shortened_interval_takes_effect_at_once() {
    let t = setup(Mode::Count, Mode::Count).await;
    let long = boot(&t, vec![decl("test.count", "test.a", 86_400)])
        .await
        .unwrap();
    assert_eq!(long.run_due().await.unwrap(), 1);
    let short = boot(&t, vec![decl("test.count", "test.a", 300)])
        .await
        .unwrap();
    assert_eq!(short.run_due().await.unwrap(), 1);
    assert_eq!(short.run_due().await.unwrap(), 0);
}

#[tokio::test]
async fn resuming_writes_a_resumed_event_and_neither_event_carries_data() {
    let t = setup(Mode::Count, Mode::Count).await;
    boot(&t, vec![decl("test.count", "test.a", 60)])
        .await
        .unwrap();
    let ctx = ctx_for(&t, owner(), None);
    for on in [true, false] {
        t.commands
            .run(&ctx, "job.pause", json!({"name": "test.count", "on": on}))
            .await
            .unwrap();
    }
    let rows: Vec<(String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT event, before, after FROM event_log WHERE entity_type = 'job' ORDER BY rowid",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(
        rows,
        [
            ("job.paused".to_owned(), None, None),
            ("job.resumed".to_owned(), None, None)
        ]
    );
}

#[tokio::test]
async fn failures_count_up_and_a_good_run_clears_them() {
    let t = setup(Mode::Fail, Mode::Count).await;
    let jobs = boot(&t, vec![decl("test.count", "test.a", 60)])
        .await
        .unwrap();
    jobs.run_due().await.unwrap();
    assert_eq!(jobs.states().await.unwrap()[0].failures, 1);
    t.clock.advance(Cd::minutes(2));
    jobs.run_due().await.unwrap();
    assert_eq!(jobs.states().await.unwrap()[0].failures, 2);
    // The same job name, now declared over a command that succeeds.
    let good = boot(&t, vec![decl("test.count", "test.b", 60)])
        .await
        .unwrap();
    t.clock.advance(Cd::minutes(2));
    good.run_due().await.unwrap();
    let s = &good.states().await.unwrap()[0];
    assert_eq!((s.failures, s.last_outcome.as_deref()), (0, Some("ok")));
}

#[tokio::test]
async fn two_passes_at_once_run_a_due_job_once() {
    let t = setup(Mode::Count, Mode::Count).await;
    let d = vec![decl("test.count", "test.a", 300)];
    let one = boot(&t, d.clone()).await.unwrap();
    let two = build(&t, d).unwrap();
    let (a, b) = tokio::join!(one.run_due(), two.run_due());
    assert_eq!(a.unwrap() + b.unwrap(), 1);
    assert_eq!(ran(&t.seen_a), 1);
}

#[tokio::test]
async fn a_claimed_run_shows_no_outcome_until_it_finishes() {
    let t = setup(Mode::Peek, Mode::Count).await;
    let jobs = boot(&t, vec![decl("test.count", "test.a", 60)])
        .await
        .unwrap();
    sqlx::query("UPDATE job_state SET last_outcome = 'ok'")
        .execute(&t.pool)
        .await
        .unwrap();
    jobs.run_due().await.unwrap();
    // While the command ran, the previous run's `ok` was already gone.
    assert_eq!(*t.peeked.lock().unwrap(), [None]);
    assert_eq!(
        jobs.states().await.unwrap()[0].last_outcome.as_deref(),
        Some("ok")
    );
}

#[tokio::test]
async fn building_the_jobs_writes_no_row_and_a_leftover_row_is_ignored() {
    let t = setup(Mode::Count, Mode::Count).await;
    let jobs = build(&t, vec![decl("a", "test.a", 60)]).unwrap();
    assert!(jobs.states().await.unwrap().is_empty());
    boot(&t, vec![decl("a", "test.a", 60), decl("b", "test.b", 60)])
        .await
        .unwrap();
    // A binary that declares only `a` neither runs nor waits for `b`.
    assert_eq!(jobs.run_due().await.unwrap(), 1);
    assert_eq!(ran(&t.seen_b), 0);
    assert_eq!(jobs.next_wait().await.unwrap(), Duration::from_secs(60));
    assert_eq!(jobs.states().await.unwrap().len(), 2);
}

#[tokio::test]
async fn the_lane_is_kept_in_the_state_row() {
    let t = setup(Mode::Count, Mode::Count).await;
    let jobs = boot(
        &t,
        vec![
            decl("test.a1", "test.a", 300),
            decl_in("test.b1", "test.b", 300, Lane::Heavy),
        ],
    )
    .await
    .unwrap();
    let lanes: Vec<(String, String)> =
        sqlx::query_as("SELECT name, lane FROM job_state ORDER BY name")
            .fetch_all(&t.pool)
            .await
            .unwrap();
    assert_eq!(
        lanes,
        vec![
            ("test.a1".into(), "default".into()),
            ("test.b1".into(), "heavy".into())
        ]
    );
    let s = jobs.states().await.unwrap();
    assert_eq!(s[1].lane, "heavy");
    let out = serde_json::to_value(&s).unwrap();
    assert_eq!(out[0]["lane"], "default");
    // A pass over one lane leaves the other lane's job alone.
    assert_eq!(jobs.run_due_in(Lane::Network).await.unwrap(), 0);
    assert_eq!(jobs.run_due_in(Lane::Heavy).await.unwrap(), 1);
    assert_eq!(ran(&t.seen_b), 1);
    assert_eq!(ran(&t.seen_a), 0);
}

#[tokio::test]
async fn a_changed_lane_moves_the_job_at_the_next_start() {
    let t = setup(Mode::Count, Mode::Count).await;
    boot(&t, vec![decl("test.a1", "test.a", 300)])
        .await
        .unwrap();
    let jobs = boot(&t, vec![decl_in("test.a1", "test.a", 300, Lane::Heavy)])
        .await
        .unwrap();
    let lane: String = sqlx::query_scalar("SELECT lane FROM job_state WHERE name = 'test.a1'")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(lane, "heavy");
    assert_eq!(jobs.run_due_in(Lane::Default).await.unwrap(), 0);
    assert_eq!(jobs.run_due_in(Lane::Heavy).await.unwrap(), 1);
    assert_eq!(ran(&t.seen_a), 1);
}

#[tokio::test]
async fn a_slow_job_does_not_hold_up_another_lane() {
    let t = setup(Mode::Count, Mode::Gate).await;
    let jobs = boot(
        &t,
        vec![
            decl_in("test.slow", "test.b", 300, Lane::Heavy),
            decl("test.fast", "test.a", 300),
        ],
    )
    .await
    .unwrap();
    let slow = {
        let jobs = jobs.clone();
        tokio::spawn(async move { jobs.run_due_in(Lane::Heavy).await })
    };
    // Wait until the slow job has started.
    for _ in 0..200 {
        if ran(&t.seen_b) == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(ran(&t.seen_b), 1);
    let fast = tokio::time::timeout(Duration::from_secs(5), jobs.run_due_in(Lane::Default))
        .await
        .expect("the default lane is not held up")
        .unwrap();
    assert_eq!(fast, 1);
    assert!(!slow.is_finished());
    GATE.notify_one();
    assert_eq!(slow.await.unwrap().unwrap(), 1);
}

#[tokio::test]
async fn a_lane_runs_one_job_at_a_time() {
    let t = setup(Mode::Overlap, Mode::Overlap).await;
    let jobs = boot(
        &t,
        vec![
            decl_in("test.one", "test.a", 300, Lane::Network),
            decl_in("test.two", "test.b", 300, Lane::Network),
        ],
    )
    .await
    .unwrap();
    assert_eq!(jobs.run_due_in(Lane::Network).await.unwrap(), 2);
    use std::sync::atomic::Ordering::SeqCst;
    assert_eq!(MAX_ACTIVE.load(SeqCst), 1);
}
