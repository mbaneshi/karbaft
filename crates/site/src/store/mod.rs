//! Every statement of `karb-site`, moved as it stood. Here those of the change
//! sets: the table `changeset`, and reads of `site_page`. A page is never
//! written here.

pub(crate) mod language;
pub(crate) mod library;
pub(crate) mod reads;
pub mod stored;
pub(crate) mod translation;

use sqlx::{AssertSqlSafe, SqliteConnection, SqliteExecutor, SqlitePool};

/// A stored change set, its columns in the order of [`COLUMNS`].
pub(super) type Row = (
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
);

const COLUMNS: &str = "id, status, summary, ops, base, proposed_by, conversation_id, created_at, \
                       decided_at, decided_by, result";

/// A row as `propose` stores it.
pub(super) struct Proposed<'a> {
    pub id: &'a str,
    pub summary: &'a str,
    pub ops: String,
    pub base: String,
    pub proposed_by: &'a str,
    pub conversation_id: Option<&'a str>,
    pub created_at: &'a str,
}

/// Why here: a change set is not a record of a type, and the row and its event
/// share the caller's transaction.
pub(super) async fn insert(tx: &mut SqliteConnection, p: Proposed<'_>) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO changeset (id, status, summary, ops, base, proposed_by, conversation_id,
                                created_at)
         VALUES (?, 'proposed', ?, ?, ?, ?, ?, ?)",
    )
    .bind(p.id)
    .bind(p.summary)
    .bind(p.ops)
    .bind(p.base)
    .bind(p.proposed_by)
    .bind(p.conversation_id)
    .bind(p.created_at)
    .execute(tx)
    .await?;
    Ok(())
}

/// Why here: the decision is written only on a row still `proposed`, in the
/// transaction that applies the ops. Returns the rows it changed.
pub(super) async fn decide(
    tx: &mut SqliteConnection,
    id: &str,
    status: &str,
    at: &str,
    by: &str,
    result: Option<String>,
) -> sqlx::Result<u64> {
    let done = sqlx::query(
        "UPDATE changeset SET status = ?, decided_at = ?, decided_by = ?, result = ?
         WHERE id = ? AND status = 'proposed'",
    )
    .bind(status)
    .bind(at)
    .bind(by)
    .bind(result)
    .bind(id)
    .execute(tx)
    .await?;
    Ok(done.rows_affected())
}

pub(super) async fn row<'e>(db: impl SqliteExecutor<'e>, id: &str) -> sqlx::Result<Option<Row>> {
    sqlx::query_as(AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM changeset WHERE id = ?"
    )))
    .bind(id)
    .fetch_optional(db)
    .await
}

/// Newest first, at most 100.
pub(super) async fn list(
    conn: &mut SqliteConnection,
    status: Option<&str>,
) -> sqlx::Result<Vec<Row>> {
    sqlx::query_as(AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM changeset WHERE (?1 IS NULL OR status = ?1)
         ORDER BY created_at DESC, id DESC LIMIT 100"
    )))
    .bind(status)
    .fetch_all(conn)
    .await
}

pub(super) async fn oldest_proposed(pool: &SqlitePool, limit: u32) -> sqlx::Result<Vec<Row>> {
    sqlx::query_as(AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM changeset WHERE status = 'proposed'
         ORDER BY created_at ASC, id ASC LIMIT ?"
    )))
    .bind(i64::from(limit))
    .fetch_all(pool)
    .await
}

pub(super) async fn count_proposed(pool: &SqlitePool) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT COUNT(*) FROM changeset WHERE status = 'proposed'")
        .fetch_one(pool)
        .await
}

/// A page's stored version and data.
pub(super) async fn page_row(
    conn: &mut SqliteConnection,
    id: &str,
) -> sqlx::Result<Option<(i64, String)>> {
    sqlx::query_as("SELECT version, data FROM site_page WHERE id = ?")
        .bind(id)
        .fetch_optional(conn)
        .await
}

pub(super) async fn page_data(
    conn: &mut SqliteConnection,
    id: &str,
) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("SELECT data FROM site_page WHERE id = ?")
        .bind(id)
        .fetch_optional(conn)
        .await
}

/// Another stored page that has `slug`.
pub(super) async fn other_page_at(
    conn: &mut SqliteConnection,
    slug: &str,
    own_id: &str,
) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar(
        "SELECT id FROM site_page WHERE json_extract(data, '$.slug') = ? AND id <> ?",
    )
    .bind(slug)
    .bind(own_id)
    .fetch_optional(conn)
    .await
}
