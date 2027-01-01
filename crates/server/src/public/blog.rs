//! The routes of the home page, the pages, the blog and the theme's static files.

use super::*;
use crate::{
    app::AppState,
    language::{self},
};
use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, Method, StatusCode, Uri, header},
    response::{IntoResponse, Response},
};
use karb_public::{STATIC_CACHE, blog_html, home_html, post_html, theme_file};
use karb_site::Post;
use karb_visits::analytics::Visit;

pub(super) async fn home(
    State(state): State<AppState>,
    Query(q): Query<PageQuery>,
    visit: Visit,
) -> Response {
    counted(&state, &visit, home_inner(&state, q).await)
}

/// Counts the view when the response is a 200, then returns it.
pub(crate) fn counted(state: &AppState, visit: &Visit, res: Response) -> Response {
    crate::api::visits::count(state, visit, res.status());
    res
}

async fn home_inner(state: &AppState, q: PageQuery) -> Response {
    let state = state.clone();
    match load_page(&state, "home").await {
        Ok(Some(page)) => {
            let form = q.form_state();
            return render_page(&state, &page, &form, false, None).await;
        }
        Ok(None) => {}
        Err(e) => return server_error(&state, "home page lookup", &e),
    }
    let (site, theme) = base_ctx(&state).await;
    match home_html(&state.renderer, site, theme) {
        Ok(html) => ok_html(html),
        Err(e) => server_error(&state, "home.html", &e),
    }
}

pub(super) async fn page_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(q): Query<PageQuery>,
    visit: Visit,
    uri: Uri,
) -> Response {
    if let Some(lang) = language::parse(&slug)
        && language::claims(&state, lang).await
    {
        let res = lang_inner(&state, lang, "home", q).await;
        return counted(&state, &visit, res);
    }
    let res = match load_page(&state, &slug).await {
        Ok(Some(page)) => {
            let form = q.form_state();
            render_page(&state, &page, &form, false, None).await
        }
        Ok(None) => not_found(&state).await,
        Err(e) => server_error(&state, "page lookup", &e),
    };
    let res = old_address_or(&state, &uri, res).await;
    counted(&state, &visit, res)
}

/// `/{lang}/{slug}`: a page in a second language. Any other two-segment
/// address is what the router's fallback has always made of it.
pub(super) async fn lang_page(
    State(state): State<AppState>,
    Path((code, slug)): Path<(String, String)>,
    Query(q): Query<PageQuery>,
    visit: Visit,
    method: Method,
    uri: Uri,
) -> Response {
    let Some(lang) = language::parse(&code) else {
        return fallback(State(state), method, uri).await;
    };
    let res = lang_inner(&state, lang, &slug, q).await;
    let res = old_address_or(&state, &uri, res).await;
    counted(&state, &visit, res)
}

async fn lang_inner(
    state: &AppState,
    lang: karb_core::text::Lang,
    slug: &str,
    q: PageQuery,
) -> Response {
    let to_base = |code: StatusCode| {
        let to = if slug == "home" {
            "/".to_owned()
        } else {
            format!("/{slug}")
        };
        (code, [(header::LOCATION, to)]).into_response()
    };
    let Some(pl) = language::for_lang(state, lang, Some(slug)).await else {
        if language::plain_slug(slug) && language::retired(state, lang).await {
            return to_base(StatusCode::MOVED_PERMANENTLY);
        }
        return not_found(state).await;
    };
    if !language::plain_slug(slug) {
        return not_found_in(state, &pl.without_head()).await;
    }
    match karb_site::language::translated_page(&state.pool, lang, slug).await {
        Some(page) => {
            render_page_in(state, &page, &q.form_state(), false, None, None, false, &pl).await
        }
        // A page with no translation yet: the base page, not a dead link.
        None if matches!(load_page(state, slug).await, Ok(Some(_))) => to_base(StatusCode::FOUND),
        None => not_found_in(state, &pl.without_head()).await,
    }
}

async fn published_posts(state: &AppState) -> anyhow::Result<Vec<Post>> {
    let mut conn = state.pool.acquire().await?;
    published_posts_on(&mut conn).await
}

pub(super) async fn blog(State(state): State<AppState>, visit: Visit) -> Response {
    counted(&state, &visit, blog_inner(&state).await)
}

