//! The inbound event table: de-duplication, the replay window and the retention sweep.

use chrono::{DateTime, Duration, Utc};
use karb_core::clock::FixedClock;
use karb_core::db;
use karb_core::inbound::{self, Recorded, Status, within_replay_window};
use karb_core::retention;
use std::sync::Arc;

fn t0() -> DateTime<Utc> {
    "2026-12-22T12:00:00Z".parse().unwrap()
}

async fn setup() -> (tempfile::TempDir, sqlx::SqlitePool) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    (dir, pool)
}

async fn record(
    pool: &sqlx::SqlitePool,
    id: &str,
    provider: &str,
    event: &str,
    at: DateTime<Utc>,
) -> Recorded {
    let mut tx = pool.begin().await.unwrap();
    let r = inbound::record(&mut tx, id, provider, event, at, "{\"id\":\"x\"}")
        .await
        .unwrap();
    tx.commit().await.unwrap();
    r
}

#[tokio::test]
async fn a_repeated_event_is_a_duplicate_and_stores_nothing() {
    let (_d, pool) = setup().await;
    assert_eq!(
        record(&pool, "a", "p", "e1", t0()).await,
        Recorded::New("a".into())
    );
    assert_eq!(
        record(&pool, "b", "p", "e1", t0()).await,
        Recorded::Duplicate
    );
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM inbound_event")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 1);
}

#[tokio::test]
async fn the_same_event_id_from_another_provider_is_a_different_event() {
    let (_d, pool) = setup().await;
    assert!(matches!(
        record(&pool, "a", "p1", "e1", t0()).await,
        Recorded::New(_)
    ));
    assert!(matches!(
        record(&pool, "b", "p2", "e1", t0()).await,
        Recorded::New(_)
    ));
}

#[tokio::test]
async fn a_rolled_back_transaction_leaves_no_event() {
    let (_d, pool) = setup().await;
    let mut tx = pool.begin().await.unwrap();
    inbound::record(&mut tx, "a", "p", "e1", t0(), "{}")
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    assert!(matches!(
        record(&pool, "b", "p", "e1", t0()).await,
        Recorded::New(_)
    ));
}

#[tokio::test]
async fn status_is_checked_and_changes() {
    let (_d, pool) = setup().await;
    record(&pool, "a", "p", "e1", t0()).await;
    assert!(inbound::set_status(&pool, "a", Status::Done).await.unwrap());
    assert!(
        !inbound::set_status(&pool, "zzz", Status::Done)
            .await
            .unwrap()
    );
    // A final state is never overwritten: a late or racing job cannot undo it.
    assert!(
        !inbound::set_status(&pool, "a", Status::Failed)
            .await
            .unwrap()
    );
    assert!(!inbound::set_status(&pool, "a", Status::New).await.unwrap());
    let st: String = sqlx::query_scalar("SELECT status FROM inbound_event WHERE id = 'a'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(st, "done");
    let bad = sqlx::query("UPDATE inbound_event SET status = 'bogus' WHERE id = 'a'")
        .execute(&pool)
        .await;
    assert!(bad.is_err(), "the table refuses an unknown status");
}

#[test]
fn the_replay_window_is_five_minutes_back_and_one_ahead() {
    let now = t0();
    assert!(within_replay_window(now, now));
    assert!(within_replay_window(now, now - Duration::minutes(5)));
    assert!(!within_replay_window(
        now,
        now - Duration::minutes(5) - Duration::seconds(1)
    ));
    assert!(within_replay_window(now, now + Duration::minutes(1)));
    assert!(!within_replay_window(
        now,
        now + Duration::minutes(1) + Duration::seconds(1)
    ));
}

#[tokio::test]
async fn the_sweep_empties_bodies_after_a_week_and_deletes_rows_after_thirty_days() {
    let (_d, pool) = setup().await;
    record(&pool, "fresh", "p", "e1", t0() - Duration::days(6)).await;
    record(&pool, "week", "p", "e2", t0() - Duration::days(8)).await;
    record(&pool, "old", "p", "e3", t0() - Duration::days(31)).await;
    let report = retention::sweep(&pool, &[], Arc::new(FixedClock(t0())))
        .await
        .unwrap();
    assert_eq!(report.inbound.rows, 1, "only the 31-day-old row is deleted");
    assert_eq!(
        report.inbound.bodies, 2,
        "the 8- and 31-day-old bodies are emptied first"
    );
    assert!(inbound::body(&pool, "old").await.unwrap().is_none());
    assert_eq!(
        inbound::body(&pool, "week").await.unwrap().as_deref(),
        Some("")
    );
    assert_ne!(
        inbound::body(&pool, "fresh").await.unwrap().as_deref(),
        Some("")
    );
    // The kept row still blocks a replay of the same event.
    assert_eq!(
        record(&pool, "again", "p", "e2", t0()).await,
        Recorded::Duplicate
    );
}

#[tokio::test]
async fn an_empty_provider_or_event_id_is_refused_so_unrelated_events_never_share_a_key() {
    let (_d, pool) = setup().await;
    for (provider, event) in [("", "e1"), ("p", "")] {
        let mut tx = pool.begin().await.unwrap();
        let r = inbound::record(&mut tx, "x", provider, event, t0(), "{}").await;
        assert!(r.is_err(), "({provider:?}, {event:?}) must be refused");
    }
}
