//! A sample site says so. `karb pack apply --demo` leaves a marker file in
//! the site's data folder before it writes made-up content; a server that
//! finds it at start puts a line above the header of every public page,
//! asks search engines not to index, and serves an empty sitemap. No pack
//! field or dashboard setting reaches it (operator notes:
//! `docs/guides/pack-format.md`).
//!
//! A public sample, one strangers walk into, also keeps nothing a visitor
//! sends. That is a setting of its own ([`PublicSample`]), off by default
//! and not tied to the marker: a demo made for one customer takes its forms
//! like any site. While it is on, [`gate`] refuses every write but the
//! dashboard's before any handler, rate limiter or body read.

use crate::api::auth::CurrentUser;
use crate::app::AppState;
use crate::language;
use crate::problem::Problem;
use crate::public::{base_ctx_in, server_error};
use axum::{
    body::Body,
    extract::{FromRequestParts, Request, State},
    http::{HeaderValue, Method, StatusCode, Uri, header, request::Parts},
    middleware::Next,
    response::{Html, IntoResponse, Response},
};
pub use karb_fleet_net::INTAKE_HEADER;
pub use karb_packs::sample_site::*;
use karb_public::sample::{Refusal, Write, brand_code, refusal, says_closed, write_to};
use minijinja::context;

/// The switch as stored now, read on every use: a change from the panel or
/// the command line holds from the next request, with no restart.
pub(crate) async fn forms_closed(state: &AppState) -> bool {
    let read = state.settings.get_typed::<PublicSample>().await;
    let broken = read.as_ref().err().map(ToString::to_string);
    let read = read.ok().map(|s| s.forms_closed);
    let marked = || is_sample(&state.config.data_dir);
    let closed = state.sample_forms.now(read, marked);
    if let Some(error) = broken {
        tracing::warn!(error, closed, "public sample setting unreadable");
    }
    closed
}

/// The header every answer of a sample site carries.
pub(crate) async fn noindex(mut res: Response) -> Response {
    res.headers_mut()
        .insert("x-robots-tag", HeaderValue::from_static("noindex"));
    res
}

/// The public sample's one gate. With the switch off the request passes
/// untouched. With it on, the answer says so, and a request that could write
/// is answered here unless [`write_to`] lets it through, its body never read.
pub(crate) async fn gate(State(state): State<AppState>, req: Request, next: Next) -> Response {
    if !forms_closed(&state).await {
        return next.run(req).await;
    }
    let mut res = if matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS) {
        let path = req.uri().path().to_owned();
        say_closed(&state, &path, next.run(req).await).await
    } else {
        let (mut parts, body) = req.into_parts();
        let taken = match write_to(parts.uri.path()) {
            Write::Open => true,
            Write::SignedIn => CurrentUser::from_request_parts(&mut parts, &state)
                .await
                .is_ok(),
            Write::Refused => false,
        };
        if taken {
            next.run(Request::from_parts(parts, body)).await
        } else {
            discarded(&state, &parts).await
        }
    };
    res.headers_mut()
        .insert(INTAKE_HEADER, HeaderValue::from_static(INTAKE_DISCARDED));
    res
}

/// A public page with [`closed_forms`] applied: every page any route answers
/// passes here, so no form template has to say it itself.
async fn say_closed(state: &AppState, path: &str, res: Response) -> Response {
    let kind = res.headers().get(header::CONTENT_TYPE);
    if !says_closed(path, kind.and_then(|v| v.to_str().ok())) {
        return res;
    }
    let (mut parts, body) = res.into_parts();
    let bytes = match axum::body::to_bytes(body, usize::MAX).await {
        Ok(b) => b,
        Err(e) => return server_error(state, "sample forms", &e),
    };
    parts.headers.remove(header::CONTENT_LENGTH);
    let page = match std::str::from_utf8(&bytes) {
        Ok(page) => page,
        Err(_) => return Response::from_parts(parts, Body::from(bytes)),
    };
    let lang = match lang_in(path) {
        Some(l) => language::for_lang(state, l, None).await,
        None => None,
    };
    let lang = match lang {
        Some(pl) => pl.lang,
        None => language::for_base(state, None).await.lang,
    };
    let page = closed_forms(page, crate::wording::t(lang, "sample_closed"));
    Response::from_parts(parts, Body::from(page))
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
    let says = |name| parts.headers.get(name).and_then(|v| v.to_str().ok());
    let refusal = refusal(path, [says(header::CONTENT_TYPE), says(header::ACCEPT)]);
    if refusal == Refusal::Nothing {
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
    if refusal == Refusal::Problem {
        return Problem::new(StatusCode::FORBIDDEN, "sample.discarded", message).into_response();
    }
    let (site, theme) = base_ctx_in(state, None, None, &pl).await;
    // Where a visitor's "a person wants a site" goes instead: the brand's
    // support page, when it has one.
    let brand = crate::brand::current();
    let code = brand_code(pl.lang);
    // A Portuguese sample is another brand's: no link to ours.
    let link = if pl.lang == karb_core::text::Lang::Pt && brand.is_built_in() {
        String::new()
    } else {
        brand.fill(crate::wording::t(pl.lang, "sample_contact"), code)
    };
    match state.renderer.render(
        "sample_notice.html",
        context! { site, theme, message, link, contact => brand.support() },
    ) {
        Ok(html) => (
            [(header::CACHE_CONTROL, HeaderValue::from_static("no-store"))],
            Html(html),
        )
            .into_response(),
        Err(e) => server_error(state, "sample_notice.html", &e),
    }
}
