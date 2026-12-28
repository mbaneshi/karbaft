//! The public site: pages, blog, theme static files, form submissions.

use crate::header_ui::HeaderSettings;
use crate::phone_ui::PhoneSettings;
use crate::style::StyleUse;
use crate::{
    analytics::{self, Visit},
    app::AppState,
    booking::{self, BookingQuery},
    forms,
    language::{self, PageLang},
};
use axum::{
    Router,
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use karb_core::settings::site::SiteSettings;
use karb_core::site::source;
use karb_core::site::{
    Block, ChromeSettings, Page, Post, Spacing, Surface, block_def, node::Node, props_valid,
    theme::ThemeSettings,
};
use karb_core::theme::scale::{Screen, SpaceStep, WidthStep};
use minijinja::{Value, context, value::Serde};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

mod address;
mod blocks;
mod context;
mod pagedata;
mod posts;
mod render;

pub use self::address::*;
pub use self::blocks::*;
pub use self::context::*;
pub use self::pagedata::*;
pub use self::posts::*;
pub use self::render::*;

pub fn public_router() -> Router<AppState> {
    Router::new()
        .route("/", get(home))
        .route("/blog", get(blog))
        .route("/blog/{slug}", get(blog_post))
        .route("/{lang}/blog", get(lang_blog).fallback(fallback))
        .route("/static/{*path}", get(static_file))
        .route("/robots.txt", get(crate::seo::robots))
        .route("/sitemap.xml", get(crate::seo::sitemap))
        .route("/rss.xml", get(crate::seo::rss))
        .route("/whats-new", get(crate::whats_new::whats_new))
        .route(
            "/f/{slug}/{block_id}",
            post(forms::submit).layer(DefaultBodyLimit::max(forms::BODY_LIMIT)),
        )
        .merge(booking::routes())
        .merge(crate::demo_link::routes())
        .merge(crate::fleet::demo_routes())
        .route("/{slug}", get(page_by_slug))
        .route("/{lang}/{slug}", get(lang_page).fallback(fallback))
        .route(
            "/{lang}/blog/{slug}",
            get(lang_blog_post).fallback(fallback),
        )
}

/// The key of an error that belongs to the whole form, not to one field: the
/// form block and the booking block print `errors.<this key>` above their
/// fields (`themes/default/blocks/form.html` and `booking.html` read the same
/// word). Written by the busy answer of a visitor's send.
pub const FORM_WIDE_ERROR: &str = "form";

/// What a form re-render needs (Task 6 passes the errors and values of the
/// submitted block; `sent` comes from `?sent=1` and applies to every form).
#[derive(Debug, Default, Clone)]
pub struct FormState {
    pub sent: bool,
    pub block_id: Option<String>,
    pub errors: BTreeMap<String, String>,
    pub values: BTreeMap<String, String>,
    /// The booking blocks' step choices (`?s=&p=&d=`).
    pub booking: BookingQuery,
}

#[derive(Deserialize)]
struct PageQuery {
    sent: Option<String>,
    s: Option<String>,
    p: Option<String>,
    d: Option<String>,
    w: Option<String>,
}

impl PageQuery {
    fn form_state(&self) -> FormState {
        FormState {
            sent: self.sent.as_deref() == Some("1"),
            booking: BookingQuery::new(self.s.as_deref(), self.p.as_deref(), self.d.as_deref())
                .with_page(self.w.as_deref()),
            ..Default::default()
        }
    }
}

fn ok_html(html: String) -> Response {
    Html(html).into_response()
}

pub(crate) fn server_error(state: &AppState, what: &str, e: &dyn std::fmt::Display) -> Response {
    tracing::error!(error = %e, "{what} failed");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Html(state.renderer.render_error_in(state.live.base().as_str())),
    )
        .into_response()
}

async fn home(State(state): State<AppState>, Query(q): Query<PageQuery>, visit: Visit) -> Response {
    counted(&state, &visit, home_inner(&state, q).await)
}

/// Counts the view when the response is a 200, then returns it.
pub(crate) fn counted(state: &AppState, visit: &Visit, res: Response) -> Response {
    analytics::count(state, visit, res.status());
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
    match state.renderer.render("home.html", context! { site, theme }) {
        Ok(html) => ok_html(html),
        Err(e) => server_error(&state, "home.html", &e),
    }
}

async fn page_by_slug(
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
async fn lang_page(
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
    match language::translated_page(state, lang, slug).await {
        Some(page) => {
            render_page_in(state, &page, &q.form_state(), false, None, None, false, &pl).await
        }
        // A page with no translation yet: the base page, not a dead link.
        None if matches!(load_page(state, slug).await, Ok(Some(_))) => to_base(StatusCode::FOUND),
        None => not_found_in(state, &pl.without_head()).await,
    }
}

/// Theme files are cached by browsers for a day and revalidated by content
/// hash after that, so moving between pages never re-downloads the font
/// (which made the text jump from the fallback font on every click).
async fn static_file(
    State(state): State<AppState>,
    Path(path): Path<String>,
    headers: HeaderMap,
) -> Response {
    let Some((bytes, mime)) = state.renderer.static_file(&path) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let etag = static_etag(&bytes);
    let fresh = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.split(',').any(|t| t.trim() == etag));
    let common = [
        (header::CACHE_CONTROL, STATIC_CACHE.to_owned()),
        (header::ETAG, etag),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
    ];
    if fresh {
        return (StatusCode::NOT_MODIFIED, common).into_response();
    }
    (common, [(header::CONTENT_TYPE, mime)], bytes).into_response()
}

const STATIC_CACHE: &str = "public, max-age=86400";

pub(crate) fn static_etag(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let d = Sha256::digest(bytes);
    let hex: String = d[..12].iter().map(|b| format!("{b:02x}")).collect();
    format!("\"{hex}\"")
}
