//! `/robots.txt` and `/sitemap.xml`: how search engines find the public
//! site. Only published content is listed; URLs are absolute, from the
//! configured `base_url`. This file asks for what it needs by value; the
//! handlers that read it from the running site are in `crate::app`.

use axum::{
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use sqlx::SqlitePool;
use std::fmt::Write;
use url::Url;

pub(crate) fn robots(base: &Url) -> Response {
    let sitemap = url(base, "sitemap.xml");
    let body = format!(
        "User-agent: *\nAllow: /\nDisallow: /admin\nDisallow: /v1/\nDisallow: /f/\n\nSitemap: {sitemap}\n"
    );
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], body).into_response()
}

pub(crate) fn sitemap_xml(
    base: &Url,
    entries: Vec<(String, String)>,
    hidden: &[String],
) -> Response {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for (loc, lastmod) in entries {
        if hidden.iter().any(|k| {
            let path = loc
                .strip_prefix(base.as_str().trim_end_matches('/'))
                .unwrap_or(&loc);
            karb_module_seo_key(path).as_deref() == Some(k.as_str())
        }) {
            continue;
        }
        let _ = writeln!(
            xml,
            "<url><loc>{}</loc><lastmod>{}</lastmod></url>",
            escape(&loc),
            escape(&lastmod)
        );
    }
    xml.push_str("</urlset>\n");
    (
        [(header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        xml,
    )
        .into_response()
}

/// `(absolute url, lastmod)`: published pages (`home` is `/`), then the
/// blog index (dated by its newest post), each published post, and what the
/// enabled modules list (ADR 0026). `ready` is the second languages that are
/// ready; `listed` is the modules' `(path, lastmod)`.
pub(crate) async fn entries(
    pool: &SqlitePool,
    base: &Url,
    ready: &[&str],
    listed: Vec<(String, String)>,
) -> anyhow::Result<Vec<(String, String)>> {
    let mut out = Vec::new();
    let pages: Vec<(String, String)> = sqlx::query_as(
        "SELECT json_extract(data, '$.slug'), updated_at FROM site_page
         WHERE json_extract(data, '$.published') = 1
         ORDER BY json_extract(data, '$.slug') != 'home', json_extract(data, '$.slug')",
    )
    .fetch_all(pool)
    .await?;
    for (slug, updated) in pages {
        let path = if slug == "home" { String::new() } else { slug };
        out.push((url(base, &path), day(&updated)));
    }
    let translated: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT t.lang, json_extract(p.data, '$.slug'), p.updated_at
         FROM translation t JOIN site_page p ON p.id = t.target_id
         WHERE t.target_type = 'page' AND t.published = 1
           AND json_extract(p.data, '$.published') = 1
         ORDER BY t.lang, json_extract(p.data, '$.slug') != 'home', json_extract(p.data, '$.slug')",
    )
    .fetch_all(pool)
    .await?;
    for (lang, slug, updated) in translated {
        if ready.iter().any(|l| *l == lang) {
            let path = if slug == "home" {
                lang
            } else {
                format!("{lang}/{slug}")
            };
            out.push((url(base, &path), day(&updated)));
        }
    }
    let posts: Vec<(String, String)> = sqlx::query_as(
        "SELECT json_extract(p.data, '$.slug'), p.updated_at FROM site_post p
         WHERE json_extract(p.data, '$.published') = 1
           AND NOT EXISTS (SELECT 1 FROM record_language r WHERE r.target_id = p.id)
         ORDER BY p.updated_at DESC, json_extract(p.data, '$.slug')",
    )
    .fetch_all(pool)
    .await?;
    if let Some((_, newest)) = posts.first() {
        out.push((url(base, "blog"), day(newest)));
    }
    for (slug, updated) in posts {
        out.push((url(base, &format!("blog/{slug}")), day(&updated)));
    }
    // Posts and the blog index in each ready second language.
    let translated_posts: Vec<(String, String, String)> = sqlx::query_as(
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
         ORDER BY lang, updated_at DESC, slug",
    )
    .fetch_all(pool)
    .await?;
    let mut blogs_seen: Vec<String> = Vec::new();
    for (lang, slug, updated) in translated_posts {
        if !ready.iter().any(|l| *l == lang) {
            continue;
        }
        if !blogs_seen.contains(&lang) {
            out.push((url(base, &format!("{lang}/blog")), day(&updated)));
            blogs_seen.push(lang.clone());
        }
        out.push((url(base, &format!("{lang}/blog/{slug}")), day(&updated)));
    }
    for (path, lastmod) in listed {
        let path = path.trim_start_matches('/');
        out.push((url(base, path), day(&lastmod)));
    }
    Ok(out)
}

/// The matching key of a path (`/` is home), as the seo module keys rows.
fn karb_module_seo_key(path: &str) -> Option<String> {
    let path = path.split(['?', '#']).next().unwrap_or(path);
    if path.is_empty() || path == "/" {
        return Some("/".to_owned());
    }
    karb_modules::address_key(path)
}

pub(crate) fn url(base: &Url, path: &str) -> String {
    base.join(path)
        .map(String::from)
        .unwrap_or_else(|_| format!("{base}{path}"))
}

/// `YYYY-MM-DD` from a stored timestamp (W3C date, enough for crawlers).
fn day(ts: &str) -> String {
    ts.chars().take(10).collect()
}

fn escape(s: &str) -> String {
    // XML 1.0 has no way to write a control character other than tab and
    // the two line ends, nor U+FFFE and U+FFFF: one pasted into a title is
    // dropped.
    let s: String = s
        .chars()
        .filter(|&c| {
            matches!(c, '\t' | '\n' | '\r')
                || !(c.is_control() || matches!(c, '\u{FFFE}' | '\u{FFFF}'))
        })
        .collect();
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Whether the owner's SEO may be added to this answer (NC-15, #439). Only a
/// 200 `text/html` answer to a GET on a public address is; the API,
/// dashboard, media and static files pass untouched.
pub(crate) fn takes_head(path: &str, is_get: bool, res: &Response) -> bool {
    let reserved = ["/v1", "/admin", "/static", "/media", "/f"]
        .iter()
        .any(|p| {
            path == *p
                || path
                    .strip_prefix(p)
                    .is_some_and(|rest| rest.starts_with('/'))
        });
    let is_html = res
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("text/html"));
    is_get
        && !reserved
        && res.status() == StatusCode::OK
        && is_html
        && !res
            .headers()
            .contains_key(header::HeaderName::from_static("x-robots-tag"))
}

/// Adds the owner's SEO to a page [`takes_head`] accepted, on its way out.
pub(crate) async fn with_head(
    read_pool: &SqlitePool,
    base: &Url,
    path: &str,
    res: Response,
) -> Response {
    let (mut parts, body) = res.into_parts();
    let Ok(bytes) = axum::body::to_bytes(body, 4 * 1024 * 1024).await else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let Ok(html) = String::from_utf8(bytes.to_vec()) else {
        parts.headers.remove(header::CONTENT_LENGTH);
        return Response::from_parts(parts, axum::body::Body::from(bytes));
    };
    let post = post_dates(read_pool, path).await;
    let origin = base.as_str().trim_end_matches('/').to_owned();
    let html = karb_modules::seo_inject(read_pool, &origin, path, post, html).await;
    parts.headers.remove(header::CONTENT_LENGTH);
    Response::from_parts(parts, axum::body::Body::from(html))
}

/// A blog post's published and modified dates (`YYYY-MM-DD`), for Article.
async fn post_dates(read_pool: &SqlitePool, path: &str) -> Option<(String, String)> {
    let slug = path.strip_prefix("/blog/")?.trim_end_matches('/');
    if slug.is_empty() || slug.contains('/') {
        return None;
    }
    let (data, created, updated): (String, String, String) = sqlx::query_as(
        "SELECT data, created_at, updated_at FROM site_post WHERE json_extract(data, '$.slug') = ?",
    )
    .bind(slug)
    .fetch_optional(read_pool)
    .await
    .ok()??;
    let published = serde_json::from_str::<serde_json::Value>(&data)
        .ok()
        .and_then(|v| v["published_at"].as_str().map(str::to_owned))
        .unwrap_or(created);
    Some((day(&published), day(&updated)))
}

/// The feed holds at most this many posts.
const RSS_ITEMS: usize = 50;
/// The longest item description, in characters; a longer one is cut and
/// ends with an ellipsis.
const RSS_DESCRIPTION_CHARS: usize = 500;
const RSS_CACHE: &str = "public, max-age=300";

/// Today in the site's timezone (`YYYY-MM-DD`) and the UTC instant at which
/// tomorrow starts there.
fn day_bounds(now: DateTime<Utc>, tz: chrono_tz::Tz) -> (String, String) {
    let today = now.with_timezone(&tz).date_naive();
    let midnight = today.succ_opt().unwrap_or(today).and_time(NaiveTime::MIN);
    let cutoff = midnight
        .and_local_timezone(tz)
        .earliest()
        .map_or_else(|| midnight.and_utc(), |t| t.with_timezone(&Utc));
    (today.to_string(), cutoff.to_rfc3339())
}

/// The stored posts the feed can show, and no others: published, dated today
/// or earlier in the site's timezone (or not dated), newest first in `order`
/// (that of `/blog`): at most 50, and room for `spare` hidden ones.
pub(crate) async fn feed_rows(
    read_pool: &SqlitePool,
    now: DateTime<Utc>,
    tz: chrono_tz::Tz,
    order: &'static str,
    spare: usize,
) -> anyhow::Result<Vec<String>> {
    let (today, cutoff) = day_bounds(now, tz);
    // A bare day is compared as a day; a time without a zone is UTC.
    let sql = format!(
        "SELECT data FROM (
             SELECT data,
                    json_extract(data, '$.published_at') AS at,
                    json_extract(data, '$.slug') AS slug
             FROM site_post WHERE json_extract(data, '$.published') = 1
         )
         WHERE CASE WHEN date(at) = at THEN at <= ?1
                    ELSE coalesce(julianday(at) < julianday(?2), 1) END
         ORDER BY {order} LIMIT ?3"
    );
    let rows: Vec<(String,)> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(today)
        .bind(cutoff)
        .bind(i64::try_from(RSS_ITEMS + spare)?)
        .fetch_all(read_pool)
        .await?;
    Ok(rows.into_iter().map(|(d,)| d).collect())
}

