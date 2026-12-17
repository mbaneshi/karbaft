use async_trait::async_trait;
use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::auth::Actor;
use karb_core::clock::Clock;
use karb_core::ctx::Ctx;
use karb_core::ids::UuidV7;
use karb_engine::schema;
use karb_engine::{ApprovalLookup, ApprovalStatus, NewRun, RunId, RunStatus, RunStore, Scheduler};
use serde_json::json;
use sqlx::sqlite::SqlitePoolOptions;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

struct ManualClock(Mutex<DateTime<Utc>>);

impl Clock for ManualClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

#[derive(Default)]
struct FakeApprovals(Mutex<HashMap<String, ApprovalStatus>>);

#[async_trait]
impl ApprovalLookup for FakeApprovals {
    async fn status(&self, id: &str) -> anyhow::Result<ApprovalStatus> {
        if id == "boom" {
            anyhow::bail!("lookup failed");
        }
        Ok(self
            .0
            .lock()
            .unwrap()
            .get(id)
            .copied()
            .unwrap_or(ApprovalStatus::Pending))
    }
}

struct T {
    runs: RunStore,
    sched: Scheduler,
    approvals: Arc<FakeApprovals>,
    clock: Arc<ManualClock>,
    ctx: Ctx,
}

async fn setup() -> T {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    karb_core::db::MIGRATOR.run(&pool).await.unwrap();
    schema::setup(&pool).await.unwrap();
    let clock = Arc::new(ManualClock(Mutex::new(
        Utc.with_ymd_and_hms(2026, 12, 13, 9, 0, 0).unwrap(),
    )));
    let ctx = Ctx {
        lang: None,
        actor: Actor::system(),
        clock: clock.clone(),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let runs = RunStore::new(pool, clock.clone());
    let approvals = Arc::new(FakeApprovals::default());
    let sched = Scheduler::new(runs.clone(), approvals.clone(), clock.clone());
    T {
        runs,
        sched,
        approvals,
        clock,
        ctx,
    }
}

/// Creates a run, claims it and leaves it in `status` as the lease holder.
async fn run_in(
    t: &T,
    status: RunStatus,
    wake_at: Option<DateTime<Utc>>,
    parked_on: Option<&str>,
) -> RunId {
    let id = t
        .runs
        .create(
            &t.ctx,
            NewRun {
                role: "writer".into(),
                pack: "p".into(),
                config_hash: "h".into(),
                code_version: "v".into(),
                input: json!({}),
                max_turns: 30,
                budget_usd_micros: 300_000,
            },
        )
        .await
        .unwrap();
    let lease = t.runs.claim_due("w", 1).await.unwrap().remove(0);
    assert_eq!(lease.run_id, id);
    assert!(
        t.runs
            .set_status(&lease, status, wake_at, parked_on)
            .await
            .unwrap()
    );
    id
}

#[tokio::test]
async fn waiting_run_wakes_at_wake_at_not_before() {
    let t = setup().await;
    let wake = t.clock.now() + Duration::minutes(10);
    let id = run_in(&t, RunStatus::Waiting, Some(wake), None).await;

    let r = t.sched.tick().await.unwrap();
    assert_eq!((r.woken, r.resumed), (0, 0));
    assert_eq!(
        t.runs.get(&id).await.unwrap().unwrap().status,
        RunStatus::Waiting
    );

    *t.clock.0.lock().unwrap() = wake;
    let r = t.sched.tick().await.unwrap();
    assert_eq!((r.woken, r.resumed), (1, 0));
    let row = t.runs.get(&id).await.unwrap().unwrap();
    assert_eq!(row.status, RunStatus::Queued);
    assert_eq!(row.wake_at, None);
    // A second tick has nothing left to do.
    assert_eq!(t.sched.tick().await.unwrap().woken, 0);
}

#[tokio::test]
async fn parked_run_stays_parked_until_approval_decided() {
    let t = setup().await;
    let id = run_in(&t, RunStatus::Parked, None, Some("approval:a1")).await;

    let r = t.sched.tick().await.unwrap();
    assert_eq!((r.woken, r.resumed), (0, 0));
    assert_eq!(
        t.runs.get(&id).await.unwrap().unwrap().status,
        RunStatus::Parked
    );

    t.approvals
        .0
        .lock()
        .unwrap()
        .insert("a1".into(), ApprovalStatus::Approved);
    let r = t.sched.tick().await.unwrap();
    assert_eq!((r.woken, r.resumed), (0, 1));
    assert_eq!(
        t.runs.get(&id).await.unwrap().unwrap().status,
        RunStatus::Queued
    );
}

#[tokio::test]
async fn rejected_approval_resumes_run_with_rejection_visible() {
    let t = setup().await;
    let id = run_in(&t, RunStatus::Parked, None, Some("approval:a2")).await;
    t.approvals
        .0
        .lock()
        .unwrap()
        .insert("a2".into(), ApprovalStatus::Rejected);

    assert_eq!(t.sched.tick().await.unwrap().resumed, 1);
    let row = t.runs.get(&id).await.unwrap().unwrap();
    assert_eq!(row.status, RunStatus::Queued);
    assert_eq!(row.parked_on.as_deref(), Some("approval:a2"));
}

#[tokio::test]
async fn scheduler_never_touches_running_or_unrelated_parks() {
    let t = setup().await;
    let running = run_in(&t, RunStatus::Running, None, None).await;
    let odd = run_in(&t, RunStatus::Parked, None, Some("other:x")).await;
    *t.clock.0.lock().unwrap() += Duration::days(1);
    let r = t.sched.tick().await.unwrap();
    assert_eq!((r.woken, r.resumed), (0, 0));
    assert_eq!(
        t.runs.get(&running).await.unwrap().unwrap().status,
        RunStatus::Running
    );
    assert_eq!(
        t.runs.get(&odd).await.unwrap().unwrap().status,
        RunStatus::Parked
    );
}

#[tokio::test]
async fn failing_lookup_does_not_block_other_parked_runs() {
    let t = setup().await;
    let bad = run_in(&t, RunStatus::Parked, None, Some("approval:boom")).await;
    let good = run_in(&t, RunStatus::Parked, None, Some("approval:ok")).await;
    t.approvals
        .0
        .lock()
        .unwrap()
        .insert("ok".into(), ApprovalStatus::Approved);
    let r = t.sched.tick().await.unwrap();
    assert_eq!((r.resumed, r.errors), (1, 1));
    assert_eq!(
        t.runs.get(&good).await.unwrap().unwrap().status,
        RunStatus::Queued
    );
    assert_eq!(
        t.runs.get(&bad).await.unwrap().unwrap().status,
        RunStatus::Parked
    );
}

#[tokio::test]
async fn second_tick_after_resume_is_a_no_op() {
    let t = setup().await;
    run_in(&t, RunStatus::Parked, None, Some("approval:a3")).await;
    t.approvals
        .0
        .lock()
        .unwrap()
        .insert("a3".into(), ApprovalStatus::Approved);
    assert_eq!(t.sched.tick().await.unwrap().resumed, 1);
    let r = t.sched.tick().await.unwrap();
    assert_eq!((r.woken, r.resumed, r.errors), (0, 0, 0));
}
