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
use anyhow::Context;
use axum::{
    body::Body,
    extract::{FromRequestParts, Request, State},
    http::{HeaderValue, Method, StatusCode, Uri, header, request::Parts},
    middleware::Next,
    response::{Html, IntoResponse, Response},
};
use chrono::{DateTime, Utc};
use karb_core::{auth::Actor, ctx::Ctx, settings::SettingsGroup};
use minijinja::context;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::io::{ErrorKind, Write};
use std::path::Path;

/// The marker's name, directly in the data folder and nowhere else.
pub const FILE: &str = "sample-site";

/// The line a sample site shows, per language. The control room's demo check
/// looks for it.
pub const LINE_FA: &str = "این سایت نمونه است و برای نمایش ساخته شده";
pub const LINE_AR: &str = "هذا موقع تجريبي أُنشئ للعرض";
pub const LINE_EN: &str = "This is a sample site, made for demonstration";
pub const LINE_PT: &str = "Este é um site de exemplo, criado para demonstração";

/// The answer header, with [`INTAKE_DISCARDED`] as its value, by which a
/// public sample says it keeps nothing a visitor sends. The control room's demo
/// check reads it.
pub const INTAKE_HEADER: &str = "x-karb-sample-intake";
pub const INTAKE_DISCARDED: &str = "discarded";

/// «نمونهٔ عمومی»: the switch that closes visitors' forms.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PublicSample {
    #[serde(default)]
    #[schemars(extend(
        "x-label" = "فرم‌های بازدیدکننده بسته است",
        "x-widget" = "boolean",
        "x-hint" = "فقط برای نمونهٔ عمومی که غریبه‌ها می‌بینند: هیچ درخواستی ثبت یا فرستاده نمی‌شود. برای سایت نمایشی یک مشتری خاموش بماند."
    ))]
    pub forms_closed: bool,
}

impl SettingsGroup for PublicSample {
    const GROUP: &'static str = "public_sample";
    const LABEL: &'static str = "نمونهٔ عمومی";
    const AUDIT_VALUES: &'static [&'static str] = &["forms_closed"];
}

/// The switch as stored now, read on every use: a change from the panel or
/// the command line holds from the next request, with no restart. While it
/// cannot be read, the last value read holds; before any, the forms are closed
/// only on a site that carries the sample marker, so a real site never turns
/// its visitors away.
pub(crate) async fn forms_closed(state: &AppState) -> bool {
    let read = state.settings.get_typed::<PublicSample>().await;
    let mut last = state
        .sample_forms
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    match read {
        Ok(s) => *last.insert(s.forms_closed),
        Err(e) => {
            let closed = last.unwrap_or_else(|| is_sample(&state.config.data_dir));
            tracing::warn!(error = %e, closed, "public sample setting unreadable");
            closed
        }
    }
}

/// `--public-sample` of `karb pack apply`, and the line it prints.
pub async fn apply_switch(state: &AppState, dry_run: bool) -> anyhow::Result<&'static str> {
    Ok(if dry_run || close_forms(state).await? {
        "+ setting public_sample on"
    } else {
        "= setting public_sample on"
    })
}

/// Switches it on for the operator (`karb pack apply --public-sample`);
/// false when it already was.
pub async fn close_forms(state: &AppState) -> anyhow::Result<bool> {
    let group = PublicSample::GROUP;
    let (value, version) = state
        .settings
        .get(group)
        .await
        .map_err(|e| anyhow::anyhow!("reading {group} settings: {e}"))?;
    if value["forms_closed"] == true {
        return Ok(false);
    }
    let mut actor = Actor::job(&[]);
    actor.perms = vec!["settings:write".into()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: Some("cli:public-sample".to_owned()),
    };
    let input = json!({"group": group, "value": {"forms_closed": true}, "version": version});
    state
        .commands
        .run(&ctx, "settings.update", input)
        .await
        .map_err(|e| anyhow::anyhow!("switching {group} on: {e:?}"))?;
    Ok(true)
}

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

/// The header every answer of a sample site carries.
pub(crate) async fn noindex(mut res: Response) -> Response {
    res.headers_mut()
        .insert("x-robots-tag", HeaderValue::from_static("noindex"));
    res
}

