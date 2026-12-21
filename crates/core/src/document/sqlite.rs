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

/// version, hash, author, at, has_ops, pin label, pin by, pin at, author's
/// username, pinner's username.
type MetaRow = (
    i64,
    String,
    String,
    String,
    bool,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

const COLS: &str =
    "v.version, v.hash, v.author, v.at, v.ops IS NOT NULL, p.label, p.pinned_by, p.at,
                    ua.username, up.username";
// An agent's sub is `agent:<user sub>`: its name is the person it acted for.
const FROM: &str = "FROM document_version v
                    LEFT JOIN document_pin p
                      ON p.kind = v.kind AND p.id = v.id AND p.version = v.version
                    LEFT JOIN users ua ON ua.id = CASE WHEN v.author LIKE 'agent:%'
                        THEN substr(v.author, 7) ELSE v.author END
                    LEFT JOIN users up ON up.id = CASE WHEN p.pinned_by LIKE 'agent:%'
                        THEN substr(p.pinned_by, 7) ELSE p.pinned_by END";

/// What kind of actor a stored sub is: `system`, `visitor`, an `agent:` one, else a person.
fn author_kind(sub: &str) -> &'static str {
    match sub {
        "system" => "system",
        "visitor" => "visitor",
        s if s.starts_with("agent:") => "agent",
        _ => "human",
    }
}

fn meta(r: MetaRow) -> VersionMeta {
    let (version, hash, author, at, has_ops, label, pinned_by, pin_at, author_name, pinner) = r;
    let pinned = match (pinned_by, pin_at) {
        (Some(pinned_by), Some(at)) => Some(Pin {
            label,
            pinned_by_name: pinner,
            pinned_by,
            at,
        }),
        _ => None,
    };
    VersionMeta {
        version,
        hash,
        author_kind: author_kind(&author),
        author_name,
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

/// Creates the document row (no `head` yet) or moves its head from `head`,
/// then inserts the version.
pub(super) async fn insert_version(
    conn: &mut SqliteConnection,
    head: Option<i64>,
    v: &NewVersion<'_>,
) -> anyhow::Result<()> {
    // The head moves first and the version row is written last: a refused
    // head move leaves nothing behind. A failed version insert after it
    // leaves the moved head, which the caller's rollback undoes.
    match head {
        None => {
            sqlx::query("INSERT INTO document (kind, id, head, created_at) VALUES (?, ?, ?, ?)")
                .bind(v.kind)
                .bind(v.id)
                .bind(v.version)
                .bind(v.at)
                .execute(&mut *conn)
                .await?;
        }
        Some(head) => {
            // The guard repeats the head read, so a racing writer cannot
            // move it twice.
            let moved =
                sqlx::query("UPDATE document SET head = ? WHERE kind = ? AND id = ? AND head = ?")
                    .bind(v.version)
                    .bind(v.kind)
                    .bind(v.id)
                    .bind(head)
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
    }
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
    .execute(conn)
    .await?;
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
    pinned_by: &str,
    at: &str,
) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO document_pin (kind, id, version, label, pinned_by, at) VALUES (?, ?, ?, ?, ?, ?)
         ON CONFLICT (kind, id, version) DO UPDATE SET label = excluded.label,
             pinned_by = excluded.pinned_by, at = excluded.at",
    )
    .bind(kind)
    .bind(id)
    .bind(version)
    .bind(label)
    .bind(pinned_by)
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
    // "Among the newest `keep`" is taken as `version > head - keep`: the
    // last `keep` version numbers. Versions are usually contiguous, so that
    // is the newest `keep` rows. After a gap (record_in accepts any version
    // above head, when the owner's row moved without one) it may be fewer
    // than `keep` rows. Still safe: the head itself is never deleted, and
    // pinned and recent versions are kept as always. The `at` index narrows
    // the scan.
    Ok(sqlx::query(
        "DELETE FROM document_version
         WHERE at < ?1
           AND version <= (SELECT d.head FROM document d
                           WHERE d.kind = document_version.kind
                             AND d.id = document_version.id) - ?2
           AND NOT EXISTS (SELECT 1 FROM document_pin p
                           WHERE p.kind = document_version.kind
                             AND p.id = document_version.id
                             AND p.version = document_version.version)",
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
    let Some((version, hash, author, at, has_ops, label, by, pin_at, name, pinner, body)) = row
    else {
        return Ok(None);
    };
    Ok(Some(DocVersion {
        meta: meta((
            version, hash, author, at, has_ops, label, by, pin_at, name, pinner,
        )),
        body: serde_json::from_str(&body)?,
    }))
}

/// `(kind, id, version, stored text)` of a row waiting for its first version.
pub(super) type Unversioned = (&'static str, String, i64, String);

/// Pages (the kernel's `site_page` table) with no document yet.
pub(super) async fn unversioned_pages(
    conn: &mut SqliteConnection,
) -> anyhow::Result<Vec<Unversioned>> {
    let rows: Vec<(String, i64, String)> = sqlx::query_as(
        "SELECT p.id, p.version, p.data FROM site_page p
         WHERE NOT EXISTS (SELECT 1 FROM document d WHERE d.kind = ? AND d.id = p.id)
         ORDER BY p.id",
    )
    .bind(super::PAGE)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, v, data)| (super::PAGE, id, v, data))
        .collect())
}

/// The theme settings group, when it has a row and no document yet.
pub(super) async fn unversioned_theme(
    conn: &mut SqliteConnection,
) -> anyhow::Result<Option<Unversioned>> {
    let row: Option<(i64, String)> = sqlx::query_as(
        r#"SELECT s.version, s.value FROM settings s
           WHERE s."group" = 'theme'
             AND NOT EXISTS (SELECT 1 FROM document d WHERE d.kind = ? AND d.id = 'theme')"#,
    )
    .bind(super::THEME)
    .fetch_optional(conn)
    .await?;
    Ok(row.map(|(v, value)| (super::THEME, "theme".to_owned(), v, value)))
}
