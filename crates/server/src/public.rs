//! The public site: pages, blog, theme static files, form submissions.

use crate::{
    app::AppState,
    booking::{self},
    forms,
};
use axum::{
    Router,
    extract::{DefaultBodyLimit, State},
    http::{HeaderValue, Method, StatusCode, Uri, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};

mod blog;
mod draw;
mod frame;

pub(crate) use blog::*;
pub use draw::*;
pub use frame::*;

pub fn public_router() -> Router<AppState> {
    Router::new()
        .route("/", get(home))
        .route("/blog", get(blog))
        .route("/blog/{slug}", get(blog_post))
        .route("/{lang}/blog", get(lang_blog).fallback(fallback))
        .route("/static/{*path}", get(static_file))
        .route("/whats-new", get(crate::whats_new::whats_new))
        .route(
            "/f/{slug}/{block_id}",
            post(forms::submit).layer(DefaultBodyLimit::max(forms::BODY_LIMIT)),
        )
        .merge(booking::routes())
        .merge(crate::fleet::demo_routes())
        .route("/{slug}", get(page_by_slug))
        .route("/{lang}/{slug}", get(lang_page).fallback(fallback))
        .route(
            "/{lang}/blog/{slug}",
            get(lang_blog_post).fallback(fallback),
        )
}

/// Every request no route matched (#214). Without it such a request got the
/// framework's empty 404, so `/about/` or an old nested address showed a
/// blank page.
///
/// - The API, the dashboard and static files keep their bare 404: their
///   clients expect JSON or a file, never the site's HTML.
/// - A read whose address only differs by trailing slashes moves, for good,
///   to the address without them (sites moved from other stacks are linked
///   that way).
/// - Any other read gets the site's not-found page.
pub(crate) async fn fallback(State(state): State<AppState>, method: Method, uri: Uri) -> Response {
    let path = uri.path();
    let reserved = ["/v1", "/admin", "/static"].iter().any(|p| {
        path == *p
            || path
                .strip_prefix(p)
                .is_some_and(|rest| rest.starts_with('/'))
    });
    if reserved || !matches!(method, Method::GET | Method::HEAD) {
        return StatusCode::NOT_FOUND.into_response();
    }
    // An alias serves its content at the old address, before any redirect.
    if let Some(served) = alias_served(&state, &uri).await {
        return served;
    }
    // The owner's list of old addresses comes before the trailing-slash
    // rule: a rule for `/old/` is answered as written, in one hop.
    if let Some(verdict) = old_address(&state, &uri).await {
        return answered(not_found(&state).await, Some(verdict));
    }
    if let Some(to) = without_trailing_slash(&uri)
        && let Ok(location) = HeaderValue::try_from(to)
    {
        return (
            StatusCode::MOVED_PERMANENTLY,
            [(header::LOCATION, location)],
        )
            .into_response();
    }
    not_found(&state).await
}

/// What the owner's list of old addresses says about this request, if
/// anything (NC-14, #438). Reads only.
async fn old_address(state: &AppState, uri: &Uri) -> Option<karb_modules::OldAddress> {
    karb_modules::old_address(&state.modules, &state.read_pool, uri.path()).await
}

/// Turns a 404 `res` into the owner's answer: 301 to the new address, or 410
/// with the same not-found page.
fn answered(res: Response, verdict: Option<karb_modules::OldAddress>) -> Response {
    match verdict {
        Some(karb_modules::OldAddress::Moved(to)) => match HeaderValue::try_from(to) {
            Ok(location) => (
                StatusCode::MOVED_PERMANENTLY,
                [(header::LOCATION, location)],
            )
                .into_response(),
            Err(_) => res,
        },
        Some(karb_modules::OldAddress::Gone) => {
            let (mut parts, body) = res.into_parts();
            parts.status = StatusCode::GONE;
            parts.headers.insert(
                header::CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=3600"),
            );
            Response::from_parts(parts, body)
        }
        None => res,
    }
}

/// An old address: when a read ended in the site's 404, the redirect list may
/// know it. Runs only on a 404, so a live page, a post or a module page
/// always wins and a rule can never hide content.
pub(crate) async fn old_address_or(state: &AppState, uri: &Uri, res: Response) -> Response {
    if res.status() != StatusCode::NOT_FOUND {
        return res;
    }
    if let Some(served) = alias_served(state, uri).await {
        return served;
    }
    let verdict = old_address(state, uri).await;
    answered(res, verdict)
}

/// An alias (NC-19, #449): the old address answers 200 with the content of
/// the page or post it names, never a redirect. Runs only on a 404, so a
/// live address always wins; a missing or unpublished target stays a 404.
async fn alias_served(state: &AppState, uri: &Uri) -> Option<Response> {
    let res = match karb_modules::alias_target(&state.modules, &state.read_pool, uri.path()).await?
    {
        karb_modules::AliasTarget::Page(slug) => match load_page(state, &slug).await {
            Ok(Some(page)) => {
                let form = FormState::default();
                render_page(state, &page, &form, false, None).await
            }
            _ => return None,
        },
        karb_modules::AliasTarget::Post(slug) => blog_post_inner(state, slug).await,
    };
    (res.status() == StatusCode::OK).then_some(res)
}

/// The same address without its trailing slashes, or `None` when there is
/// nothing to trim or the result is not plainly an address on this site.
///
/// The result becomes a `Location` header, so it must never point elsewhere:
/// `//host` is a protocol-relative address and browsers read `\` as `/`.
/// Only unreserved characters, `/` and percent-escapes (Persian slugs) pass,
/// and an escaped slash or backslash is refused too.
fn without_trailing_slash(uri: &Uri) -> Option<String> {
    let path = uri.path();
    let trimmed = path.trim_end_matches('/');
    if trimmed.len() == path.len() || trimmed.is_empty() {
        return None;
    }
    let plain = trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'.' | b'_' | b'~' | b'%'));
    let lower = trimmed.to_ascii_lowercase();
    if !plain || trimmed.contains("//") || lower.contains("%2f") || lower.contains("%5c") {
        return None;
    }
    Some(match uri.query() {
        Some(q) => format!("{trimmed}?{q}"),
        None => trimmed.to_owned(),
    })
}
