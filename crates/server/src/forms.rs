//! `POST /f/{slug}/{block_id}`: the no-JS public form. The first
//! internet-reachable write path: a capped body here, then the block's
//! action through the one visitor path (`crate::action`): honeypot, per-IP
//! limit, consent, an anonymous `visitor` actor that may only run an intake
//! command, and no logging of what the visitor typed (lead data is personal
//! data). The notices live here; the limiter and the client key in `limiter`.

use crate::action::{self, Outcome};
use crate::app::AppState;
use crate::language::{self, PageLang};
use crate::limiter::ClientKey;
use crate::public::{FormState, base_ctx, load_page, render_page, render_page_in, server_error};
use crate::render::Renderer;
use axum::{
    Form,
    extract::{Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{Html, IntoResponse, Response},
};
use karb_core::site::Page;
use karb_core::text::Lang;
use minijinja::{Value, context};
use std::collections::BTreeMap;

/// Request bodies above this are refused with 413 before any work.
pub const BODY_LIMIT: usize = 16 * 1024;

async fn notice(state: &AppState, status: StatusCode, said: Notice) -> Response {
    let (site, theme) = base_ctx(state).await;
    match notice_html(&state.renderer, site, theme, said) {
        Ok(html) => (status, Html(html)).into_response(),
        Err(e) => server_error(state, "notice.html", &e),
    }
}

pub(crate) async fn closed(state: &AppState) -> Response {
    let said = closed_notice(state.live.base());
    notice(state, StatusCode::NOT_FOUND, said).await
}

/// See Other to the page the form was on, at [`sent_address`].
fn sent(state: &AppState, slug: &str, block_id: &str, lang: Option<Lang>) -> Response {
    match HeaderValue::try_from(sent_address(slug, block_id, lang)) {
        Ok(to) => (StatusCode::SEE_OTHER, [(header::LOCATION, to)]).into_response(),
        Err(e) => server_error(state, "form redirect", &e),
    }
}

/// `None` when `client` may submit now; else the 429 notice. Every
/// submission past the honeypot counts.
pub(crate) async fn rate_limited(state: &AppState, client: &str) -> Option<Response> {
    if state.intake_limiter.allow(client, state.clock.now()) {
        return None;
    }
    Some(too_many(state, 600).await)
}

/// The 429 notice, to be tried again in `secs`.
pub(crate) async fn too_many(state: &AppState, secs: u64) -> Response {
    let said = too_many_notice(state.live.base());
    let mut res = notice(state, StatusCode::TOO_MANY_REQUESTS, said).await;
    res.headers_mut()
        .insert(header::RETRY_AFTER, HeaderValue::from(secs));
    res
}

/// The page again with a form's errors, in the second language `lang`
/// (`None`, the base language: the page itself).
pub(crate) async fn render_in_lang(
    state: &AppState,
    page: &Page,
    form: &FormState,
    lang: Option<Lang>,
) -> Response {
    let Some(lang) = lang else {
        return render_page(state, page, form, false, None).await;
    };
    match language::for_lang_of(state, lang, language::Subject::Page(Some(&page.slug))).await {
        Some(pl) => {
            let shown = language::translated_page(state, lang, &page.slug)
                .await
                .unwrap_or_else(|| page.clone());
            render_page_in(state, &shown, form, false, None, None, false, &pl).await
        }
        None => render_page(state, page, form, false, None).await,
    }
}

/// The page again with the form's errors, in the language it was sent from.
async fn render_form_page(
    state: &AppState,
    page: &Page,
    form: &FormState,
    pl: Option<&PageLang>,
) -> Response {
    match pl {
        Some(pl) => render_page_in(state, page, form, false, None, None, false, pl).await,
        None => render_page(state, page, form, false, None).await,
    }
}

pub async fn submit(
    State(state): State<AppState>,
    Path((slug, block_id)): Path<(String, String)>,
    ClientKey(client): ClientKey,
    Form(fields): Form<Vec<(String, String)>>,
) -> Response {
    // The published page and the action of the block, found by its id.
    let page = match load_page(&state, &slug).await {
        Ok(Some(p)) => p,
        Ok(None) => return closed(&state).await,
        Err(e) => return server_error(&state, "form page lookup", &e),
    };
    let Some(act) = action::of_block(&page, &block_id) else {
        return closed(&state).await;
    };

    // The language of the page the form was on, when it is a second language
    // that is ready (a value for any other is ignored: the base language).
    let lang_field = fields
        .iter()
        .find(|(k, _)| k == "lang")
        .map(|(_, v)| v.trim().to_owned())
        .unwrap_or_default();
    let wanted: Option<Lang> = serde_json::from_value(serde_json::Value::String(lang_field)).ok();
    let (lang, shown, pl) = match wanted {
        Some(l) => match language::for_lang(&state, l, Some(&page.slug)).await {
            Some(pl) => {
                let shown = language::translated_page(&state, l, &page.slug)
                    .await
                    .unwrap_or_else(|| page.clone());
                (Some(l), shown, Some(pl))
            }
            None => (None, page.clone(), None),
        },
        None => (None, page.clone(), None),
    };

    let mark = action::mark_of_block(&shown, &block_id);
    match action::run(&state, &act, &client, &fields, lang, &mark).await {
        // POST/redirect/GET; a filled honeypot is answered the same way.
        Outcome::Pretend | Outcome::Created { .. } => sent(&state, &page.slug, &block_id, lang),
        Outcome::Fields { errors, values } => {
            let form = FormState {
                sent: false,
                block_id: Some(block_id.clone()),
                errors,
                values,
                ..Default::default()
            };
            render_form_page(&state, &shown, &form, pl.as_ref()).await
        }
        // A block's form is never limited as a buyer's send is.
        Outcome::Limited { .. } => closed(&state).await,
        // The database had no turn to give in time: the form again with what
        // was typed, a sentence for the whole form, and 503.
        Outcome::Busy { values } => {
            let form = FormState {
                sent: false,
                block_id: Some(block_id.clone()),
                errors: BTreeMap::from([(
                    crate::public::FORM_WIDE_ERROR.to_owned(),
                    crate::wording::t(lang.unwrap_or_default(), "err_busy").to_owned(),
                )]),
                values,
                ..Default::default()
            };
            let mut res = render_form_page(&state, &shown, &form, pl.as_ref()).await;
            *res.status_mut() = StatusCode::SERVICE_UNAVAILABLE;
            res.headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from_static("5"));
            res
        }
        Outcome::Answer(res) => res,
    }
}

