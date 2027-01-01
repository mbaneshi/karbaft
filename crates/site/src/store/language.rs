//! The reads of pages and posts in a second language ([`crate::language`]),
//! moved as they stood.

use crate::newest_first;
use sqlx::{SqliteConnection, SqlitePool};

pub(crate) const PAGE: &str =
    "SELECT id, data FROM site_page WHERE json_extract(data, '$.slug') = ?";
pub(crate) const POST: &str =
    "SELECT id, data FROM site_post WHERE json_extract(data, '$.slug') = ?";

/// `(id, data)` of the page or post (`sql`: [`PAGE`], [`POST`]) with this slug.
pub(crate) async fn row(
    conn: &mut SqliteConnection,
    sql: &'static str,
    slug: &str,
) -> sqlx::Result<Option<(String, String)>> {
    sqlx::query_as(sql).bind(slug).fetch_optional(conn).await
}

/// The language recorded for a record.
pub(crate) async fn own_lang(
    conn: &mut SqliteConnection,
    id: &str,
) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("SELECT lang FROM record_language WHERE target_id = ?")
        .bind(id)
        .fetch_optional(conn)
        .await
}

/// `(id, data, own language)` of every stored post, or of those with `slug`.
pub(crate) async fn posts(
    conn: &mut SqliteConnection,
    slug: Option<&str>,
) -> sqlx::Result<Vec<(String, String, Option<String>)>> {
    const ALL: &str = "SELECT p.id, p.data, r.lang FROM site_post p
                 LEFT JOIN record_language r ON r.target_id = p.id";
    let query = match slug {
        None => sqlx::query_as(ALL),
        Some(slug) => sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "{ALL} WHERE json_extract(p.data, '$.slug') = ?"
        )))
        .bind(slug),
    };
    query.fetch_all(conn).await
}

/// The same of at most `at_once` posts that `lang` shows, newest first.
pub(crate) async fn newest(
    conn: &mut SqliteConnection,
    lang: &str,
    at_once: i64,
    offset: i64,
) -> sqlx::Result<Vec<(String, String, Option<String>)>> {
    sqlx::query_as(concat!(
        "SELECT id, data, lang FROM (
                 SELECT p.rowid AS n, p.id, p.data, r.lang,
                        json_extract(p.data, '$.published_at') AS at,
                        json_extract(p.data, '$.slug') AS slug
                 FROM site_post p LEFT JOIN record_language r ON r.target_id = p.id
                 WHERE json_extract(p.data, '$.published') = 1
                   AND (r.lang = ?1
                     OR (r.lang IS NULL AND EXISTS (
                           SELECT 1 FROM translation t
                           WHERE t.target_type = 'post' AND t.target_id = p.id
                             AND t.lang = ?1 AND t.published = 1)))
             )
             ORDER BY ",
        newest_first!(),
        ", n LIMIT ?2 OFFSET ?3"
    ))
    .bind(lang)
    .bind(at_once)
    .bind(offset)
    .fetch_all(conn)
    .await
}

/// Whether anything has a translation into `lang`.
pub(crate) async fn translated_into(pool: &SqlitePool, lang: &str) -> bool {
    sqlx::query_scalar::<_, i64>("SELECT 1 FROM translation WHERE lang = ? LIMIT 1")
        .bind(lang)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .is_some()
}
