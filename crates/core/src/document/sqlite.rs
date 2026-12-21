//! Every query of the document store (S7-7): the SQLite adapter.

use super::{DocVersion, Pin, VersionMeta};
use sqlx::{SqliteConnection, SqliteExecutor};

pub(super) struct NewVersion<'a> {
    pub kind: &'a str,
    pub id: &'a str,
    pub version: i64,
    pub body: String,
    pub ops: Option<String>,
    pub hash: String,
    pub author: &'a str,
    pub cause: Option<&'a str>,
    pub at: &'a str,
}

/// version, hash, author, at, has_ops, pin label, pin by, pin at.
type MetaRow = (
    i64,
    String,
    String,
    String,
    bool,
    Option<String>,
    Option<String>,
    Option<String>,
);

const COLS: &str = "v.version, v.hash, v.author, v.at, v.ops IS NOT NULL, p.label, p.by, p.at";
const FROM: &str = "FROM document_version v
                    LEFT JOIN document_pin p
                      ON p.kind = v.kind AND p.id = v.id AND p.version = v.version";

fn meta(r: MetaRow) -> VersionMeta {
    let (version, hash, author, at, has_ops, label, by, pin_at) = r;
    let pinned = match (by, pin_at) {
        (Some(by), Some(at)) => Some(Pin { label, by, at }),
        _ => None,
    };
    VersionMeta {
        version,
        hash,
        author,
        at,
        has_ops,
        pinned,
    }
}

pub(super) async fn head<'c>(
    ex: impl SqliteExecutor<'c>,
    kind: &str,
    id: &str,
) -> anyhow::Result<Option<i64>> {
    Ok(
        sqlx::query_scalar("SELECT head FROM document WHERE kind = ? AND id = ?")
            .bind(kind)
            .bind(id)
            .fetch_optional(ex)
            .await?,
    )
}

pub(super) async fn has_version<'c>(
    ex: impl SqliteExecutor<'c>,
    kind: &str,
    id: &str,
    version: i64,
) -> anyhow::Result<bool> {
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM document_version WHERE kind = ? AND id = ? AND version = ?",
    )
    .bind(kind)
    .bind(id)
    .bind(version)
    .fetch_one(ex)
    .await?;
    Ok(n > 0)
}

/// Inserts the version, then creates the document row (`new`) or moves its
/// head.
pub(super) async fn insert_version(
    conn: &mut SqliteConnection,
    new: bool,
    v: &NewVersion<'_>,
) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO document_version (kind, id, version, body, ops, hash, author, cause, at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(v.kind)
    .bind(v.id)
    .bind(v.version)
    .bind(&v.body)
    .bind(&v.ops)
    .bind(&v.hash)
    .bind(v.author)
    .bind(v.cause)
    .bind(v.at)
    .execute(&mut *conn)
    .await?;
    if new {
        sqlx::query("INSERT INTO document (kind, id, head, created_at) VALUES (?, ?, ?, ?)")
            .bind(v.kind)
            .bind(v.id)
            .bind(v.version)
            .bind(v.at)
            .execute(&mut *conn)
            .await?;
    } else {
        // The guard repeats `head + 1`, so a racing writer cannot move it twice.
        let moved =
            sqlx::query("UPDATE document SET head = ? WHERE kind = ? AND id = ? AND head = ?")
                .bind(v.version)
                .bind(v.kind)
                .bind(v.id)
                .bind(v.version - 1)
                .execute(&mut *conn)
                .await?
                .rows_affected();
        anyhow::ensure!(
            moved == 1,
            "document {}/{}: head moved during the write",
            v.kind,
            v.id
        );
    }
    Ok(())
}

pub(super) async fn erase(
    conn: &mut SqliteConnection,
    kind: &str,
    id: &str,
) -> anyhow::Result<u64> {
    sqlx::query("DELETE FROM document_pin WHERE kind = ? AND id = ?")
        .bind(kind)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    let n = sqlx::query("DELETE FROM document_version WHERE kind = ? AND id = ?")
        .bind(kind)
        .bind(id)
        .execute(&mut *conn)
        .await?
        .rows_affected();
    sqlx::query("DELETE FROM document WHERE kind = ? AND id = ?")
        .bind(kind)
        .bind(id)
        .execute(&mut *conn)
        .await?;
    Ok(n)
}