async fn blog_inner(state: &AppState) -> Response {
    let state = state.clone();
    let posts = match published_posts(&state).await {
        Ok(p) => p,
        Err(e) => return server_error(&state, "blog lookup", &e),
    };
    let pl = language::for_base_of(&state, language::Subject::Blog).await;
    let (site, theme) = base_ctx_in(&state, None, None, &pl).await;
    match blog_html(&state.renderer, site, theme, &posts) {
        Ok(html) => ok_html(html),
        Err(e) => server_error(&state, "blog.html", &e),
    }
}

pub(super) async fn blog_post(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    visit: Visit,
    uri: Uri,
) -> Response {
    let res = blog_post_inner(&state, slug).await;
    let res = old_address_or(&state, &uri, res).await;
    counted(&state, &visit, res)
}

pub(super) async fn blog_post_inner(state: &AppState, slug: String) -> Response {
    let state = state.clone();
    let found = match state.pool.acquire().await {
        Ok(mut conn) => published_post_on(&mut conn, &slug).await,
        Err(e) => Err(e.into()),
    };
    let post = match found {
        Ok(Some(p)) => p,
        Ok(None) => return not_found(&state).await,
        Err(e) => return server_error(&state, "post lookup", &e),
    };
    let pl = language::for_base_of(&state, language::Subject::Post(&slug)).await;
    let (site, theme) = base_ctx_in(&state, None, None, &pl).await;
    match post_html(&state.renderer, site, theme, &post) {
        Ok(html) => ok_html(html),
        Err(e) => server_error(&state, "post.html", &e),
    }
}

/// `/{lang}/blog`: the translated posts of a second language.
pub(super) async fn lang_blog(
    State(state): State<AppState>,
    Path(code): Path<String>,
    visit: Visit,
    method: Method,
    uri: Uri,
) -> Response {
    let Some(lang) = language::parse(&code) else {
        return fallback(State(state), method, uri).await;
    };
    let res = lang_blog_inner(&state, lang, None).await;
    counted(&state, &visit, res)
}

/// `/{lang}/blog/{slug}`: one translated post.
pub(super) async fn lang_blog_post(
    State(state): State<AppState>,
    Path((code, slug)): Path<(String, String)>,
    visit: Visit,
    method: Method,
    uri: Uri,
) -> Response {
    let Some(lang) = language::parse(&code) else {
        return fallback(State(state), method, uri).await;
    };
    let res = lang_blog_inner(&state, lang, Some(&slug)).await;
    let res = old_address_or(&state, &uri, res).await;
    counted(&state, &visit, res)
}

async fn lang_blog_inner(
    state: &AppState,
    lang: karb_core::text::Lang,
    slug: Option<&str>,
) -> Response {
    let subject = match slug {
        Some(s) => language::Subject::Post(s),
        None => language::Subject::Blog,
    };
    let Some(pl) = language::for_lang_of(state, lang, subject).await else {
        if language::retired(state, lang).await {
            let to = slug.map_or("/blog".to_owned(), |s| format!("/blog/{s}"));
            return (StatusCode::MOVED_PERMANENTLY, [(header::LOCATION, to)]).into_response();
        }
        return not_found(state).await;
    };
    // One post: only that slug is read and translated.
    let posts = karb_site::language::translated_posts_of(&state.pool, lang, slug).await;
    let (site, theme) = base_ctx_in(state, None, None, &pl).await;
    let (template, html) = match slug {
        None => ("blog.html", blog_html(&state.renderer, site, theme, &posts)),
        Some(s) => match posts.into_iter().find(|p| p.slug == s) {
            Some(post) => ("post.html", post_html(&state.renderer, site, theme, &post)),
            None => return not_found_in(state, &pl.without_head()).await,
        },
    };
    match html {
        Ok(html) => ok_html(html),
        Err(e) => server_error(state, template, &e),
    }
}

/// Theme files are cached by browsers for a day and revalidated by content
/// hash after that, so moving between pages never re-downloads the font
/// (which made the text jump from the fallback font on every click).
pub(super) async fn static_file(
    State(state): State<AppState>,
    Path(path): Path<String>,
    headers: HeaderMap,
) -> Response {
    let held = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok());
    let Some(file) = theme_file(&state.renderer, &path, held) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let common = [
        (header::CACHE_CONTROL, STATIC_CACHE.to_owned()),
        (header::ETAG, file.etag),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
    ];
    if file.unchanged {
        return (StatusCode::NOT_MODIFIED, common).into_response();
    }
    (common, [(header::CONTENT_TYPE, file.mime)], file.bytes).into_response()
}
