//! `/robots.txt` and `/sitemap.xml`: how search engines find the public
//! site. Only published content is listed; URLs are absolute, from the
//! configured `base_url`.

use crate::app::AppState;
use crate::public::server_error;
use axum::{
    extract::State,
    http::header,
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
            for (loc, lastmod) in entries {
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
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
