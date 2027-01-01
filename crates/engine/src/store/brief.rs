//! The morning brief's rows: its own events in `event_log`, the outbox rows
//! they name, and the owners' account ids.

use karb_core::ctx::Ctx;
use karb_core::outbox;
use sqlx::{SqliteConnection, SqlitePool};

/// Whether a brief that carries the inbox's number left after `sent_after`,
/// or waits to leave with its window open at `now`.
pub(crate) async fn covering(pool: &SqlitePool, sent_after: &str, now: &str) -> sqlx::Result<bool> {
    let found: Option<i64> = sqlx::query_scalar(
        "SELECT 1 FROM event_log e
             JOIN outbox o ON o.id = json_extract(e.after, '$.outbox')
             WHERE e.entity_type = 'brief' AND e.event = 'brief.queued'
               AND json_extract(e.after, '$.inbox') = 1
               AND ((o.status = 'sent' AND o.sent_at > ?)
                 OR (o.status = 'pending' AND json_extract(e.after, '$.until') > ?))
             LIMIT 1",
    )
    .bind(sent_after)
    .bind(now)
    .fetch_optional(pool)
    .await?;
    Ok(found.is_some())
}

/// Takes back the briefs of earlier days that never left.
pub(crate) async fn drop_stale(pool: &SqlitePool, ctx: &Ctx, today: &str) -> anyhow::Result<()> {
    // Most passes have nothing that could be stale: take no write lock then.
    let any: Option<i64> = sqlx::query_scalar(
        "SELECT 1 FROM outbox WHERE status IN ('pending', 'failed') AND body != '' LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;
    if any.is_none() {
        return Ok(());
    }
    let mut tx = karb_core::db::begin_write_in(pool).await?;
    let ids: Vec<String> = sqlx::query_scalar(
        "SELECT json_extract(after, '$.outbox') FROM event_log
         WHERE entity_type = 'brief' AND event = 'brief.queued'
           AND json_extract(after, '$.date') < ?",
    )
    .bind(today)
    .fetch_all(&mut *tx)
    .await?;
    outbox::withdraw(&mut tx, ctx, &ids).await?;
    tx.commit().await?;
    Ok(())
}

/// The ids of the people with the `admin` role, the oldest account first.
pub(crate) async fn owners(pool: &SqlitePool) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar(
        "SELECT u.id FROM users u
         JOIN user_roles ur ON ur.user_id = u.id
         JOIN roles r ON r.id = ur.role_id
         WHERE u.kind = 'human' AND r.name = 'admin'
         ORDER BY u.created_at, u.id",
    )
    .fetch_all(pool)
    .await
}

/// Whether `day`'s brief is decided, or one was already queued on the
/// calendar day `today` (the hour was changed after it).
pub(crate) async fn decided(
    conn: &mut SqliteConnection,
    day: &str,
    today: &str,
) -> anyhow::Result<bool> {
    let found: Option<i64> = sqlx::query_scalar(
        "SELECT 1 FROM event_log
             WHERE entity_type = 'brief'
               AND (entity_id = ?
                 OR (event = 'brief.queued' AND json_extract(after, '$.date') = ?))
             LIMIT 1",
    )
    .bind(day)
    .bind(today)
    .fetch_optional(conn)
    .await?;
    Ok(found.is_some())
}
