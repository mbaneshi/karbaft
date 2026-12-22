//! Subscriptions (ADR 0049): an event makes exactly one run of the
//! subscribed command, now or after the delay, across a restart; events from
//! before the subscription was first seen do not fire.

use chrono::{DateTime, Duration as Cd, TimeZone, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::Clock;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_core::ids::UuidV7;
use karb_core::jobs::{Jobs, Lane};
use karb_core::policy::RolePolicy;
use karb_core::subscription::{SubscriptionDecl, Subscriptions};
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

/// Each run: the actor's kind and permissions, the cause and the input.
type Seen = Arc<Mutex<Vec<(ActorKind, Vec<String>, Option<String>, Value)>>>;

struct Told(Seen);
#[async_trait::async_trait]
impl Command for Told {
    const NAME: &'static str = "test.told";
    const DESCRIPTION: &'static str = "Test subscriber.";
    const PERMISSION: &'static str = "test:system";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    type Input = Value;
    type Output = Value;
    async fn execute(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
        self.0.lock().unwrap().push((
            ctx.actor.kind,
            ctx.actor.perms.clone(),
            ctx.cause.clone(),
            input,
        ));
        Ok(json!({}))
    }
}

const NOW: SubscriptionDecl = SubscriptionDecl {
    name: "test.now",
    event: "thing.created",
    command: "test.told",
    delay: Duration::ZERO,
    perms: &["test:system"],
};
const LATER: SubscriptionDecl = SubscriptionDecl {
    name: "test.later",
    event: "thing.created",
    command: "test.told",
    delay: Duration::from_secs(3600),
    perms: &["test:system"],
};

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    clock: Arc<MoveClock>,
    commands: Arc<Commands>,
    jobs: Jobs,
    seen: Seen,
}

/// What a server start builds: the registry, the jobs and the subscriptions
/// over one database.
fn start(
    dir: tempfile::TempDir,
    pool: SqlitePool,
    clock: Arc<MoveClock>,
    d: &[SubscriptionDecl],
) -> T {
    let seen: Seen = Default::default();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(Told(seen.clone()));
    let decls = d.iter().map(|d| ("test".to_owned(), *d)).collect();
    let subs = Subscriptions::new(pool.clone(), decls).unwrap();
    subs.register_commands(&mut commands);
    let commands = Arc::new(commands);
    subs.check(&commands).unwrap();
    let jobs = Jobs::new(
        pool.clone(),
        clock.clone(),
        Arc::new(UuidV7),
        commands.clone(),
        vec![],
    )
    .unwrap();
    T {
        _dir: dir,
        pool,
        clock,
        commands,
        jobs,
        seen,
    }
}

async fn setup(d: &[SubscriptionDecl]) -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let clock = Arc::new(MoveClock(Mutex::new(
        Utc.with_ymd_and_hms(2026, 12, 22, 9, 0, 0).unwrap(),
    )));
    start(dir, pool, clock, d)
}

/// The same database after a restart, with these declarations.
fn restart(t: T, d: &[SubscriptionDecl]) -> T {
    start(t._dir, t.pool, t.clock, d)
}

fn ctx(t: &T) -> Ctx {
    Ctx {
        actor: Actor::job(&["subscription:system"]),
        clock: t.clock.clone(),
        ids: Arc::new(UuidV7),
        cause: None,
        lang: None,
    }
}

