//! A page and a post in a second language, as stored (ADR 0028, slice 2a):
//! the published translation laid over what was written, and whether a
//! language is ready to be shown. Nothing here knows the server: the links
//! between the languages and the site's settings are its.

use crate::Post;
use crate::store::language as store_of;
use crate::store::stored::sort_newest;
use crate::translation::{self, Translation, merge};
use karb_core::site::Page;
use karb_core::site::translatable::{apply_page, apply_post, page_fields, post_fields};
use karb_core::text::Lang;
use serde_json::Value;
use sqlx::{SqliteConnection, SqlitePool};

fn localize_markdown(prefix: &str, md: &str) -> String {
    karb_languages::localize_markdown(prefix, md, &karb_core::module::is_public_prefix)
}

/// The published translation of a record in `lang`.
pub async fn published(
    conn: &mut SqliteConnection,
    ty: &str,
    id: &str,
    lang: Lang,
) -> Option<Translation> {
    translation::get(conn, ty, id, lang)
        .await
        .ok()
        .flatten()
        .filter(|t| t.published)
}

/// The published page with this slug: its id and stored value.
pub async fn page_row(conn: &mut SqliteConnection, slug: &str) -> Option<(String, Value)> {
    row(conn, store_of::PAGE, slug).await
}

/// The published post with this slug: its id and stored value.
pub async fn post_row(conn: &mut SqliteConnection, slug: &str) -> Option<(String, Value)> {
    row(conn, store_of::POST, slug).await
}

/// The published page or post (`sql`) with this slug.
async fn row(
    conn: &mut SqliteConnection,
    sql: &'static str,
    slug: &str,
) -> Option<(String, Value)> {
    let row = store_of::row(conn, sql, slug).await.ok().flatten();
    let (id, data) = row?;
    let v: Value = serde_json::from_str(&data).ok()?;
    (v["published"] == true).then_some((id, v))
}

/// The language a post was written in when it is not the site's base
/// language (`record_language`, ADR 0028): such a post has no base version,
/// it is listed and served only under its own language.
pub async fn own_lang(conn: &mut SqliteConnection, id: &str) -> Option<Lang> {
    let code = store_of::own_lang(conn, id).await.ok().flatten();
    code.and_then(|c| serde_json::from_value(Value::String(c)).ok())
}

/// The published posts of `lang`, newest first: those written in it, as
/// written, and the base-language posts that have a published translation,
/// with the translated title and body. With `slug`, only the posts with that
/// slug (a translation keeps the slug), so one post's page reads one post.
pub async fn translated_posts_of(pool: &SqlitePool, lang: Lang, slug: Option<&str>) -> Vec<Post> {
    let Ok(mut conn) = pool.acquire().await else {
        return vec![];
    };
    translated_posts_where(&mut conn, lang, slug).await
}

/// The published posts of `lang` on a given connection, newest first; with
/// `slug`, only those with that slug.
pub async fn translated_posts_where(
    conn: &mut SqliteConnection,
    lang: Lang,
    slug: Option<&str>,
) -> Vec<Post> {
    let rows = store_of::posts(conn, slug).await.unwrap_or_default();
    let prefix = format!("/{}", lang.as_str());
    let mut out = vec![];
    for (id, data, own) in rows {
        if let Some(p) = translated_row(conn, lang, &prefix, &id, &data, own.as_deref()).await {
            out.push(p);
        }
    }
    sort_newest(&mut out);
    out
}

/// One stored post as `lang` shows it: written in it, as written; a base
/// post with a published translation, translated; `None` otherwise.
async fn translated_row(
    conn: &mut SqliteConnection,
    lang: Lang,
    prefix: &str,
    id: &str,
    data: &str,
    own: Option<&str>,
) -> Option<Post> {
    let mut v = serde_json::from_str::<Value>(data).ok()?;
    if v["published"] != true {
        return None;
    }
    match own {
        // Written in this language: shown as written.
        Some(code) if code == lang.as_str() => {}
        // Written in another second language: not this language's.
        Some(_) => return None,
        None => {
            let tr = published(conn, "post", id, lang).await?;
            let m = merge(&post_fields(&v), &tr);
            apply_post(&mut v, &m.values);
        }
    }
    if let Some(b) = v["body"].as_str() {
        v["body"] = localize_markdown(prefix, b).into();
    }
    serde_json::from_value::<Post>(v).ok()
}

/// At most `limit` posts of [`translated_posts_where`], newest first, read in
/// the list's order until there are enough (a translation keeps the date
/// and the slug, so the order is known before translating).
pub async fn translated_newest_on(
    conn: &mut SqliteConnection,
    lang: Lang,
    limit: usize,
) -> Vec<Post> {
    const AT_ONCE: i64 = 64;
    let prefix = format!("/{}", lang.as_str());
    let mut out = Vec::with_capacity(limit.min(16));
    let mut offset: i64 = 0;
    while out.len() < limit {
        let rows = store_of::newest(conn, lang.as_str(), AT_ONCE, offset)
            .await
            .unwrap_or_default();
        let read = rows.len() as i64;
        offset += read;
        for (id, data, own) in rows {
            if out.len() == limit {
                break;
            }
            if let Some(p) = translated_row(conn, lang, &prefix, &id, &data, own.as_deref()).await {
                out.push(p);
            }
        }
        if read < AT_ONCE {
            break;
        }
    }
    out
}

/// Ready means a visitor would see a whole site: the home page, the site
/// name and the menu and footer are translated and published. The chrome row
/// is required even when the chrome has no labels (it may be empty), so a
/// label added later does not take a live language down: it shows the base
/// text until it is translated.
pub async fn ready(conn: &mut SqliteConnection, lang: Lang) -> bool {
    let Some((home, _)) = page_row(conn, "home").await else {
        return false;
    };
    published(conn, "page", &home, lang).await.is_some()
        && published(conn, "settings", "site", lang).await.is_some()
        && published(conn, "settings", "chrome", lang).await.is_some()
}

/// A language that was switched off after it had translations: its old
/// addresses move to the base language's page. `enabled` is the languages
/// that are switched on.
pub async fn retired(pool: &SqlitePool, enabled: &[Lang], lang: Lang) -> bool {
    !enabled.contains(&lang) && store_of::translated_into(pool, lang.as_str()).await
}

/// The page `slug` in `lang`: its published translation laid over the page.
/// `None` when the page is missing, unpublished or not translated.
pub async fn translated_page(pool: &SqlitePool, lang: Lang, slug: &str) -> Option<Page> {
    let mut conn = pool.acquire().await.ok()?;
    let (id, mut page) = page_row(&mut conn, slug).await?;
    let tr = published(&mut conn, "page", &id, lang).await?;
    let m = merge(&page_fields(&page), &tr);
    apply_page(&mut page, &m.values);
    let prefix = format!("/{}", lang.as_str());
    karb_languages::localize_page(&mut page, &prefix, &karb_core::module::is_public_prefix);
    Page::lenient(&page)
}
