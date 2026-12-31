//! The owner's SEO on a public page on its way out. This file asks for what it
//! needs by value; the layer that reads it from the running site is in
//! `crate::app`.

use axum::{
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use karb_public::day;
use sqlx::SqlitePool;
use url::Url;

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
    modules: &karb_core::module::ModuleRegistry,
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
    let html = karb_modules::seo_inject(modules, read_pool, &origin, path, post, html).await;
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
