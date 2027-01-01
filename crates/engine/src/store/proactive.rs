//! The follow-up scan's own table, and what it asks of the engine's others.

use sqlx::SqlitePool;

/// One row per case that got a card: never a second one, and the day's count.
/// `who` is a hash of the number, so one person is not asked about twice.
const SETUP: &str = "
    CREATE TABLE IF NOT EXISTS proactive_case (
        rule TEXT NOT NULL,
        subject TEXT NOT NULL,
        who TEXT NOT NULL,
        day TEXT NOT NULL,
        PRIMARY KEY (rule, subject)
    );";

pub(crate) async fn setup(pool: &SqlitePool) -> sqlx::Result<()> {
    sqlx::raw_sql(SETUP).execute(pool).await?;
    Ok(())
}

pub(crate) async fn cards_of_day(pool: &SqlitePool, day: &str) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT COUNT(*) FROM proactive_case WHERE day = ?")
        .bind(day)
        .fetch_one(pool)
        .await
}

/// Whether this case had a card, or this person one that day; a person asked
/// about for a request is never asked about for another.
pub(crate) async fn had_card(
    pool: &SqlitePool,
    rule: &str,
    subject: &str,
    who: &str,
    day: &str,
) -> sqlx::Result<bool> {
    let found: Option<i64> = sqlx::query_scalar(
        "SELECT 1 FROM proactive_case
         WHERE (rule = ?1 AND subject = ?2)
            OR (who = ?3 AND (day = ?4 OR (?1 = 'lead' AND rule = 'lead')))
         LIMIT 1",
    )
    .bind(rule)
    .bind(subject)
    .bind(who)
    .bind(day)
    .fetch_optional(pool)
    .await?;
    Ok(found.is_some())
}

/// `false`: the case is there already.
/// Why here: the scan's own record, written before its card is filed.
pub(crate) async fn keep_case(
    pool: &SqlitePool,
    rule: &str,
    subject: &str,
    who: &str,
    day: &str,
) -> sqlx::Result<bool> {
    let kept = sqlx::query(
        "INSERT INTO proactive_case (rule, subject, who, day) VALUES (?, ?, ?, ?)
         ON CONFLICT DO NOTHING",
    )
    .bind(rule)
    .bind(subject)
    .bind(who)
    .bind(day)
    .execute(pool)
    .await?;
    Ok(kept.rows_affected() != 0)
}

/// Why here: takes back the record of a card that was not filed.
pub(crate) async fn drop_case(pool: &SqlitePool, rule: &str, subject: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM proactive_case WHERE rule = ? AND subject = ?")
        .bind(rule)
        .bind(subject)
        .execute(pool)
        .await?;
    Ok(())
}

/// Whether the assistant ever asked to run `tool` on the record `id`.
pub(crate) async fn approval_asked(pool: &SqlitePool, tool: &str, id: &str) -> sqlx::Result<bool> {
    let found: Option<i64> = sqlx::query_scalar(
        "SELECT 1 FROM engine_approval
         WHERE tool = ?2 AND json_extract(input, '$.id') = ?1
         LIMIT 1",
    )
    .bind(id)
    .bind(tool)
    .fetch_optional(pool)
    .await?;
    Ok(found.is_some())
}

pub(crate) async fn workflow_on(pool: &SqlitePool, name: &str) -> sqlx::Result<bool> {
    let found: Option<i64> =
        sqlx::query_scalar("SELECT 1 FROM engine_workflow WHERE name = ? AND enabled = 1")
            .bind(name)
            .fetch_optional(pool)
            .await?;
    Ok(found.is_some())
}