/// The public sample's one gate. With the switch off the request passes
/// untouched. With it on, the answer says so, and a request that could write
/// is answered here unless [`open`] names it, its body never read.
pub(crate) async fn gate(State(state): State<AppState>, req: Request, next: Next) -> Response {
    if !forms_closed(&state).await {
        return next.run(req).await;
    }
    let mut res = if matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS) {
        let path = req.uri().path().to_owned();
        say_closed(&state, &path, next.run(req).await).await
    } else {
        let (mut parts, body) = req.into_parts();
        if open(&state, &mut parts).await {
            next.run(Request::from_parts(parts, body)).await
        } else {
            discarded(&state, &parts).await
        }
    };
    res.headers_mut()
        .insert(INTAKE_HEADER, HeaderValue::from_static(INTAKE_DISCARDED));
    res
}

/// The writes a public sample still takes: the owner's password sign-in, the
/// one-time setup link we hand out, the dashboard and its uploads, and `/v1` with a dashboard session. The routes
/// a visitor uses without one are refused whoever asks.
async fn open(state: &AppState, parts: &mut Parts) -> bool {
    let path = parts.uri.path().to_owned();
    match path.as_str() {
        "/v1/auth/login" | "/v1/auth/setup" | "/admin" => true,
        "/v1/auth/code" | "/v1/auth/code/verify" | "/v1/bot/links/redeem" | "/v1/bot/chat" => false,
        p if p.starts_with("/admin/") || p.starts_with("/blob/") => true,
        p if p.starts_with("/v1/") => CurrentUser::from_request_parts(parts, state).await.is_ok(),
        _ => false,
    }
}

/// A public page with [`closed_forms`] applied: every page any route answers
/// passes here, so no form template has to say it itself.
async fn say_closed(state: &AppState, path: &str, res: Response) -> Response {
    let html = res
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("text/html"));
    // The dashboard and stored files are not visitors' forms.
    let ours = ["/admin", "/blob/", "/media/"]
        .iter()
        .any(|p| path.starts_with(p));
    if !html || ours {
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

/// `html` with `line` directly above the submit button of every form that
/// posts (the forms [`gate`] refuses; a search form sends with GET). A row of
/// buttons is kept whole, and a form with no button says it at its end.
pub fn closed_forms(html: &str, line: &str) -> String {
    // Same length as `html`, so an offset in one is an offset in the other.
    let lower = html.to_ascii_lowercase();
    let line = format!(
        "<p class=\"note muted sample-closed\" role=\"note\" style=\"grid-column:1/-1;margin:0\">{line}</p>"
    );
    let mut out = String::with_capacity(html.len());
    let (mut done, mut from) = (0, 0);
    while let Some(start) = lower[from..].find("<form").map(|i| from + i) {
        let Some(open) = lower[start..].find('>').map(|i| start + i + 1) else {
            break;
        };
        let end = lower[open..]
            .find("</form")
            .map_or(html.len(), |i| open + i);
        from = end;
        if !lower[start..open].contains("method=\"post\"") {
            continue;
        }
        let at = submit_at(&lower[open..end]).map_or(end, |i| open + i);
        out += &html[done..at];
        out += &line;
        done = at;
    }
    out += &html[done..];
    out
}

/// Where the line goes in a form's inside: before the first submit button a
/// visitor sees, or before the row of buttons that holds it.
fn submit_at(form: &str) -> Option<usize> {
    let at = form.match_indices('<').map(|(i, _)| i).find(|&i| {
        let tag = &form[i..i + form[i..].find('>').unwrap_or(form.len() - i)];
        let button = tag.starts_with("<button") && !tag.contains("type=\"button\"");
        let input = tag.starts_with("<input") && tag.contains("type=\"submit\"");
        (button || input) && !tag.contains(" hidden")
    })?;
    let row = form[..at].rfind("<div class=\"buttons\">");
    Some(
        row.filter(|&r| !form[r..at].contains("</div"))
            .unwrap_or(at),
    )
}

/// The second language `path` is under, if any.
fn lang_in(path: &str) -> Option<karb_core::text::Lang> {
    language::parse(path.trim_start_matches('/').split('/').next()?)
}

/// The language code the brand's own words are asked in: the brand has no
/// Portuguese edition, so a Portuguese page gets the English one.
fn brand_code(lang: karb_core::text::Lang) -> &'static str {
    if lang == karb_core::text::Lang::Pt {
        "en"
    } else {
        lang.as_str()
    }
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

#[cfg(test)]
mod tests {
    use super::brand_code;
    use karb_core::text::Lang;

    #[test]
    fn the_brand_is_asked_in_the_page_language_or_english() {
        let asked = [Lang::Fa, Lang::Ar, Lang::En, Lang::Pt].map(brand_code);
        assert_eq!(asked, ["fa", "ar", "en", "en"]);
    }
}
