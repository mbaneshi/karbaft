//! What the shared program for the public side reads of the pages and posts,
//! by name: it knows neither their tables nor their shape.

use super::{Page, Post};
use crate::command::CommandError;
use crate::module::ModuleBuilder;
use crate::module_db::Read;
use crate::named_read::NamedRead;
use crate::translation_text::{Translation, merge};
use karb_tree::translatable::page_fields;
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
    // Temporary: it leaves with the pages, when they leave the kernel.
    m.named_read(
        NamedRead::new("site.menu")
            .rows("pages")
            .gives(&["slug", "title"])
            .value("privacy")
            .gives(&["published"])
            .value("posts")
            .gives(&["published"])
            .narrow_by(&["lang"])
            .load(|read, asked| Box::pin(menu(read, asked))),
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

/// What the automatic menu and the blog's link are made of. `pages` leaves out
/// the home page and the privacy notice, which the footer links. In a second
/// language: the pages with a published translation, under their translated
/// titles. A part that cannot be read is left empty and said in the log.
async fn menu(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let lang = asked["lang"].as_str();
    let rows: Vec<(String, String, String)> = all(read.conn(), MENU).await.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "menu pages failed to load");
        Vec::new()
    });
    let privacy = rows.iter().any(|(_, slug, _)| slug == "privacy");
    let mut pages: Vec<(String, String, String)> = rows;
    pages.retain(|(_, slug, _)| slug != "home" && slug != "privacy");
    if let Some(lang) = lang {
        let words: Vec<(String, Option<String>)> = sqlx::query_as(PAGE_WORDS)
            .bind(lang)
            .fetch_all(read.conn())
            .await
            .unwrap_or_else(|e| {
                tracing::warn!(error = %e, "translated menu titles failed to load");
                Vec::new()
            });
        let words: std::collections::BTreeMap<String, String> = words
            .into_iter()
            .filter_map(|(id, title)| {
                if title.is_none() {
                    tracing::warn!(page = %id, "a page translation cannot be read; left out of the menu");
                }
                Some((id, title?))
            })
            .collect();
        pages = pages
            .into_iter()
            .filter_map(|(id, slug, title)| {
                let fields = serde_json::from_str(words.get(&id)?).ok()?;
                let tr = Translation {
                    fields,
                    published: true,
                };
                let base = page_fields(&json!({ "title": title }));
                let title = merge(&base, &tr).values.remove("title");
                Some((id, slug, title.unwrap_or_default()))
            })
            .collect();
    }
    let has_post: Result<bool, sqlx::Error> = match lang {
        None => sqlx::query_scalar(HAS_POST).fetch_one(read.conn()).await,
        Some(lang) => {
            sqlx::query_scalar(HAS_POST_IN)
                .bind(lang)
                .fetch_one(read.conn())
                .await
        }
    };
    // In the base language the link stays when the lookup fails, as it always
    // was.
    let has_post = has_post.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "published-post lookup failed");
        lang.is_none()
    });
    let row = |(_, slug, title)| json!({"slug": slug, "title": title});
    Ok(json!({
        "pages": pages.into_iter().map(row).collect::<Vec<Value>>(),
        "privacy": { "published": privacy },
        "posts": { "published": has_post },
    }))
}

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
