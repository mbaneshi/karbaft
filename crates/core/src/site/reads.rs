//! What the shared program for the public side reads of the pages and posts,
//! by name: it knows neither their tables nor their shape.

use super::{Page, Post};
use crate::command::CommandError;
use crate::module::ModuleBuilder;
use crate::module_db::Read;
use crate::named_read::NamedRead;
use serde_json::{Value, json};
use sqlx::sqlite::SqliteRow;
use sqlx::{FromRow, SqliteConnection};

/// The order of `/blog` in SQL, over a row that has `at` (the publish time)
/// and `slug`: valid ISO dates newest first, then slug; posts without one
/// last, by slug. The blog, the feed and the posts block take it from here.
#[macro_export]
macro_rules! newest_first {
    () => {
        "CASE WHEN at GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]*' \
              THEN at END DESC NULLS LAST, slug"
    };
}

pub(super) fn register(m: &mut ModuleBuilder) {
    m.named_read(
        NamedRead::new("site.addresses")
            .rows("pages")
            .gives(&["slug", "updated"])
            .rows("translated_pages")
            .gives(&["lang", "slug", "updated"])
            .rows("posts")
            .gives(&["slug", "updated"])
            .rows("translated_posts")
            .gives(&["lang", "slug", "updated"])
            .load(|read, _| Box::pin(addresses(read))),
    );
    m.named_read(
        NamedRead::new("site.feed")
            .rows("posts")
            .gives(&["slug", "title", "published_at", "first_line"])
            .narrow_by(&["today", "tomorrow", "limit"])
            .load(|read, asked| Box::pin(posts(read, asked))),
    );
    m.named_read(
        NamedRead::new("site.post_dates")
            .value("post")
            .gives(&["published", "updated"])
            .narrow_by(&["slug"])
            .load(|read, asked| Box::pin(post_dates(read, asked))),
    );
    m.named_read(
        NamedRead::new("site.block")
            .value("block")
            .gives(&["id"])
            .narrow_by(&["slug", "block", "type"])
            .load(|read, asked| Box::pin(block(read, asked))),
    );
}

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

async fn all<T>(conn: &mut SqliteConnection, sql: &'static str) -> Result<Vec<T>, CommandError>
where
    T: for<'r> FromRow<'r, SqliteRow> + Send + Unpin,
{
    let rows = sqlx::query_as(sql).fetch_all(conn).await;
    Ok(rows.map_err(anyhow::Error::from)?)
}

async fn addresses(read: &mut Read) -> Result<Value, CommandError> {
    let plain = |rows: Vec<(String, String)>| -> Vec<Value> {
        let row = |(slug, updated)| json!({"slug": slug, "updated": updated});
        rows.into_iter().map(row).collect()
    };
    let translated = |rows: Vec<(String, String, String)>| -> Vec<Value> {
        let row = |(lang, slug, updated)| json!({"lang": lang, "slug": slug, "updated": updated});
        rows.into_iter().map(row).collect()
    };
    let conn = read.conn();
    Ok(json!({
        "pages": plain(all(conn, PAGES).await?),
        "translated_pages": translated(all(conn, TRANSLATED_PAGES).await?),
        "posts": plain(all(conn, POSTS).await?),
        "translated_posts": translated(all(conn, TRANSLATED_POSTS).await?),
    }))
}

/// The stored posts a feed can show, and no others: published, in the base
/// language, dated `today` or earlier (or not dated), newest first. `tomorrow`
/// is the UTC instant at which the next day starts in the site's timezone.
async fn posts(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    // A bare day is compared as a day; a time without a zone is UTC.
    let rows: Result<Vec<(String,)>, _> = sqlx::query_as(concat!(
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
    .bind(asked["today"].as_str())
    .bind(asked["tomorrow"].as_str())
    .bind(asked["limit"].as_i64())
    .fetch_all(read.conn())
    .await;
    let mut out = Vec::new();
    for (data,) in rows.map_err(anyhow::Error::from)? {
        match serde_json::from_str::<Post>(&data) {
            Ok(p) => out.push(json!({
                "slug": p.slug, "title": p.title, "published_at": p.published_at,
                "first_line": p.body.lines().next(),
            })),
            Err(e) => tracing::warn!(error = %e, "stored post unreadable; skipped"),
        }
    }
    Ok(json!({ "posts": out }))
}

/// When the post with this slug was published (made, without a date) and last
/// changed.
async fn post_dates(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let found: Result<Option<(String, String, String)>, _> = sqlx::query_as(
        "SELECT data, created_at, updated_at FROM site_post WHERE json_extract(data, '$.slug') = ?",
    )
    .bind(asked["slug"].as_str())
    .fetch_optional(read.conn())
    .await;
    let found = found.map_err(anyhow::Error::from)?;
    let post = found.map(|(data, created, updated)| {
        let published = serde_json::from_str::<Value>(&data)
            .ok()
            .and_then(|v| v["published_at"].as_str().map(str::to_owned))
            .unwrap_or(created);
        json!({"published": published, "updated": updated})
    });
    Ok(json!({ "post": post }))
}

/// Whether the published page `slug` holds the block `block` of that type,
/// pieces opened (a block inside one has its expanded id).
async fn block(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let found: Result<Option<String>, _> =
        sqlx::query_scalar("SELECT data FROM site_page WHERE json_extract(data, '$.slug') = ?")
            .bind(asked["slug"].as_str())
            .fetch_optional(read.conn())
            .await;
    let Some(data) = found.map_err(anyhow::Error::from)? else {
        return Ok(json!({ "block": null }));
    };
    let data: Value = serde_json::from_str(&data).map_err(anyhow::Error::from)?;
    let page = Page::lenient(&data).filter(|p| p.published);
    let page = page.map(|p| super::expand::expanded(&p));
    let mut blocks = page.iter().flat_map(|p| p.doc.blocks());
    let held = blocks.any(|b| asked["block"] == *b.id && asked["type"] == *b.type_);
    Ok(json!({ "block": held.then(|| json!({ "id": asked["block"] })) }))
}