/// Commits one event and returns its seq.
async fn emit(t: &T, event: &str, id: &str) -> i64 {
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    let seq = eventlog::append(
        &mut tx,
        &ctx(t),
        None,
        NewEvent {
            entity_type: "thing",
            entity_id: id,
            event,
            before: None,
            after: None,
            changed: None,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    seq
}

async fn scan(t: &T) -> i64 {
    let out = t
        .commands
        .run(&ctx(t), "subscription.scan", json!({}))
        .await
        .unwrap();
    out["scheduled"].as_i64().unwrap()
}

async fn run(t: &T) -> usize {
    t.jobs.run_due_in(Lane::Default).await.unwrap()
}

fn advance(t: &T, d: Cd) {
    *t.clock.0.lock().unwrap() += d;
}

#[tokio::test]
async fn an_event_runs_the_command_once_with_names_only() {
    let t = setup(&[NOW]).await;
    assert_eq!(scan(&t).await, 0);
    let seq = emit(&t, "thing.created", "t-1").await;
    emit(&t, "thing.updated", "t-1").await;
    assert_eq!(scan(&t).await, 1);
    assert_eq!(scan(&t).await, 0);
    assert_eq!(run(&t).await, 1);
    assert_eq!(run(&t).await, 0);
    assert_eq!(scan(&t).await, 0);

    assert_eq!(t.seen.lock().unwrap().len(), 1);
    let (kind, perms, cause, input) = t.seen.lock().unwrap()[0].clone();
    assert_eq!(kind, ActorKind::System);
    assert_eq!(perms, ["test:system"]);
    assert!(cause.as_deref().unwrap().starts_with("once:"), "{cause:?}");
    assert_eq!(input["entity_type"], "thing");
    assert_eq!(input["entity_id"], "t-1");
    assert_eq!(input["event"], "thing.created");
    assert!(input["at"].is_string());
    assert_eq!(input.as_object().unwrap().len(), 4);
    let key: String = sqlx::query_scalar("SELECT key FROM job_once WHERE module = 'test'")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(key, format!("sub:test.now:{seq}"));
}

#[tokio::test]
async fn events_from_before_the_subscription_do_not_fire() {
    let t = setup(&[]).await;
    emit(&t, "thing.created", "old").await;
    assert_eq!(scan(&t).await, 0);
    // The subscription appears with the next start.
    let t = restart(t, &[NOW]);
    assert_eq!(scan(&t).await, 0);
    assert_eq!(run(&t).await, 0);
    emit(&t, "thing.created", "new").await;
    assert_eq!(scan(&t).await, 1);
    assert_eq!(run(&t).await, 1);
    assert_eq!(t.seen.lock().unwrap()[0].3["entity_id"], "new");
}

#[tokio::test]
async fn a_delayed_command_runs_once_across_a_restart() {
    let t = setup(&[LATER]).await;
    scan(&t).await;
    emit(&t, "thing.created", "t-1").await;
    assert_eq!(scan(&t).await, 1);
    // Restarts before and after the delay: nothing lost, nothing twice.
    let t = restart(t, &[LATER]);
    assert_eq!(scan(&t).await, 0);
    advance(&t, Cd::minutes(59));
    assert_eq!(run(&t).await, 0);
    advance(&t, Cd::minutes(1));
    assert_eq!(run(&t).await, 1);
    let t = restart(t, &[LATER]);
    assert_eq!(scan(&t).await, 0);
    advance(&t, Cd::hours(5));
    assert_eq!(run(&t).await, 0);
    let (jobs,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM job_once")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(jobs, 1);
}

#[tokio::test]
async fn two_subscriptions_on_one_event_each_get_it() {
    let t = setup(&[NOW, LATER]).await;
    scan(&t).await;
    emit(&t, "thing.created", "t-1").await;
    assert_eq!(scan(&t).await, 2);
    assert_eq!(run(&t).await, 1);
    advance(&t, Cd::hours(1));
    assert_eq!(run(&t).await, 1);
}

#[tokio::test]
async fn a_dropped_subscription_starts_again_at_the_tip() {
    let t = setup(&[NOW]).await;
    scan(&t).await;
    let t = restart(t, &[]);
    assert_eq!(scan(&t).await, 0);
    emit(&t, "thing.created", "while-off").await;
    let t = restart(t, &[NOW]);
    assert_eq!(scan(&t).await, 0);
    emit(&t, "thing.created", "after").await;
    assert_eq!(scan(&t).await, 1);
}

#[tokio::test]
async fn a_long_backlog_is_taken_in_batches_without_a_gap() {
    let t = setup(&[NOW]).await;
    scan(&t).await;
    for i in 0..130 {
        emit(&t, "thing.created", &format!("t-{i}")).await;
    }
    assert_eq!(scan(&t).await, 100);
    assert_eq!(scan(&t).await, 30);
    assert_eq!(scan(&t).await, 0);
    let (keys,): (i64,) = sqlx::query_as("SELECT COUNT(DISTINCT key) FROM job_once")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(keys, 130);
}

#[tokio::test]
async fn a_bad_declaration_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let new = |d: Vec<SubscriptionDecl>| {
        Subscriptions::new(
            pool.clone(),
            d.into_iter().map(|d| ("test".to_owned(), d)).collect(),
        )
    };
    assert!(new(vec![NOW, NOW]).is_err(), "declared twice");
    assert!(
        new(vec![SubscriptionDecl {
            name: "Bad Name",
            ..NOW
        }])
        .is_err()
    );
    assert!(new(vec![SubscriptionDecl { event: "", ..NOW }]).is_err());
    assert!(
        new(vec![SubscriptionDecl {
            event: "job_once.scheduled",
            ..NOW
        }])
        .is_err()
    );
    assert!(new(vec![SubscriptionDecl { perms: &[], ..NOW }]).is_err());
    assert!(
        new(vec![SubscriptionDecl {
            perms: &["test:*"],
            ..NOW
        }])
        .is_err()
    );
    let long = Duration::from_secs(400 * 24 * 3600);
    assert!(new(vec![SubscriptionDecl { delay: long, ..NOW }]).is_err());
    // An unknown command stops the boot.
    let subs = new(vec![SubscriptionDecl {
        command: "no.such",
        ..NOW
    }])
    .unwrap();
    assert!(subs.check(&Commands::new(Arc::new(RolePolicy))).is_err());
}
