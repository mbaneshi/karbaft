//! A message its module's delivery check cannot answer for is not due again
//! until its lease ends, and the stuck-queue alarm still counts its age.

use chrono::{Duration, Utc};
use karb_core::outbox::CHECK_FAILED;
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