pub(super) async fn pin(
    conn: &mut SqliteConnection,
    kind: &str,
    id: &str,
    version: i64,
    label: Option<&str>,
    by: &str,
    at: &str,
) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO document_pin (kind, id, version, label, by, at) VALUES (?, ?, ?, ?, ?, ?)
         ON CONFLICT (kind, id, version) DO UPDATE SET label = excluded.label,
             by = excluded.by, at = excluded.at",
    )
    .bind(kind)
    .bind(id)
    .bind(version)
    .bind(label)
    .bind(by)
    .bind(at)
    .execute(conn)
    .await?;
    Ok(())
}

pub(super) async fn unpin(
    conn: &mut SqliteConnection,
    kind: &str,
    id: &str,
    version: i64,
) -> anyhow::Result<bool> {
    let n = sqlx::query("DELETE FROM document_pin WHERE kind = ? AND id = ? AND version = ?")
        .bind(kind)
        .bind(id)
        .bind(version)
        .execute(conn)
        .await?
        .rows_affected();
    Ok(n > 0)
}

/// Deletes versions older than `cutoff` that are neither pinned nor among
/// the newest `keep` of their document.
pub(super) async fn prune(
    conn: &mut SqliteConnection,
    cutoff: &str,
    keep: i64,
) -> anyhow::Result<u64> {
    Ok(sqlx::query(
        "DELETE FROM document_version
         WHERE (kind, id, version) IN (
             SELECT r.kind, r.id, r.version FROM (
                 SELECT kind, id, version, at,
                        ROW_NUMBER() OVER (PARTITION BY kind, id ORDER BY version DESC) AS rn
                 FROM document_version
             ) r
             WHERE r.rn > ?2 AND r.at < ?1
               AND NOT EXISTS (SELECT 1 FROM document_pin p
                               WHERE p.kind = r.kind AND p.id = r.id AND p.version = r.version)
         )",
    )
    .bind(cutoff)
    .bind(keep)
    .execute(conn)
    .await?
    .rows_affected())
}

pub(super) async fn history<'c>(
    ex: impl SqliteExecutor<'c>,
    kind: &str,
    id: &str,
    before: Option<i64>,
    limit: u32,
) -> anyhow::Result<Vec<VersionMeta>> {
    let rows: Vec<MetaRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {COLS} {FROM} WHERE v.kind = ? AND v.id = ? AND (? IS NULL OR v.version < ?)
         ORDER BY v.version DESC LIMIT ?"
    )))
    .bind(kind)
    .bind(id)
    .bind(before)
    .bind(before)
    .bind(i64::from(limit))
    .fetch_all(ex)
    .await?;
    Ok(rows.into_iter().map(meta).collect())
}

/// A [`MetaRow`] followed by the body.
type VersionRow = (
    i64,
    String,
    String,
    String,
    bool,
    Option<String>,
    Option<String>,
    Option<String>,
    String,
);

pub(super) async fn version<'c>(
    ex: impl SqliteExecutor<'c>,
    kind: &str,
    id: &str,
    v: i64,
) -> anyhow::Result<Option<DocVersion>> {
    let row: Option<VersionRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {COLS}, v.body {FROM} WHERE v.kind = ? AND v.id = ? AND v.version = ?"
    )))
    .bind(kind)
    .bind(id)
    .bind(v)
    .fetch_optional(ex)
    .await?;
    let Some((version, hash, author, at, has_ops, label, by, pin_at, body)) = row else {
        return Ok(None);
    };
    Ok(Some(DocVersion {
        meta: meta((version, hash, author, at, has_ops, label, by, pin_at)),
        body: serde_json::from_str(&body)?,
    }))
}
