//! The statements of what is asked by name ([`crate::reads`]), moved as they
//! stood. Reads only.

use crate::newest_first;
use karb_core::command::CommandError;
use sqlx::sqlite::SqliteRow;
use sqlx::{FromRow, SqliteConnection};

/// The published pages (`home` first) and posts (newest change first), and
/// those published in a second language, ready or not.
const PAGES: &str = "SELECT json_extract(data, '$.slug'), updated_at FROM site_page
         WHERE json_extract(data, '$.published') = 1
         ORDER BY json_extract(data, '$.slug') != 'home', json_extract(data, '$.slug')";
const TRANSLATED_PAGES: &str = "SELECT t.lang, json_extract(p.data, '$.slug'), p.updated_at
         FROM translation t JOIN site_page p ON p.id = t.target_id
         WHERE t.target_type = 'page' AND t.published = 1
           AND json_extract(p.data, '$.published') = 1
         ORDER BY t.lang, json_extract(p.data, '$.slug') != 'home', json_extract(p.data, '$.slug')";
const POSTS: &str = "SELECT json_extract(p.data, '$.slug'), p.updated_at FROM site_post p
         WHERE json_extract(p.data, '$.published') = 1
           AND NOT EXISTS (SELECT 1 FROM record_language r WHERE r.target_id = p.id)
         ORDER BY p.updated_at DESC, json_extract(p.data, '$.slug')";
const TRANSLATED_POSTS: &str =
    "SELECT lang, slug, updated_at FROM (
            SELECT t.lang AS lang, json_extract(p.data, '$.slug') AS slug, p.updated_at AS updated_at
            FROM translation t JOIN site_post p ON p.id = t.target_id
            WHERE t.target_type = 'post' AND t.published = 1
              AND json_extract(p.data, '$.published') = 1
              AND NOT EXISTS (SELECT 1 FROM record_language r WHERE r.target_id = p.id)
            UNION ALL
            -- Posts written in a second language.
            SELECT r.lang, json_extract(p.data, '$.slug'), p.updated_at
            FROM record_language r JOIN site_post p ON p.id = r.target_id
            WHERE json_extract(p.data, '$.published') = 1)
         ORDER BY lang, updated_at DESC, slug";

/// Every published page, `(id, slug, title)`, oldest first.
///
/// This runs for every public page, the 404 page included, so the database
/// picks the slug, title and published flag out of each row. Loading the
/// pages whole here made a site with long pages parse all of its content
/// (tens of megabytes) for every visitor. The rules are those of
/// `Page::lenient`: a slug that is text, a title that is text or else empty,
/// published only when it is `true`; a row that is not JSON is skipped.
const MENU: &str = "SELECT id, json_extract(data, '$.slug'),
                CASE WHEN json_type(data, '$.title') = 'text'
                     THEN json_extract(data, '$.title') ELSE '' END
         FROM site_page
         WHERE CASE WHEN json_valid(data)
                    THEN json_type(data, '$.slug') = 'text'
                         AND json_type(data, '$.published') = 'true'
                    ELSE 0 END
         ORDER BY created_at, id";
/// Only the title of each translation: the rest is the whole text of the page,
/// read on every visit otherwise. `NULL` marks a row that is not a JSON object;
/// one without a title is `{}`, so its page keeps its own.
const PAGE_WORDS: &str = "SELECT target_id,
                CASE WHEN json_valid(data) THEN
                     CASE WHEN json_type(data) != 'object' THEN NULL
                          WHEN json_type(data, '$.title') IS NULL THEN '{}'
                          ELSE json_object('title', json_extract(data, '$.title')) END
                END
         FROM translation
         WHERE target_type = 'page' AND lang = ? AND published = 1";
const HAS_POST: &str = "SELECT EXISTS(SELECT 1 FROM site_post p
         WHERE json_extract(p.data, '$.published') = 1
           AND NOT EXISTS (SELECT 1 FROM record_language r WHERE r.target_id = p.id))";
