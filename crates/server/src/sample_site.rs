//! A sample site says so. `karb pack apply --demo` leaves a marker file in
//! the site's data folder before it writes made-up content; a server that
//! finds it at start puts a line above the header of every public page,
//! asks search engines not to index, and serves an empty sitemap. No pack
//! field or dashboard setting reaches it (operator notes:
//! `docs/guides/pack-format.md`).
//!
//! It also keeps nothing a visitor sends: [`gate`] refuses every write but
//! the dashboard's before any handler, rate limiter or body read.

use crate::api::auth::CurrentUser;
use crate::app::AppState;
use crate::language;
use crate::problem::Problem;
use crate::public::{base_ctx_in, server_error};
use anyhow::Context;
use axum::{
    extract::{FromRequestParts, Request, State},
    http::{HeaderValue, Method, StatusCode, Uri, header, request::Parts},
    middleware::Next,
    response::{Html, IntoResponse, Response},
};
use chrono::{DateTime, Utc};
use minijinja::context;
use std::io::{ErrorKind, Write};
use std::path::Path;

/// The marker's name, directly in the data folder and nowhere else.
pub const FILE: &str = "sample-site";

/// The line a sample site shows, per language. The control room's demo check
/// looks for it.
pub const LINE_FA: &str = "این سایت نمونه است و برای نمایش ساخته شده";
pub const LINE_AR: &str = "هذا موقع تجريبي أُنشئ للعرض";
pub const LINE_EN: &str = "This is a sample site, made for demonstration";

/// The answer header, with [`INTAKE_DISCARDED`] as its value, by which a
/// sample site says it keeps nothing a visitor sends. The control room's demo
/// check reads it.
pub const INTAKE_HEADER: &str = "x-karb-sample-intake";
pub const INTAKE_DISCARDED: &str = "discarded";

/// Only a missing file means no: in doubt the site is a sample. Its content
/// is never read.
pub fn is_sample(data_dir: &Path) -> bool {
    !matches!(
        std::fs::symlink_metadata(data_dir.join(FILE)),
        Err(e) if e.kind() == ErrorKind::NotFound
    )
}

/// Writes the marker, one line for the operator. One already there is kept.
pub fn mark(data_dir: &Path, pack_id: &str, now: DateTime<Utc>) -> anyhow::Result<()> {
    let path = data_dir.join(FILE);
    let made = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path);
    match made {
        Ok(mut f) => writeln!(f, "{} {pack_id}", now.format("%Y-%m-%d")),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e),
    }
    .with_context(|| {
        format!(
            "cannot write {}: no made-up content was added",
            path.display()
        )
    })
}

/// The headers every answer of a sample site carries.
pub(crate) async fn stamp(mut res: Response) -> Response {
    let h = res.headers_mut();
    h.insert("x-robots-tag", HeaderValue::from_static("noindex"));
    h.insert(INTAKE_HEADER, HeaderValue::from_static(INTAKE_DISCARDED));
    res
}

/// Where a visitor's "a person wants a site" goes instead.
const CONTACT: &str = "https://karbaft.ir/contact";

/// The sample site's one gate, layered on such a site only: a request that
/// could write is answered here, unless [`open`] names it. The body is never
/// read.
pub(crate) async fn gate(State(state): State<AppState>, req: Request, next: Next) -> Response {
    if matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS) {
        return next.run(req).await;
    }
    let (mut parts, body) = req.into_parts();
    if open(&state, &mut parts).await {
        return next.run(Request::from_parts(parts, body)).await;
    }
    discarded(&state, &parts).await
}

/// The writes a sample site still takes: the owner's password sign-in, the
/// dashboard and its uploads, and `/v1` with a dashboard session. The routes
/// a visitor uses without one are refused whoever asks.
async fn open(state: &AppState, parts: &mut Parts) -> bool {
    let path = parts.uri.path().to_owned();
    match path.as_str() {
        "/v1/auth/login" | "/admin" => true,
        "/v1/auth/code" | "/v1/auth/code/verify" | "/v1/bot/links/redeem" | "/v1/bot/chat" => false,
        p if p.starts_with("/admin/") || p.starts_with("/blob/") => true,
        p if p.starts_with("/v1/") => CurrentUser::from_request_parts(parts, state).await.is_ok(),
        _ => false,
    }
}

/// The second language `path` is under, if any.
fn lang_in(path: &str) -> Option<karb_core::text::Lang> {
    language::parse(path.trim_start_matches('/').split('/').next()?)
}

/// What a refused write is answered: nothing for the visit beacon, a
/// problem for a script, else a page. Its language is the address's, or (a
/// form under `/f/` names it only in the body) that of the page it came from.
async fn discarded(state: &AppState, parts: &Parts) -> Response {
    let path = parts.uri.path();
    if path == "/a/e" {
        return StatusCode::NO_CONTENT.into_response();
    }
    let lang = lang_in(path).or_else(|| {
        let from = parts.headers.get(header::REFERER)?.to_str().ok()?;
        lang_in(from.parse::<Uri>().ok()?.path())
    });
    let pl = match lang {
        Some(l) => language::for_lang(state, l, None).await,
        None => None,
    };
    let pl = match pl {
        Some(pl) => pl,
        None => language::for_base(state, None).await,
    };
    let message = crate::wording::t(pl.lang, "sample_discarded");
    let says_json = |name| {
        parts
            .headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.contains("json"))
    };
    if path.starts_with("/v1/") || says_json(header::CONTENT_TYPE) || says_json(header::ACCEPT) {
        return Problem::new(StatusCode::FORBIDDEN, "sample.discarded", message).into_response();
    }
    let (site, theme) = base_ctx_in(state, None, None, &pl).await;
    let link = crate::wording::t(pl.lang, "sample_contact");
    match state.renderer.render(
        "sample_notice.html",
        context! { site, theme, message, link, contact => CONTACT },
    ) {
        Ok(html) => (
            [(header::CACHE_CONTROL, HeaderValue::from_static("no-store"))],
            Html(html),
        )
            .into_response(),
        Err(e) => server_error(state, "sample_notice.html", &e),
    }
}
