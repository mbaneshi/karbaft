//! The statements of the piece library ([`crate::library`]), moved as they
//! stood. Reads, and the savepoint around a batch: a piece and a page are
//! written through the kernel.

use sqlx::SqliteConnection;

/// The latest logged change of a piece, as it was and as it is.
pub(crate) async fn last_change(
    tx: &mut SqliteConnection,
    id: &str,
) -> sqlx::Result<(Option<String>, Option<String>)> {
    sqlx::query_as(
        "SELECT before, after FROM event_log WHERE entity_type = 'composition'
             AND entity_id = ? ORDER BY seq DESC LIMIT 1",
    )
    .bind(id)
    .fetch_one(tx)
    .await
}

pub(crate) async fn last_before(
    tx: &mut SqliteConnection,
    id: &str,
) -> sqlx::Result<Option<String>> {
    let found: Option<Option<String>> = sqlx::query_scalar(
        "SELECT before FROM event_log WHERE entity_type = 'composition' AND entity_id = ?
             ORDER BY seq DESC LIMIT 1",
    )
    .bind(id)
    .fetch_optional(tx)
    .await?;
    Ok(found.flatten())
}

/// The stored versions of the type `t`, the row `except` aside.
pub(crate) async fn versions(
    conn: &mut SqliteConnection,
    t: &str,
    except: &str,
) -> sqlx::Result<Vec<i64>> {
    sqlx::query_scalar(
        "SELECT json_extract(data, '$.version') FROM site_composition
         WHERE json_extract(data, '$.type') = ? AND id != ?",
    )
    .bind(t)
    .bind(except)
    .fetch_all(conn)
    .await
}

/// Every page, `(id, data)`.
pub(crate) async fn pages(conn: &mut SqliteConnection) -> sqlx::Result<Vec<(String, String)>> {
    sqlx::query_as("SELECT id, data FROM site_page ORDER BY id")
        .fetch_all(conn)
        .await
}

pub(crate) async fn page_version(conn: &mut SqliteConnection, id: &str) -> sqlx::Result<i64> {
    let q = "SELECT version FROM site_page WHERE id = ?";
    sqlx::query_scalar(q).bind(id).fetch_one(conn).await
}

/// Every stored piece, `(id, data)`.
pub(crate) async fn pieces(conn: &mut SqliteConnection) -> sqlx::Result<Vec<(String, String)>> {
    sqlx::query_as("SELECT id, data FROM site_composition ORDER BY id")
        .fetch_all(conn)
        .await
}

/// The id and record version of one version of a piece.
pub(crate) async fn row_of(
    conn: &mut SqliteConnection,
    t: &str,
    version: u32,
) -> sqlx::Result<Option<(String, i64)>> {
    sqlx::query_as(
        "SELECT id, version FROM site_composition
             WHERE json_extract(data, '$.type') = ? AND json_extract(data, '$.version') = ?",
    )
    .bind(t)
    .bind(version)
    .fetch_optional(conn)
    .await
}

/// Whether the site module's table is there.
pub(crate) async fn has_table(conn: &mut SqliteConnection) -> sqlx::Result<bool> {
    let q = "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'site_composition'";
    let n: i64 = sqlx::query_scalar(q).fetch_one(conn).await?;
    Ok(n != 0)
}

pub(crate) async fn savepoint(conn: &mut SqliteConnection) -> sqlx::Result<()> {
    sqlx::query("SAVEPOINT pieces").execute(conn).await?;
    Ok(())
}

pub(crate) async fn roll_back(conn: &mut SqliteConnection) -> sqlx::Result<()> {
    sqlx::query("ROLLBACK TO pieces").execute(conn).await?;
    Ok(())
}

pub(crate) async fn release(conn: &mut SqliteConnection) -> sqlx::Result<()> {
    sqlx::query("RELEASE pieces").execute(conn).await?;
    Ok(())
}