/// What a notice page says: its code, title and sentence.
pub struct Notice {
    pub code: &'static str,
    pub title: &'static str,
    pub message: &'static str,
}

/// A form that is closed or does not exist, in the site's base language.
pub fn closed_notice(base: Lang) -> Notice {
    let (title, message) = if base == Lang::Pt {
        (
            "Este formulário não está disponível",
            "Este formulário foi fechado ou não existe.",
        )
    } else {
        ("این فرم در دسترس نیست", "این فرم بسته شده یا وجود ندارد.")
    };
    Notice {
        code: "intake.closed",
        title,
        message,
    }
}

/// Too many sends, in the site's base language.
pub fn too_many_notice(base: Lang) -> Notice {
    let (title, message) = if base == Lang::Pt {
        (
            "Demasiadas tentativas",
            "Demasiadas tentativas; volte a tentar dentro de alguns minutos.",
        )
    } else {
        (
            "تلاش‌ها زیاد بود",
            "تلاش‌ها زیاد بود؛ چند دقیقه بعد دوباره امتحان کنید.",
        )
    };
    Notice {
        code: "intake.rate_limited",
        title,
        message,
    }
}

/// `notice.html`: one notice on a page of its own.
pub fn notice_html(
    renderer: &Renderer,
    site: Value,
    theme: Value,
    said: Notice,
) -> Result<String, minijinja::Error> {
    let Notice {
        code,
        title,
        message,
    } = said;
    renderer.render(
        "notice.html",
        context! { site, theme, code, title, message },
    )
}

/// Back to the page (`/` for `home`), scrolled to the form's thank-you note.
/// `Page::check` keeps block ids to `[a-z0-9-]`, so the fragment needs no
/// encoding.
pub fn sent_address(slug: &str, block_id: &str, lang: Option<Lang>) -> String {
    let prefix = lang.map_or(String::new(), |l| format!("/{}", l.as_str()));
    let path = match (slug, prefix.as_str()) {
        ("home", "") => "/".to_owned(),
        ("home", p) => p.to_owned(),
        (slug, p) => format!("{p}/{slug}"),
    };
    format!("{path}?sent=1#{block_id}")
}
