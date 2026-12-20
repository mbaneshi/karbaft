use chrono::{DateTime, Duration as Cd, TimeZone, Utc};
use karb_core::auth::ActorKind;
use karb_core::clock::Clock;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::ids::UuidV7;
use karb_core::jobs::{JobDecl, Jobs, counts};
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
}

#[derive(Clone)]
struct Probe {
    mode: Mode,
    seen: Seen,
}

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
}

async fn setup(a: Mode, b: Mode) -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let seen_a: Seen = Default::default();
    let seen_b: Seen = Default::default();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(A(Probe {
        mode: a,
        seen: seen_a.clone(),
    }));
    commands.register(B(Probe {
        mode: b,
        seen: seen_b.clone(),
    }));
    T {
        _dir: dir,
        pool,
        clock: Arc::new(MoveClock(Mutex::new(
            Utc.with_ymd_and_hms(2026, 12, 20, 9, 0, 0).unwrap(),
        ))),
        commands: Arc::new(commands),
        seen_a,
        seen_b,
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
        },
    )
}

async fn boot(t: &T, decls: Vec<(String, JobDecl)>) -> anyhow::Result<Jobs> {
    Jobs::boot(
        t.pool.clone(),
        t.clock.clone(),
        Arc::new(UuidV7),
        t.commands.clone(),
        decls,
    )
    .await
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
}