/// Written in the language, or translated into it.
const HAS_POST_IN: &str = "SELECT EXISTS(SELECT 1 FROM site_post p
         WHERE json_extract(p.data, '$.published') = 1
           AND (EXISTS (SELECT 1 FROM record_language r
                        WHERE r.target_id = p.id AND r.lang = ?1)
             OR (NOT EXISTS (SELECT 1 FROM record_language r WHERE r.target_id = p.id)
                 AND EXISTS (SELECT 1 FROM translation t
                             WHERE t.target_id = p.id AND t.target_type = 'post'
                               AND t.lang = ?1 AND t.published = 1))))";

async fn all<T>(conn: &mut SqliteConnection, sql: &'static str) -> Result<Vec<T>, CommandError>
where
    T: for<'r> FromRow<'r, SqliteRow> + Send + Unpin,
{
    let rows = sqlx::query_as(sql).fetch_all(conn).await;
    Ok(rows.map_err(anyhow::Error::from)?)
}

type Addresses = Result<Vec<(String, String)>, CommandError>;
type Translated = Result<Vec<(String, String, String)>, CommandError>;

pub(crate) async fn pages(conn: &mut SqliteConnection) -> Addresses {
    all(conn, PAGES).await
}

pub(crate) async fn translated_pages(conn: &mut SqliteConnection) -> Translated {
    all(conn, TRANSLATED_PAGES).await
}

pub(crate) async fn posts(conn: &mut SqliteConnection) -> Addresses {
    all(conn, POSTS).await
}

pub(crate) async fn translated_posts(conn: &mut SqliteConnection) -> Translated {
    all(conn, TRANSLATED_POSTS).await
}

/// Every published page, `(id, slug, title)`: [`MENU`].
pub(crate) async fn menu(conn: &mut SqliteConnection) -> Translated {
    all(conn, MENU).await
}

pub(crate) async fn page_words(
    conn: &mut SqliteConnection,
    lang: &str,
) -> sqlx::Result<Vec<(String, Option<String>)>> {
    sqlx::query_as(PAGE_WORDS).bind(lang).fetch_all(conn).await
}

/// Whether there is a published post to link: in the base language, or in `lang`.
pub(crate) async fn has_post(
    conn: &mut SqliteConnection,
    lang: Option<&str>,
) -> sqlx::Result<bool> {
    match lang {
        None => sqlx::query_scalar(HAS_POST).fetch_one(conn).await,
        Some(lang) => {
            sqlx::query_scalar(HAS_POST_IN)
                .bind(lang)
                .fetch_one(conn)
                .await
        }
    }
}

/// The posts of a feed, `data` only.
pub(crate) async fn feed(
    conn: &mut SqliteConnection,
    today: Option<&str>,
    tomorrow: Option<&str>,
    limit: Option<i64>,
) -> sqlx::Result<Vec<(String,)>> {
    // A bare day is compared as a day; a time without a zone is UTC.
    sqlx::query_as(concat!(
        "SELECT data FROM (
             SELECT data,
                    json_extract(data, '$.published_at') AS at,
                    json_extract(data, '$.slug') AS slug
             FROM site_post p WHERE json_extract(data, '$.published') = 1
               AND NOT EXISTS (SELECT 1 FROM record_language r WHERE r.target_id = p.id)
         )
         WHERE CASE WHEN date(at) = at THEN at <= ?1
                    ELSE coalesce(julianday(at) < julianday(?2), 1) END
         ORDER BY ",
        newest_first!(),
        " LIMIT ?3"
    ))
    .bind(today)
    .bind(tomorrow)
    .bind(limit)
    .fetch_all(conn)
    .await
}

/// A post's data, when it was made and last changed.
pub(crate) async fn post_row(
    conn: &mut SqliteConnection,
    slug: Option<&str>,
) -> sqlx::Result<Option<(String, String, String)>> {
    sqlx::query_as(
        "SELECT data, created_at, updated_at FROM site_post WHERE json_extract(data, '$.slug') = ?",
    )
    .bind(slug)
    .fetch_optional(conn)
    .await
}

pub(crate) async fn page_by_slug(
    conn: &mut SqliteConnection,
    slug: Option<&str>,
) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("SELECT data FROM site_page WHERE json_extract(data, '$.slug') = ?")
        .bind(slug)
        .fetch_optional(conn)
        .await
}