/// A stored publish time as an instant. Without a zone it is UTC, and a bare
/// day is its first minute.
fn feed_date(at: &str) -> Option<DateTime<FixedOffset>> {
    DateTime::parse_from_rfc3339(at).ok().or_else(|| {
        let at = at.replacen(' ', "T", 1);
        NaiveDateTime::parse_from_str(&at, "%Y-%m-%dT%H:%M:%S%.f")
            .or_else(|_| NaiveDateTime::parse_from_str(&at, "%Y-%m-%dT%H:%M"))
            .or_else(|_| {
                NaiveDate::parse_from_str(&at, "%Y-%m-%d").map(|d| d.and_time(NaiveTime::MIN))
            })
            .ok()
            .map(|t| t.and_utc().fixed_offset())
    })
}

fn capped(text: &str) -> String {
    match text.char_indices().nth(RSS_DESCRIPTION_CHARS) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}

/// What the feed says about one post.
pub(crate) struct FeedItem {
    pub slug: String,
    pub title: String,
    pub published_at: Option<String>,
    pub excerpt: Option<String>,
}

/// `/rss.xml`: the published posts, newest first, at most 50, as RSS 2.0.
/// The item's text is the post's excerpt line when it has one; the body is
/// never put in the feed. A post marked `noindex` is left out, as in the
/// sitemap, and so is a post dated after today. One feed, in the base
/// language: there is none under a language prefix.
pub(crate) fn rss_xml(base: &Url, title: &str, posts: &[FeedItem], hidden: &[String]) -> String {
    let base = base.as_str().trim_end_matches('/');
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\"><channel>\n",
    );
    let _ = writeln!(xml, "<title>{}</title>", escape(title));
    let _ = writeln!(xml, "<link>{}/blog</link>", escape(base));
    let _ = writeln!(xml, "<description>{}</description>", escape(title));
    let shown = posts.iter().filter(|post| {
        let path = format!("/blog/{}", post.slug);
        !hidden
            .iter()
            .any(|k| karb_module_seo_key(&path).as_deref() == Some(k.as_str()))
    });
    for post in shown.take(RSS_ITEMS) {
        let link = format!("{base}/blog/{}", post.slug);
        let _ = write!(
            xml,
            "<item><title>{}</title><link>{}</link><guid isPermaLink=\"true\">{}</guid>",
            escape(&post.title),
            escape(&link),
            escape(&link)
        );
        if let Some(date) = post.published_at.as_deref().and_then(feed_date) {
            let _ = write!(xml, "<pubDate>{}</pubDate>", date.to_rfc2822());
        }
        if let Some(excerpt) = &post.excerpt {
            let _ = write!(
                xml,
                "<description>{}</description>",
                escape(&capped(excerpt))
            );
        }
        xml.push_str("</item>\n");
    }
    xml.push_str("</channel></rss>\n");
    xml
}

/// The feed's answer: its cache headers, and 304 when the reader's copy is
/// `fresh`.
pub(crate) fn rss_response(xml: String, etag: String, fresh: bool) -> Response {
    let common = [
        (header::CACHE_CONTROL, RSS_CACHE.to_owned()),
        (header::ETAG, etag),
    ];
    if fresh {
        return (StatusCode::NOT_MODIFIED, common).into_response();
    }
    (
        common,
        [(header::CONTENT_TYPE, "application/rss+xml; charset=utf-8")],
        xml,
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::day_bounds;

    #[test]
    fn the_day_turns_at_midnight_in_the_site_timezone() {
        // 22:00 UTC is already the next day in Tehran (+03:30).
        let now = "2026-12-07T22:00:00Z".parse().unwrap();
        assert_eq!(
            day_bounds(now, chrono_tz::Asia::Tehran),
            (
                "2026-12-08".to_owned(),
                "2026-12-08T20:30:00+00:00".to_owned()
            )
        );
    }
}
