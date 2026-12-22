//! `/robots.txt` and `/sitemap.xml`: how search engines find the public
//! site. Only published content is listed; URLs are absolute, from the
//! configured `base_url`.

use crate::app::AppState;
use crate::public::server_error;
use axum::{
    extract::State,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use std::fmt::Write;

pub async fn robots(State(state): State<AppState>) -> Response {
    let sitemap = url(&state, "sitemap.xml");
    let body = format!(
        "User-agent: *\nAllow: /\nDisallow: /admin\nDisallow: /v1/\nDisallow: /f/\n\nSitemap: {sitemap}\n"
    );
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], body).into_response()
}

pub async fn sitemap(State(state): State<AppState>) -> Response {
    match entries(&state).await {
        Ok(entries) => {
            let mut xml = String::from(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
            );
            let hidden = if state.modules.is_enabled("seo") {
                karb_modules::seo_noindex(&state.read_pool).await
            } else {
                Vec::new()
            };
            for (loc, lastmod) in entries {
                if hidden.iter().any(|k| {
                    let path = loc
                        .strip_prefix(state.config.base_url.as_str().trim_end_matches('/'))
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
        Err(e) => server_error(&state, "sitemap", &e),
    }
}

/// `(absolute url, lastmod)`: published pages (`home` is `/`), then the
/// blog index (dated by its newest post), each published post, and what the
/// enabled modules list (ADR 0026).
async fn entries(state: &AppState) -> anyhow::Result<Vec<(String, String)>> {
    let mut out = Vec::new();
    let pages: Vec<(String, String)> = sqlx::query_as(
        "SELECT json_extract(data, '$.slug'), updated_at FROM site_page
         WHERE json_extract(data, '$.published') = 1
         ORDER BY json_extract(data, '$.slug') != 'home', json_extract(data, '$.slug')",
    )
    .fetch_all(&state.pool)
    .await?;
    for (slug, updated) in pages {
        let path = if slug == "home" { String::new() } else { slug };
        out.push((url(state, &path), day(&updated)));
    }
    let (_, ready) = crate::language::available(state).await;
    let translated: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT t.lang, json_extract(p.data, '$.slug'), p.updated_at
         FROM translation t JOIN site_page p ON p.id = t.target_id
         WHERE t.target_type = 'page' AND t.published = 1
           AND json_extract(p.data, '$.published') = 1
         ORDER BY t.lang, json_extract(p.data, '$.slug') != 'home', json_extract(p.data, '$.slug')",
    )
    .fetch_all(&state.pool)
    .await?;
    for (lang, slug, updated) in translated {
        if ready.iter().any(|l| l.as_str() == lang) {
            let path = if slug == "home" {
                lang
            } else {
                format!("{lang}/{slug}")
            };
            out.push((url(state, &path), day(&updated)));
        }
    }
    let posts: Vec<(String, String)> = sqlx::query_as(
        "SELECT json_extract(data, '$.slug'), updated_at FROM site_post
         WHERE json_extract(data, '$.published') = 1
         ORDER BY updated_at DESC, json_extract(data, '$.slug')",
    )
    .fetch_all(&state.pool)
    .await?;
    if let Some((_, newest)) = posts.first() {
        out.push((url(state, "blog"), day(newest)));
    }
    for (slug, updated) in posts {
        out.push((url(state, &format!("blog/{slug}")), day(&updated)));
    }
    // Posts and the blog index in each ready second language.
    let translated_posts: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT t.lang, json_extract(p.data, '$.slug'), p.updated_at
         FROM translation t JOIN site_post p ON p.id = t.target_id
         WHERE t.target_type = 'post' AND t.published = 1
           AND json_extract(p.data, '$.published') = 1
         ORDER BY t.lang, p.updated_at DESC, json_extract(p.data, '$.slug')",
    )
    .fetch_all(&state.pool)
    .await?;
    let mut blogs_seen: Vec<String> = Vec::new();
    for (lang, slug, updated) in translated_posts {
        if !ready.iter().any(|l| l.as_str() == lang) {
            continue;
        }
        if !blogs_seen.contains(&lang) {
            out.push((url(state, &format!("{lang}/blog")), day(&updated)));
            blogs_seen.push(lang.clone());
        }
        out.push((url(state, &format!("{lang}/blog/{slug}")), day(&updated)));
    }
    for e in crate::module_pages::sitemap_entries(state).await {
        let path = e.path.trim_start_matches('/');
        out.push((url(state, path), day(&e.lastmod)));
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

pub(crate) fn url(state: &AppState, path: &str) -> String {
    state
        .config
        .base_url
        .join(path)
        .map(String::from)
        .unwrap_or_else(|_| format!("{}{path}", state.config.base_url))
}

/// `YYYY-MM-DD` from a stored timestamp (W3C date, enough for crawlers).
fn day(ts: &str) -> String {
    ts.chars().take(10).collect()
}

fn escape(s: &str) -> String {
    // XML 1.0 has no way to write a control character other than tab and
    // the two line ends, so one pasted into a title is dropped.
    let s: String = s
        .chars()
        .filter(|c| !c.is_control() || matches!(c, '\t' | '\n' | '\r'))
        .collect();
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Adds the owner's SEO to a public HTML page on its way out (NC-15, #439).
/// Only a 200 `text/html` answer to a GET on a public address is touched;
/// the API, dashboard, media and static files pass untouched.
pub async fn inject_head(
    State(state): State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let path = req.uri().path().to_owned();
    let is_get = req.method() == axum::http::Method::GET;
    let res = next.run(req).await;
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
    if !is_get
        || reserved
        || res.status() != axum::http::StatusCode::OK
        || !is_html
        || res
            .headers()
            .contains_key(header::HeaderName::from_static("x-robots-tag"))
        || !state.modules.is_enabled("seo")
    {
        return res;
    }
    let (mut parts, body) = res.into_parts();
    let Ok(bytes) = axum::body::to_bytes(body, 4 * 1024 * 1024).await else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let Ok(html) = String::from_utf8(bytes.to_vec()) else {
        parts.headers.remove(header::CONTENT_LENGTH);
        return Response::from_parts(parts, axum::body::Body::from(bytes));
    };
    let post = post_dates(&state, &path).await;
    let origin = state
        .config
        .base_url
        .as_str()
        .trim_end_matches('/')
        .to_owned();
    let html = karb_modules::seo_inject(&state.read_pool, &origin, &path, post, html).await;
    parts.headers.remove(header::CONTENT_LENGTH);
    Response::from_parts(parts, axum::body::Body::from(html))
}

/// A blog post's published and modified dates (`YYYY-MM-DD`), for Article.
async fn post_dates(state: &AppState, path: &str) -> Option<(String, String)> {
    let slug = path.strip_prefix("/blog/")?.trim_end_matches('/');
    if slug.is_empty() || slug.contains('/') {
        return None;
    }
    let (data, created, updated): (String, String, String) = sqlx::query_as(
        "SELECT data, created_at, updated_at FROM site_post WHERE json_extract(data, '$.slug') = ?",
    )
    .bind(slug)
    .fetch_optional(&state.read_pool)
    .await
    .ok()??;
    let published = serde_json::from_str::<serde_json::Value>(&data)
        .ok()
        .and_then(|v| v["published_at"].as_str().map(str::to_owned))
        .unwrap_or(created);
    Some((day(&published), day(&updated)))
}

/// `/rss.xml`: the published posts, newest first, at most 50, as RSS 2.0.
/// The item's text is the post's excerpt line when it has one; the body is
/// never put in the feed. A post marked `noindex` is left out, as in the
/// sitemap.
pub async fn rss(State(state): State<AppState>) -> Response {
    let posts = match crate::public::published_posts(&state).await {
        Ok(p) => p,
        Err(e) => return server_error(&state, "rss", &e),
    };
    let (site, _) = match state.settings.get("site").await {
        Ok(s) => s,
        Err(e) => return server_error(&state, "rss", &anyhow::Error::from(e)),
    };
    let base = state.config.base_url.as_str().trim_end_matches('/');
    let hidden = if state.modules.is_enabled("seo") {
        karb_modules::seo_noindex(&state.read_pool).await
    } else {
        Vec::new()
    };
    let title = site["name"].as_str().unwrap_or_default();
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
    for post in shown.take(50) {
        let path = format!("/blog/{}", post.slug);
        let link = format!("{base}{path}");
        let _ = write!(
            xml,
            "<item><title>{}</title><link>{}</link><guid isPermaLink=\"true\">{}</guid>",
            escape(&post.title),
            escape(&link),
            escape(&link)
        );
        // A full time, or a bare day (taken as its first minute, UTC).
        if let Some(date) = post.published_at.as_deref().and_then(|at| {
            chrono::DateTime::parse_from_rfc3339(at)
                .or_else(|_| chrono::DateTime::parse_from_rfc3339(&format!("{at}T00:00:00Z")))
                .ok()
        }) {
            let _ = write!(xml, "<pubDate>{}</pubDate>", date.to_rfc2822());
        }
        if let Some(excerpt) = crate::posts_source::excerpt_of(&post.body) {
            let _ = write!(xml, "<description>{}</description>", escape(&excerpt));
        }
        xml.push_str("</item>\n");
    }
    xml.push_str("</channel></rss>\n");
    (
        [(header::CONTENT_TYPE, "application/rss+xml; charset=utf-8")],
        xml,
    )
        .into_response()
}
