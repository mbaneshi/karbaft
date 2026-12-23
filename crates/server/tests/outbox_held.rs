//! A message its module's delivery check cannot answer for is not due again
//! until its lease ends, and the stuck-queue alarm still counts its age.

use chrono::{Duration, Utc};
use karb_core::outbox::{CHECK_FAILED, STOPPED, failed_count};
use karb_server::status::outbox_counts;

#[tokio::test]
async fn a_held_message_ages_from_when_it_was_first_due() {
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let now = Utc::now();
    sqlx::query(
        "INSERT INTO outbox (id, channel, recipient, body, status, attempts, next_at, created_at,
                             last_error)
         VALUES ('m:1', 'sms', 'x', 'x', 'pending', 0, ?, ?, ?)",
    )
    .bind(karb_core::clock::to_db(now + Duration::seconds(120)))
    .bind(karb_core::clock::to_db(now - Duration::hours(2)))
    .bind(CHECK_FAILED)
    .execute(&pool)
    .await
    .unwrap();
    let counts = outbox_counts(&pool, now).await.unwrap();
    assert_eq!(counts.oldest_due_minutes, Some(120));
    assert!(counts.stuck());
}

/// A stop, on the first try or on a retry, leaves the counts clean; a real
/// failure beside it is still one.
#[tokio::test]
async fn a_stopped_message_is_not_a_failure() {
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let now = Utc::now();
    let add = async |id: &str, attempts: i64, error: String| {
        sqlx::query(
            "INSERT INTO outbox (id, channel, recipient, body, status, attempts, next_at,
                                 created_at, last_error)
             VALUES (?, 'sms', 'x', '', 'failed', ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(attempts)
        .bind(karb_core::clock::to_db(now))
        .bind(karb_core::clock::to_db(now))
        .bind(error)
        .execute(&pool)
        .await
        .unwrap();
    };
    add("m:1", 0, format!("{STOPPED}cancelled")).await;
    add("m:2", 2, format!("{STOPPED}moved")).await;
    let counts = outbox_counts(&pool, now).await.unwrap();
    assert_eq!((counts.failed, counts.failed_24h), (0, 0));
    assert!(!counts.stuck());
    add("m:3", 6, "provider unavailable: down".to_owned()).await;
    let counts = outbox_counts(&pool, now).await.unwrap();
    assert_eq!((counts.failed, counts.failed_24h), (1, 1));
    assert_eq!(failed_count(&pool).await.unwrap(), 1);
}
