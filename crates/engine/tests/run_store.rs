use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::auth::Actor;
use karb_core::clock::Clock;
use karb_core::ctx::Ctx;
use karb_core::ids::UuidV7;
use karb_engine::schema;
use karb_engine::{NewRun, RunStatus, RunStore};
use serde_json::json;
use sqlx::sqlite::SqlitePoolOptions;
use std::sync::{Arc, Mutex};

struct ManualClock(Mutex<DateTime<Utc>>);

impl Clock for ManualClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

struct T {
    store: RunStore,
    pool: sqlx::SqlitePool,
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
    schema::setup(&pool).await.unwrap(); // idempotent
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
    T {
        store: RunStore::new(pool.clone(), clock.clone()),
        pool,
        clock,
        ctx,
    }
}

fn new_run() -> NewRun {
    NewRun {
        role: "writer".into(),
        pack: "p".into(),
        config_hash: "h".into(),
        code_version: "v".into(),
        input: json!({"topic": "x"}),
        max_turns: 30,
        budget_usd_micros: 300_000,
    }
}

#[tokio::test]
async fn create_then_claim_returns_queued_run() {
    let t = setup().await;
    let id = t.store.create(&t.ctx, new_run()).await.unwrap();
    let row = t.store.get(&id).await.unwrap().unwrap();
    assert_eq!(row.status, RunStatus::Queued);
    assert_eq!(row.spent_usd_micros, 0);
    let leases = t.store.claim_due("w1", 10).await.unwrap();
    assert_eq!(leases.len(), 1);
    assert_eq!(leases[0].run_id, id);
    assert_eq!(leases[0].token, 1);
    let row = t.store.get(&id).await.unwrap().unwrap();
    assert_eq!(row.status, RunStatus::Running);
    assert_eq!(row.lease_worker.as_deref(), Some("w1"));
}

#[tokio::test]
async fn claimed_run_is_not_claimed_twice() {
    let t = setup().await;
    t.store.create(&t.ctx, new_run()).await.unwrap();
    assert_eq!(t.store.claim_due("w1", 10).await.unwrap().len(), 1);
    assert!(t.store.claim_due("w2", 10).await.unwrap().is_empty());
}

#[tokio::test]
async fn expired_lease_is_reclaimable_with_higher_token() {
    let t = setup().await;
    t.store.create(&t.ctx, new_run()).await.unwrap();
    t.store.claim_due("w1", 10).await.unwrap();
    *t.clock.0.lock().unwrap() += Duration::seconds(61);
    let again = t.store.claim_due("w2", 10).await.unwrap();
    assert_eq!(again.len(), 1);
    assert_eq!(again[0].token, 2);
    assert_eq!(again[0].worker, "w2");
}

#[tokio::test]
async fn stale_lease_holder_cannot_append_step() {
    let t = setup().await;
    let id = t.store.create(&t.ctx, new_run()).await.unwrap();
    let old = t.store.claim_due("w1", 10).await.unwrap().remove(0);
    *t.clock.0.lock().unwrap() += Duration::seconds(61);
    let new = t.store.claim_due("w2", 10).await.unwrap().remove(0);
    assert!(!t.store.renew(&old).await.unwrap());
    assert!(
        !t.store
            .set_status(&old, RunStatus::Done, None, None)
            .await
            .unwrap()
    );
    assert_eq!(
        t.store.get(&id).await.unwrap().unwrap().status,
        RunStatus::Running
    );
    assert!(t.store.renew(&new).await.unwrap());
    assert!(
        t.store
            .set_status(&new, RunStatus::Done, None, None)
            .await
            .unwrap()
    );
    assert_eq!(
        t.store.get(&id).await.unwrap().unwrap().status,
        RunStatus::Done
    );
}

#[tokio::test]
async fn waiting_run_is_not_claimed() {
    let t = setup().await;
    let id = t.store.create(&t.ctx, new_run()).await.unwrap();
    let l = t.store.claim_due("w1", 10).await.unwrap().remove(0);
    let wake = t.clock.now() - Duration::seconds(1);
    assert!(
        t.store
            .set_status(&l, RunStatus::Waiting, Some(wake), None)
            .await
            .unwrap()
    );
    assert!(t.store.claim_due("w2", 10).await.unwrap().is_empty());
    assert_eq!(t.store.get(&id).await.unwrap().unwrap().wake_at, Some(wake));
}

#[tokio::test]
async fn create_writes_engine_run_created_event() {
    let t = setup().await;
    let id = t.store.create(&t.ctx, new_run()).await.unwrap();
    let (n, before, after): (i64, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT count(*), max(before), max(after) FROM event_log
         WHERE entity_type = 'engine_run' AND entity_id = ? AND event = 'engine_run.created'",
    )
    .bind(&id.0)
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(n, 1);
    assert!(before.is_none() && after.is_none());
}

#[tokio::test]
async fn lease_holder_cannot_change_run_after_leaving_running() {
    let t = setup().await;
    let id = t.store.create(&t.ctx, new_run()).await.unwrap();
    let l = t.store.claim_due("w1", 10).await.unwrap().remove(0);
    assert!(
        t.store
            .set_status(&l, RunStatus::Done, None, None)
            .await
            .unwrap()
    );
    assert!(
        !t.store
            .set_status(&l, RunStatus::Queued, None, None)
            .await
            .unwrap()
    );
    assert!(!t.store.renew(&l).await.unwrap());
    let row = t.store.get(&id).await.unwrap().unwrap();
    assert_eq!(row.status, RunStatus::Done);
    assert!(row.lease_expires_at.is_none());
}

#[tokio::test]
async fn configured_lease_length_governs_claim_and_renew() {
    let t = setup().await;
    let store = t.store.clone().with_lease_secs(10);
    let start = t.clock.now();
    store.create(&t.ctx, new_run()).await.unwrap();
    let lease = store.claim_due("w1", 10).await.unwrap().remove(0);
    assert_eq!(lease.expires_at, start + Duration::seconds(10));

    // Not reclaimable before the 10 s lease runs out.
    *t.clock.0.lock().unwrap() = start + Duration::seconds(9);
    assert!(store.claim_due("w2", 10).await.unwrap().is_empty());

    // A renew at 9 s extends by the configured 10 s, to 19 s.
    assert!(store.renew(&lease).await.unwrap());
    *t.clock.0.lock().unwrap() = start + Duration::seconds(18);
    assert!(store.claim_due("w2", 10).await.unwrap().is_empty());

    // Just after it runs out, another worker reclaims it.
    *t.clock.0.lock().unwrap() = start + Duration::seconds(20);
    let again = store.claim_due("w2", 10).await.unwrap();
    assert_eq!(again.len(), 1);
    assert_eq!(again[0].token, 2);
    assert_eq!(again[0].expires_at, start + Duration::seconds(30));
}
