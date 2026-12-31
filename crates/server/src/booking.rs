//! The `booking` block's public, no-JavaScript flow (appointments module).
//!
//! The block itself walks the visitor through service → provider → day →
//! time with plain GET forms (`?s=&p=&d=` on the page), reading
//! `appointment.find_slots`. Picking a time POSTs the name, mobile and
//! answers to `/b/{slug}/{block_id}/hold`; with the SMS code on, the visitor
//! types it on the code page, which POSTs `/b/{slug}/{block_id}/confirm`.
//! The done page is shareable by URL, so it shows no name or mobile.
//!
//! Like the lead form: honeypot, per-IP limit (its own `booking_limiter`), a capped
//! body, an anonymous visitor actor, and no logging of anything the visitor
//! typed (K6): only error codes are logged.
//!
//! The route, not the command, sends the code SMS (K5). Before a hold it
//! checks the per-phone limit (shared with end-user sign-in) and the
//! site-wide hourly cap, and counts them only once a code was made; if the
//! SMS fails the hold is released at once. Wrong codes are limited per
//! client address.

use crate::action::{self, field_message};
use crate::app::AppState;
use crate::booking_facts::BookingNames;
use crate::dates;
use crate::forms::BODY_LIMIT;
use crate::language;
use crate::limiter::{ClientKey, RateLimiter};
use crate::public::{FormState, base_ctx, load_page, server_error};
use crate::wording::t;
use axum::{
    Form, Router,
    extract::{DefaultBodyLimit, Path, RawPathParams, State},
    http::{HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use karb_core::text::Lang;
use karb_core::{
    auth::Actor,
    capability::CapabilityError,
    command::{CommandError, FieldErrors},
    ctx::Ctx,
    jalali::{day_label, latin_digits, persian_digits},
    portuguese,
    site::{Block, Page},
    types::phone::local_mobile,
};
use minijinja::{Value, context, value::Serde};
use serde_json::{Map, json};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::collections::HashMap;

/// The module a booking block needs.
pub const MODULE: &str = "appointments";

/// The permission the visitor actor carries.
pub(crate) const VISIT: &str = "appointment:visit";

/// The longest name accepted (the form's `maxlength`).
const MAX_NAME: usize = 80;

/// The longest idempotency key `appointment.hold` takes.
const MAX_KEY: usize = 100;

/// Booking statuses the done page shows a booking for; a second confirm
/// finding one of these goes there instead of an error.
const DONE: &[&str] = &["booked", "confirmed", "pending_approval"];

/// Limits on booking codes by SMS, beside the per-address
/// `booking_limiter` and the per-phone `end_users.codes_by_phone`.
pub struct BookingLimits {
    /// Codes sent to one client address per hour: 5, so one address cannot
    /// drain the site-wide cap with many numbers.
    pub codes_by_ip: RateLimiter,
    /// Codes sent by the whole site per hour (`[appointments]
    /// codes_per_hour`), one key.
    pub codes_site: RateLimiter,
    /// Wrong codes per client address: 20 per 15 minutes.
    pub wrong_by_ip: RateLimiter,
    /// Looks at a cancel link and cancels per client address: 20 per 10
    /// minutes. One cancel is two, many phones share one address, and the
    /// link's own token keeps it from being guessed.
    pub cancels_by_ip: RateLimiter,
}

impl BookingLimits {
    pub fn new(codes_per_hour: u32) -> BookingLimits {
        BookingLimits {
            codes_by_ip: RateLimiter::new(5, Duration::hours(1), 10_000),
            codes_site: RateLimiter::new(codes_per_hour as usize, Duration::hours(1), 1),
            wrong_by_ip: RateLimiter::new(20, Duration::minutes(15), 10_000),
            cancels_by_ip: RateLimiter::new(20, Duration::minutes(10), 10_000),
        }
    }
}

pub fn routes() -> Router<AppState> {
    let base = Router::new()
        .route(
            "/b/{slug}/{block_id}/hold",
            post(hold).layer(DefaultBodyLimit::max(BODY_LIMIT)),
        )
        .route(
            "/b/{slug}/{block_id}/confirm",
            post(confirm).layer(DefaultBodyLimit::max(BODY_LIMIT)),
        )
        .route("/b/{slug}/{block_id}/code/{booking}", get(code_page))
        .route("/b/{slug}/{block_id}/done/{booking}", get(done_page))
        .route("/b/{slug}/{block_id}/ticket/{booking}", get(ticket_page))
        .route(
            "/b/cancel/{token}",
            get(cancel_page)
                .post(cancel_post)
                .layer(DefaultBodyLimit::max(BODY_LIMIT)),
        )
        .route_layer(middleware::from_fn(base_scope));
    // The same flow under `/{lang}` for a second language (ADR 0028, slice 4).
    let lang = Router::new()
        .route(
            "/{lang}/b/{slug}/{block_id}/hold",
            post(hold).layer(DefaultBodyLimit::max(BODY_LIMIT)),
        )
        .route(
            "/{lang}/b/{slug}/{block_id}/confirm",
            post(confirm).layer(DefaultBodyLimit::max(BODY_LIMIT)),
        )
        .route("/{lang}/b/{slug}/{block_id}/code/{booking}", get(code_page))
        .route("/{lang}/b/{slug}/{block_id}/done/{booking}", get(done_page))
        .route(
            "/{lang}/b/{slug}/{block_id}/ticket/{booking}",
            get(ticket_page),
        )
        .route(
            "/{lang}/b/cancel/{token}",
            get(cancel_page)
                .post(cancel_post)
                .layer(DefaultBodyLimit::max(BODY_LIMIT)),
        )
        .route_layer(middleware::from_fn(lang_scope));
    base.merge(lang)
}

tokio::task_local! {
    /// The language of the booking request being served, and whether it is a
    /// second language of the site (Persian and the base language when unset).
    static LANG: Cell<(Lang, bool)>;
}

fn cur() -> Lang {
    LANG.try_with(|l| l.get().0).unwrap_or(Lang::Fa)
}

/// The request's language when it is a second language of the site.
fn second() -> Option<Lang> {
    LANG.try_with(|l| l.get().1.then_some(l.get().0))
        .ok()
        .flatten()
}

/// `""` for the base language, else `/en`: what the flow's own addresses start with.
fn lp() -> String {
    second().map_or(String::new(), |l| format!("/{}", l.as_str()))
}

fn w(key: &str) -> &'static str {
    t(cur(), key)
}

/// Runs `f` as a request in `lang` (the booking block is rendered inside a
/// page); `second` says the page is in a second language of the site.
pub(crate) async fn with_lang<F: std::future::Future>(lang: Lang, second: bool, f: F) -> F::Output {
    LANG.scope(Cell::new((lang, second)), f).await
}

/// Puts a `/{lang}/b/...` request in its language; a code that is no second
/// language is a 404 (the language's readiness is checked by [`lang_gate`]).
async fn lang_scope(params: RawPathParams, req: axum::extract::Request, next: Next) -> Response {
    let code = params
        .iter()
        .find(|(k, _)| *k == "lang")
        .map(|(_, v)| v.to_owned())
        .unwrap_or_default();
    match language::parse(&code) {
        Some(l) => LANG.scope(Cell::new((l, true)), next.run(req)).await,
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// Holds the language of a request at the flow's own `/b/...` addresses, which
/// [`lang_gate`] sets once it has the site to ask.
async fn base_scope(req: axum::extract::Request, next: Next) -> Response {
    LANG.scope(Cell::new((Lang::Fa, false)), next.run(req))
        .await
}

/// `Some(answer)` when the request is in a second language that is not ready.
async fn lang_gate(state: &AppState) -> Option<Response> {
    // The flow's own addresses answer in the site's base language.
    if second().is_none() {
        let base = state.live.base();
        let _ = LANG.try_with(|l| l.set((base, false)));
    }
    let lang = second()?;
    match language::for_lang_of(state, lang, language::Subject::Page(None)).await {
        Some(_) => None,
        None => Some(closed(state).await),
    }
}

/// The visitor's choices so far: `?s=` service, `?p=` provider or `any`,
/// `?d=` day (`YYYY-MM-DD`), `?w=` the 14-day page of days. Only ever
/// passed back to `find_slots` and into links; nothing trusts them.
#[derive(Debug, Default, Clone)]
pub struct BookingQuery {
    pub s: Option<String>,
    pub p: Option<String>,
    pub d: Option<String>,
    pub w: Option<u32>,
}

/// The furthest page of days a link may ask for (the module clamps it to
/// the horizon anyway).
const MAX_PAGE: u32 = 30;

fn non_empty(v: Option<&str>) -> Option<String> {
    v.map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 100)
        .map(str::to_owned)
}

impl BookingQuery {
    pub fn new(s: Option<&str>, p: Option<&str>, d: Option<&str>) -> BookingQuery {
        BookingQuery {
            s: non_empty(s),
            p: non_empty(p),
            d: non_empty(d).filter(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok()),
            w: None,
        }
    }

    /// With `?w=`, the page of days; anything but a small number is dropped.
    pub fn with_page(mut self, w: Option<&str>) -> BookingQuery {
        self.w = w
            .and_then(|w| w.trim().parse::<u32>().ok())
            .filter(|w| *w <= MAX_PAGE);
        self
    }

    /// The choices a block acts on: a fixed service replaces `s`, and each
    /// step needs the one before it.
    fn for_block(&self, block: &Block) -> BookingQuery {
        let s = fixed_service(block).or_else(|| self.s.clone());
        let p = s.as_ref().and(self.p.clone());
        let d = p.as_ref().and(self.d.clone());
        let w = p.as_ref().and(self.w);
        BookingQuery { s, p, d, w }
    }

    /// `?s=…&p=…&d=…` for a link back to the page (empty when nothing is chosen).
    fn query_string(&self) -> String {
        let mut q = url::form_urlencoded::Serializer::new(String::new());
        for (k, v) in [("s", &self.s), ("p", &self.p), ("d", &self.d)] {
            if let Some(v) = v {
                q.append_pair(k, v);
            }
        }
        if let Some(w) = self.w.filter(|w| *w > 0) {
            q.append_pair("w", &w.to_string());
        }
        let q = q.finish();
        if q.is_empty() { q } else { format!("?{q}") }
    }
}

fn fixed_service(block: &Block) -> Option<String> {
    non_empty(block.props["service"].as_str())
}

/// A URL for an attribute: HTML-escaped here and marked safe, so the
/// template does not also escape its slashes (`&#x2f;`).
fn href(url: String) -> Value {
    let mut out = String::with_capacity(url.len());
    for c in url.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    Value::from_safe_string(out)
}

/// The page's own path: `/` for `home`.
fn page_path(slug: &str) -> String {
    let l = lp();
    match (slug, l.is_empty()) {
        ("home", true) => "/".to_owned(),
        ("home", false) => l,
        (slug, _) => format!("{l}/{slug}"),
    }
}

fn visitor(state: &AppState) -> Ctx {
    Ctx {
        lang: second(),
        actor: Actor::visitor(vec![VISIT.to_owned()]),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    }
}

/// The root error code of a refused command (`""` when there is none).
fn root_code(e: &FieldErrors) -> &str {
    e.codes.get("").map(String::as_str).unwrap_or("")
}

async fn find_slots(state: &AppState, q: &BookingQuery) -> Result<serde_json::Value, CommandError> {
    let mut input = Map::new();
    for (k, v) in [("service", &q.s), ("provider", &q.p), ("day", &q.d)] {
        if let Some(v) = v {
            input.insert(k.to_owned(), json!(v));
        }
    }
    if let Some(w) = q.w {
        input.insert("page".to_owned(), json!(w));
    }
    state
        .commands
        .run(
            &visitor(state),
            "appointment.find_slots",
            serde_json::Value::Object(input),
        )
        .await
}

/// What `blocks/booking.html` renders for one booking block: the module's
/// answer for the visitor's choices plus the labels of what was chosen.
/// `closed` when the module is off or the read fails.
pub(crate) async fn block_view(
    state: &AppState,
    page: &Page,
    block: &Block,
    query: &BookingQuery,
) -> Value {
    let closed = context! { closed => true };
    if !state.modules.is_enabled(MODULE) {
        return closed;
    }
    if crate::readiness::missing(state, MODULE).await.is_some() {
        return context! { closed => true, not_open => true };
    }
    let q = query.for_block(block);
    let out = match find_slots(state, &q).await {
        Ok(v) => v,
        Err(e) => {
            let code = match &e {
                CommandError::Invalid(f) => root_code(f).to_owned(),
                // The variant only: a message may quote the visitor's query.
                CommandError::Forbidden { .. } => "forbidden".to_owned(),
                CommandError::NotFound(_) | CommandError::EntityNotFound => "not_found".to_owned(),
                CommandError::ModuleDisabled | CommandError::ModuleUnknown => "module".to_owned(),
                _ => "other".to_owned(),
            };
            tracing::warn!(page = %page.slug, block = %block.id, code = %code, "booking block read failed");
            return closed;
        }
    };
    let find = |list: &str, id: &Option<String>, key: &str| {
        let id = id.as_deref()?;
        out[list]
            .as_array()?
            .iter()
            .find(|x| x[key].as_str() == Some(id))
            .cloned()
    };
    // Without an SMS provider a service that needs the code cannot be
    // booked online: it is not offered, and a chosen one shows the closed
    // note instead of a form that fails at the end.
    let sms_ready = state.end_users.sms.configured();
    let needs_sms = |s: &serde_json::Value| s["sms_code"].as_bool().unwrap_or(true);
    let all_services = out["services"].as_array().cloned().unwrap_or_default();
    let services: Vec<serde_json::Value> = all_services
        .iter()
        .filter(|s| sms_ready || !needs_sms(s))
        .cloned()
        .collect();
    let service = find("services", &q.s, "id");
    let no_sms = !sms_ready
        && match &service {
            Some(s) => needs_sms(s),
            None => q.s.is_none() && services.is_empty() && !all_services.is_empty(),
        };
    let provider_name = match q.p.as_deref() {
        Some("any") => Some(w("bk_any").to_owned()),
        _ => find("providers", &q.p, "id").and_then(|p| p["name"].as_str().map(str::to_owned)),
    };
    let day = find("days", &q.d, "date");
    // The module's day names are Jalali and its times use Persian digits:
    // a second language shows plain dates and Latin digits.
    let (days, slots) = if cur() == Lang::Fa {
        (out["days"].clone(), out["slots"].clone())
    } else {
        let mut days = out["days"].clone();
        for d in days.as_array_mut().into_iter().flatten() {
            if let Some(date) = d["date"].as_str().map(str::to_owned) {
                d["label"] = plain_day(&date).into();
            }
        }
        let mut slots = out["slots"].clone();
        for sl in slots.as_array_mut().into_iter().flatten() {
            if let Some(l) = sl["label"].as_str() {
                sl["label"] = plain_time(latin_digits(l)).into();
            }
        }
        (days, slots)
    };
    let day = day.map(|mut d| {
        if cur() != Lang::Fa
            && let Some(date) = d["date"].as_str().map(str::to_owned)
        {
            d["label"] = plain_day(&date).into();
        }
        d
    });
    let zone = match &q.s {
        Some(id) if cur() == Lang::Pt => match service_zone(state, id).await {
            Ok(z) => z,
            Err(e) => {
                tracing::warn!(page = %page.slug, block = %block.id, error = %e, "booking place lookup failed");
                return closed;
            }
        },
        _ => None,
    };
    let path = page_path(&page.slug);
    let back = |q: BookingQuery| href(format!("{path}{}#{}", q.query_string(), block.id));
    context! {
        closed => false,
        fixed => fixed_service(block).is_some(),
        s => &q.s,
        p => &q.p,
        d => &q.d,
        no_sms,
        services => Value::from(Serde(&services)),
        providers => Value::from(Serde(&out["providers"])),
        any_provider => out["any_provider"].as_bool().unwrap_or(false),
        provider_question => out["provider_question"].as_str().filter(|q| !q.is_empty()).unwrap_or(w("bk_who")),
        days => Value::from(Serde(&days)),
        slots => Value::from(Serde(&slots)),
        zone,
        empty_note => out["empty_note"].as_bool().unwrap_or(true),
        service => Value::from(Serde(&service)),
        provider_name => provider_name,
        day_label => day.as_ref().and_then(|d| d["label"].as_str().map(str::to_owned)),
        path => href(path.clone()),
        change_service => back(BookingQuery::default()),
        change_provider => back(BookingQuery { s: q.s.clone(), ..Default::default() }),
        change_day => back(BookingQuery { s: q.s.clone(), p: q.p.clone(), d: None, w: q.w }),
        earlier => out["more_before"].as_bool().unwrap_or(false).then(|| {
            let page = out["page"].as_u64().unwrap_or(0) as u32;
            back(BookingQuery { s: q.s.clone(), p: q.p.clone(), d: None, w: Some(page.saturating_sub(1)) })
        }),
        later => out["more_after"].as_bool().unwrap_or(false).then(|| {
            let page = out["page"].as_u64().unwrap_or(0) as u32;
            back(BookingQuery { s: q.s.clone(), p: q.p.clone(), d: None, w: Some(page + 1) })
        }),
        action => href(format!("{}/b/{}/{}/hold", lp(), page.slug, block.id)),
        // A fresh key per render: a double submit of this form returns the
        // same booking instead of a second one.
        key => state.ids.new_id(),
    }
}

/// The published page and its booking block, if both exist and a module
/// has registered the words of its pages: a build without booking has none.
async fn booking_block(
    state: &AppState,
    slug: &str,
    block_id: &str,
) -> Result<Option<(Page, Block)>, Response> {
    let page = match load_page(state, slug).await {
        Ok(Some(p)) if w("bk_unknown_t") != "??" => p,
        Ok(_) => return Ok(None),
        Err(e) => return Err(server_error(state, "booking page lookup", &e)),
    };
    // A booking inside a piece is found at its expanded id (stage 5c).
    let block = karb_core::site::expand::expanded(&page)
        .doc
        .blocks()
        .find(|b| b.id == block_id && b.type_ == "booking")
        .cloned();
    Ok(block.map(|b| (page, b)))
}

async fn page_ctx(state: &AppState, status: StatusCode, template: &str, extra: Value) -> Response {
    let (site, theme) = match second() {
        None => base_ctx(state).await,
        Some(l) => match language::for_lang_of(state, l, language::Subject::Page(None)).await {
            Some(pl) => crate::public::base_ctx_in(state, None, None, &pl).await,
            None => base_ctx(state).await,
        },
    };
    match state
        .renderer
        .render(template, context! { site, theme, ..extra })
    {
        Ok(html) => (status, Html(html)).into_response(),
        Err(e) => server_error(state, template, &e),
    }
}

async fn notice(
    state: &AppState,
    status: StatusCode,
    code: &str,
    title: &str,
    message: &str,
) -> Response {
    page_ctx(
        state,
        status,
        "notice.html",
        context! { code, title, message },
    )
    .await
}

async fn closed(state: &AppState) -> Response {
    notice(
        state,
        StatusCode::NOT_FOUND,
        "booking.closed",
        w("bk_closed_t"),
        w("bk_closed_m"),
    )
    .await
}

async fn not_found(state: &AppState) -> Response {
    notice(
        state,
        StatusCode::NOT_FOUND,
        "booking.unknown",
        w("bk_unknown_t"),
        w("bk_unknown_m"),
    )
    .await
}

/// The site's name in the request's language (the base name when it has none).
async fn site_name(state: &AppState) -> String {
    let base = state.live.site().name.clone();
    match second() {
        None => base,
        Some(l) => language::for_lang_of(state, l, language::Subject::Page(None))
            .await
            .and_then(|pl| pl.site.map(|s| s.name))
            .unwrap_or(base),
    }
}

/// The code SMS text (spec §5.5); never logged.
fn code_text(site: &str, code: &str) -> String {
    w("bk_sms").replace("{site}", site).replace("{code}", code)
}

/// A 429 from a code limit, with the wait it gives.
async fn limited(
    state: &AppState,
    wait: Duration,
    code: &str,
    title: &str,
    message: &str,
) -> Response {
    let mut res = notice(state, StatusCode::TOO_MANY_REQUESTS, code, title, message).await;
    let secs = wait.num_seconds().max(1).to_string();
    if let Ok(v) = HeaderValue::try_from(secs) {
        res.headers_mut().insert(header::RETRY_AFTER, v);
    }
    res
}

/// Runs `appointment.release_hold` as the system: the code never went out.
async fn release_hold(state: &AppState, booking: &str) {
    let ctx = Ctx {
        lang: None,
        actor: Actor::job(&["appointment:system"]),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    if let Err(e) = state
        .commands
        .run(
            &ctx,
            "appointment.release_hold",
            json!({ "booking": booking }),
        )
        .await
    {
        // The hold still lapses by itself after `hold_min`.
        let code = match e {
            CommandError::EntityNotFound => "not_found",
            CommandError::Forbidden { .. } => "forbidden",
            _ => "other",
        };
        tracing::warn!(code = %code, "releasing an unsent booking hold failed");
    }
}

async fn rate_limited(state: &AppState) -> Response {
    let mut res = notice(
        state,
        StatusCode::TOO_MANY_REQUESTS,
        "intake.rate_limited",
        w("bk_many_t"),
        w("bk_many_m"),
    )
    .await;
    res.headers_mut()
        .insert(header::RETRY_AFTER, HeaderValue::from_static("600"));
    res
}

fn see_other(state: &AppState, to: String) -> Response {
    match HeaderValue::try_from(to) {
        Ok(to) => (StatusCode::SEE_OTHER, [(header::LOCATION, to)]).into_response(),
        Err(e) => server_error(state, "booking redirect", &e),
    }
}

fn done_url(slug: &str, block_id: &str, booking: &str) -> String {
    format!("{}/b/{slug}/{block_id}/done/{booking}", lp())
}

fn code_url(slug: &str, block_id: &str, booking: &str) -> String {
    format!("{}/b/{slug}/{block_id}/code/{booking}", lp())
}

/// «این زمان همین حالا گرفته شد», with a link back keeping the choices.
async fn taken(state: &AppState, page: &Page, block: &Block, q: &BookingQuery) -> Response {
    let back = format!(
        "{}{}#{}",
        page_path(&page.slug),
        q.for_block(block).query_string(),
        block.id
    );
    page_ctx(
        state,
        StatusCode::CONFLICT,
        "booking/taken.html",
        context! { back => href(back) },
    )
    .await
}

async fn expired(state: &AppState, page: &Page, block: &Block, q: &BookingQuery) -> Response {
    let back = format!(
        "{}{}#{}",
        page_path(&page.slug),
        q.for_block(block).query_string(),
        block.id
    );
    page_ctx(
        state,
        StatusCode::GONE,
        "booking/expired.html",
        context! { back => href(back) },
    )
    .await
}

/// First value of a form field, trimmed.
fn first(fields: &[(String, String)], name: &str) -> String {
    fields
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.trim().to_owned())
        .unwrap_or_default()
}

/// `{key, label, required}` of the chosen service's questions, as the
/// visitor-facing read lists them.
async fn questions(state: &AppState, service: Option<&str>) -> Vec<serde_json::Value> {
    let Some(service) = service else {
        return Vec::new();
    };
    let q = BookingQuery {
        s: Some(service.to_owned()),
        ..Default::default()
    };
    let Ok(out) = find_slots(state, &q).await else {
        return Vec::new();
    };
    out["services"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|s| s["id"].as_str() == Some(service))
        .and_then(|s| s["questions"].as_array().cloned())
        .unwrap_or_default()
}

/// Hold's field errors as `{form field: message}`: `/data/name`,
/// `/data/mobile` and `/data/answers/<key>` (shown on `q_<i>`), worded by
/// the one table.
fn field_errors(e: &FieldErrors, keys: &[String]) -> BTreeMap<String, String> {
    action::field_errors(e, cur(), |rest| match rest.split_once('/') {
        Some(("answers", key)) => Some(format!("q_{}", keys.iter().position(|k| k == key)?)),
        None if rest == "name" || rest == "mobile" => Some(rest.to_owned()),
        _ => None,
    })
}

pub async fn hold(
    State(state): State<AppState>,
    Path(p): Path<HashMap<String, String>>,
    ClientKey(client): ClientKey,
    Form(fields): Form<Vec<(String, String)>>,
) -> Response {
    let (slug, block_id) = (p["slug"].clone(), p["block_id"].clone());
    if let Some(res) = lang_gate(&state).await {
        return res;
    }
    // 0. The published page, its booking block and the module.
    let (page, block) = match booking_block(&state, &slug, &block_id).await {
        Ok(Some(found)) => found,
        Ok(None) => return closed(&state).await,
        Err(res) => return res,
    };
    if !state.modules.is_enabled(MODULE) {
        return closed(&state).await;
    }
    let path = page_path(&page.slug);

    // 1. Honeypot (any non-empty `website`): pretend it worked.
    if fields
        .iter()
        .any(|(k, v)| k == "website" && !v.trim().is_empty())
    {
        return see_other(&state, format!("{path}#{block_id}"));
    }

    // 2. Per-address limit; every submission past the honeypot counts.
    if !state.booking_limiter.allow(&client, state.clock.now()) {
        return rate_limited(&state).await;
    }

    // Only these fields are read; anything else (e.g. `cancel_base`) is
    // ignored. `s`/`p`/`d` only rebuild the page and its links. The service
    // is the one the slot token names (its questions are asked and its
    // page is re-rendered), not the form's `s`, which a stale or tampered
    // form may get wrong.
    let token = first(&fields, "token");
    let token_service = karb_modules::booking_token_service(&token);
    let s_field = first(&fields, "s");
    let query = BookingQuery::new(
        Some(token_service.as_deref().unwrap_or(&s_field)),
        Some(&first(&fields, "p")),
        Some(&first(&fields, "d")),
    )
    .for_block(&block);
    let qs = questions(&state, token_service.as_deref()).await;
    let keys: Vec<String> = qs
        .iter()
        .map(|q| q["key"].as_str().unwrap_or_default().to_owned())
        .collect();
    let mut values = BTreeMap::new();
    let mut answers = Map::new();
    for name in ["name", "mobile"] {
        values.insert(name.to_owned(), first(&fields, name));
    }
    for (i, key) in keys.iter().enumerate() {
        let v = first(&fields, &format!("q_{i}"));
        values.insert(format!("q_{i}"), v.clone());
        answers.insert(key.clone(), json!(v));
    }
    let rerender = |errors: BTreeMap<String, String>| FormState {
        sent: false,
        block_id: Some(block_id.clone()),
        errors,
        values: values.clone(),
        booking: query.clone(),
    };
    let name = &values["name"];
    if name.is_empty() || name.chars().count() > MAX_NAME {
        let code = if name.is_empty() {
            "required"
        } else {
            "maxLength"
        };
        let errors = BTreeMap::from([("name".to_owned(), field_message(cur(), code).to_owned())]);
        return crate::forms::render_in_lang(&state, &page, &rerender(errors), second()).await;
    }
    let key = Some(first(&fields, "k")).filter(|k| !k.is_empty() && k.len() <= MAX_KEY);

    // 2b. Code limits, before anything is written: one code is reserved
    // atomically on the client address, then on the phone (shared with
    // sign-in, normalized as hold does), then on the site-wide hourly cap,
    // so concurrent holds cannot overshoot any of them; a later refusal
    // refunds the earlier reservations. A reservation the hold does not use (no code, a
    // replay, an error) is refunded. An invalid number reserves nothing and
    // hold reports the field error.
    let now = state.clock.now();
    let phone = local_mobile(&latin_digits(&values["mobile"]), state.config.country);
    if let Some(phone) = &phone {
        let by_ip = &state.booking_limits.codes_by_ip;
        let by_phone = &state.end_users.codes_by_phone;
        let site = &state.booking_limits.codes_site;
        let refused = if !by_ip.allow(&client, now) {
            Some(by_ip.retry_after(&client, now))
        } else if !by_phone.allow(phone, now) {
            by_ip.refund(&client);
            Some(by_phone.retry_after(phone, now))
        } else if !site.allow("site", now) {
            by_phone.refund(phone);
            by_ip.refund(&client);
            Some(site.retry_after("site", now))
        } else {
            None
        };
        if let Some(wait) = refused {
            let wait = wait.unwrap_or_else(|| Duration::hours(1));
            tracing::warn!(code = "booking.codes_limited", "booking hold refused");
            return limited(
                &state,
                wait,
                "booking.codes_limited",
                w("bk_smsmany_t"),
                w("bk_smsmany_m"),
            )
            .await;
        }
    }

    // 3. Hold, as an anonymous visitor. The cancel link's origin is ours,
    // never the form's.
    let input = json!({
        "token": token,
        "name": name,
        "mobile": values["mobile"],
        "answers": answers,
        "idempotency_key": key,
        "cancel_base": state.config.base_url.as_str(),
    });
    // Where this visitor came from: it stands on the booking's first log line.
    let came = fields
        .iter()
        .find(|(k, _)| k == karb_visits::carried::FIELD);
    let ctx = Ctx {
        cause: Some(karb_core::came_from::cause(came.map(|(_, v)| v.as_str()))),
        ..visitor(&state)
    };
    let result = state.commands.run(&ctx, "appointment.hold", input).await;
    let code_made = matches!(&result, Ok(out) if out["code"].as_str().is_some());
    if !code_made && let Some(phone) = &phone {
        state.booking_limits.codes_by_ip.refund(&client);
        state.end_users.codes_by_phone.refund(phone);
        state.booking_limits.codes_site.refund("site");
    }
    let out = match result {
        Ok(out) => out,
        Err(CommandError::Invalid(e)) => {
            return match root_code(&e) {
                "slot.taken" | "slot.invalid" => taken(&state, &page, &block, &query).await,
                "limit.mobile" => {
                    notice(
                        &state,
                        StatusCode::CONFLICT,
                        "limit.mobile",
                        w("bk_cap_t"),
                        w("bk_cap_m"),
                    )
                    .await
                }
                "" => {
                    let errors = field_errors(&e, &keys);
                    if errors.is_empty() {
                        // Codes only: messages may quote what the visitor typed.
                        // A stale or tampered form: the time cannot be booked
                        // as sent, never a 500.
                        tracing::warn!(codes = ?e.codes, "booking hold rejected");
                        return taken(&state, &page, &block, &query).await;
                    }
                    crate::forms::render_in_lang(&state, &page, &rerender(errors), second()).await
                }
                code => {
                    tracing::warn!(code = %code, "booking hold refused");
                    closed(&state).await
                }
            };
        }
        // No turn at the database in time: nothing was held; the form again
        // with what was typed, one sentence, 503.
        Err(CommandError::Busy) => {
            let errors = BTreeMap::from([(
                crate::public::FORM_WIDE_ERROR.to_owned(),
                w("err_busy").to_owned(),
            )]);
            let mut res =
                crate::forms::render_in_lang(&state, &page, &rerender(errors), second()).await;
            *res.status_mut() = StatusCode::SERVICE_UNAVAILABLE;
            res.headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from_static("5"));
            return res;
        }
        Err(
            CommandError::Forbidden { .. }
            | CommandError::NotFound(_)
            | CommandError::ModuleDisabled
            | CommandError::ModuleUnknown,
        ) => return closed(&state).await,
        Err(e) => return server_error(&state, "booking hold", &e),
    };

    // 4. POST/redirect/GET.
    let booking = out["booking"].as_str().unwrap_or_default();
    if let Some(code) = out["code"].as_str() {
        // A fresh code (an idempotent replay returns none, so a code is
        // never sent twice), already counted by the reservation above; a
        // failed send keeps it counted.
        let Some(phone) = phone else {
            release_hold(&state, booking).await;
            return closed(&state).await;
        };
        let text = code_text(&site_name(&state).await, code);
        if let Err(e) = state.end_users.sms.send_code(&phone, code, &text).await {
            // Never the number, the code or the text in the log.
            let kind = match e {
                CapabilityError::InvalidRecipient => "invalid_recipient",
                CapabilityError::Unavailable(_) => "unavailable",
                CapabilityError::Unknown(_) => "no_answer",
                CapabilityError::Quota => "quota",
                CapabilityError::Auth => "auth",
                CapabilityError::Other(_) => "other",
            };
            tracing::warn!(error = kind, "booking code sms failed");
            release_hold(&state, booking).await;
            return notice(
                &state,
                StatusCode::SERVICE_UNAVAILABLE,
                "booking.sms_failed",
                w("bk_smsfail_t"),
                w("bk_smsfail_m"),
            )
            .await;
        }
        return see_other(&state, code_url(&slug, &block_id, booking));
    }
    match out["status"].as_str() {
        Some("held") => see_other(&state, code_url(&slug, &block_id, booking)),
        Some("expired") => expired(&state, &page, &block, &query).await,
        _ => see_other(&state, done_url(&slug, &block_id, booking)),
    }
}

/// The choices behind a booking, for a link back to its day: service,
/// provider (the one assigned; "any" is not recorded) and local day.
fn choices_of(row: &serde_json::Value) -> BookingQuery {
    BookingQuery::new(
        row["service"].as_str(),
        row["provider"].as_str(),
        row["local_date"].as_str(),
    )
}

/// One booking row's data, if it exists.
async fn booking_row(state: &AppState, id: &str) -> Option<serde_json::Value> {
    match crate::booking_facts::booking_data((&state.modules, &state.pool), id).await {
        Ok(r) => r,
        Err(e) => {
            tracing::warn!(error = %e, "booking lookup failed");
            None
        }
    }
}

/// What a booking is for, in words: service name, Jalali day and local
/// time. Never the name or mobile.
struct Summary {
    service: Option<String>,
    day: Option<String>,
    time: Option<String>,
}

/// A `YYYY-MM-DD` day as a page that is not Persian shows it: in words on a
/// Portuguese one, unchanged elsewhere.
fn plain_day(date: &str) -> String {
    match NaiveDate::parse_from_str(date, "%Y-%m-%d") {
        Ok(d) if cur() == Lang::Pt => portuguese::weekday_day(d),
        _ => date.to_owned(),
    }
}

/// An `HH:MM` time as a page that is not Persian shows it: `14h30` on a
/// Portuguese one.
fn plain_time(hm: String) -> String {
    match cur() {
        Lang::Pt => portuguese::time(&hm),
        _ => hm,
    }
}

/// The names a booking's pages show, read once from the booking module; a
/// failed read is the server-error page, never a blank field.
async fn names(state: &AppState, row: &serde_json::Value) -> Result<BookingNames, Response> {
    let s = |k: &str| row[k].as_str().unwrap_or_default();
    crate::booking_facts::booking_names(
        (&state.modules, &state.pool),
        s("service"),
        Some(s("location")),
        s("provider"),
    )
    .await
    .map_err(|e| server_error(state, "booking names lookup", &e))
}

fn summary(state: &AppState, row: &serde_json::Value, names: &BookingNames) -> Summary {
    let s = |k: &str| row[k].as_str().unwrap_or_default();
    let service = names.service.clone();
    let tz: chrono_tz::Tz = names
        .timezone
        .as_deref()
        .and_then(|t| t.parse().ok())
        .unwrap_or_else(|| state.config.tz());
    let fa = cur() == Lang::Fa;
    let pt = cur() == Lang::Pt;
    let day = NaiveDate::parse_from_str(s("local_date"), "%Y-%m-%d")
        .ok()
        .map(|d| {
            if fa {
                day_label(d)
            } else if pt {
                format!("{} de {}", portuguese::weekday_day(d), d.year())
            } else {
                d.format("%Y-%m-%d").to_string()
            }
        });
    let time = DateTime::parse_from_rfc3339(s("start_at")).ok().map(|t| {
        let hm = t.with_timezone(&tz).format("%H:%M").to_string();
        if fa {
            persian_digits(&hm)
        } else {
            match dates::zone(tz.name()) {
                Some(zone) if pt => format!("{}, {zone}", plain_time(hm)),
                _ => plain_time(hm),
            }
        }
    });
    Summary { service, day, time }
}

/// The code page, showing the held service, day and time.
async fn render_code(
    state: &AppState,
    status: StatusCode,
    slug: &str,
    block_id: &str,
    booking: &str,
    error: Option<String>,
) -> Response {
    let held = match booking_row(state, booking).await {
        Some(row) => match names(state, &row).await {
            Ok(n) => summary(state, &row, &n),
            Err(res) => return res,
        },
        None => Summary {
            service: None,
            day: None,
            time: None,
        },
    };
    page_ctx(
        state,
        status,
        "booking/code.html",
        context! {
            action => href(format!("{}/b/{slug}/{block_id}/confirm", lp())),
            booking,
            error,
            service => held.service,
            day => held.day,
            time => held.time,
        },
    )
    .await
}

pub async fn code_page(
    State(state): State<AppState>,
    Path(p): Path<HashMap<String, String>>,
) -> Response {
    let (slug, block_id, booking) = (
        p["slug"].clone(),
        p["block_id"].clone(),
        p["booking"].clone(),
    );
    if let Some(res) = lang_gate(&state).await {
        return res;
    }
    let (page, block) = match booking_block(&state, &slug, &block_id).await {
        Ok(Some(found)) if state.modules.is_enabled(MODULE) => found,
        Ok(_) => return closed(&state).await,
        Err(res) => return res,
    };
    let Some(row) = booking_row(&state, &booking).await else {
        return not_found(&state).await;
    };
    match row["status"].as_str() {
        Some("held") => {
            let lapsed = row["hold_expires_at"]
                .as_str()
                .and_then(|t| DateTime::parse_from_rfc3339(t).ok())
                .is_none_or(|t| t.with_timezone(&Utc) <= state.clock.now());
            if lapsed {
                return expired(&state, &page, &block, &choices_of(&row)).await;
            }
            render_code(&state, StatusCode::OK, &slug, &block_id, &booking, None).await
        }
        Some(s) if DONE.contains(&s) => see_other(&state, done_url(&slug, &block_id, &booking)),
        _ => expired(&state, &page, &block, &choices_of(&row)).await,
    }
}

pub async fn confirm(
    State(state): State<AppState>,
    Path(p): Path<HashMap<String, String>>,
    ClientKey(client): ClientKey,
    Form(fields): Form<Vec<(String, String)>>,
) -> Response {
    let (slug, block_id) = (p["slug"].clone(), p["block_id"].clone());
    if let Some(res) = lang_gate(&state).await {
        return res;
    }
    let (page, block) = match booking_block(&state, &slug, &block_id).await {
        Ok(Some(found)) => found,
        Ok(None) => return closed(&state).await,
        Err(res) => return res,
    };
    if !state.modules.is_enabled(MODULE) {
        return closed(&state).await;
    }
    let now = state.clock.now();
    if !state.booking_limiter.allow(&client, now) {
        return rate_limited(&state).await;
    }
    // Too many wrong codes from this address: refused before confirm runs.
    if let Some(wait) = state.booking_limits.wrong_by_ip.retry_after(&client, now) {
        tracing::warn!(code = "booking.wrong_limited", "booking confirm refused");
        return limited(
            &state,
            wait,
            "booking.wrong_limited",
            w("bk_many_t"),
            w("bk_wrongmany_m"),
        )
        .await;
    }
    let booking = first(&fields, "booking");
    let input = json!({
        "booking": booking,
        "code": first(&fields, "code"),
        "cancel_base": state.config.base_url.as_str(),
    });
    match state
        .commands
        .run(&visitor(&state), "appointment.confirm", input)
        .await
    {
        Ok(_) => see_other(&state, done_url(&slug, &block_id, &booking)),
        Err(CommandError::Invalid(e)) => match root_code(&e) {
            "hold.unknown" => {
                // A double submit: the first one already booked it.
                let status = booking_row(&state, &booking)
                    .await
                    .and_then(|r| r["status"].as_str().map(str::to_owned));
                if status.as_deref().is_some_and(|s| DONE.contains(&s)) {
                    see_other(&state, done_url(&slug, &block_id, &booking))
                } else {
                    not_found(&state).await
                }
            }
            code @ ("hold.expired" | "code.burnt") => {
                if code == "code.burnt" {
                    // The last wrong code counts too.
                    state.booking_limits.wrong_by_ip.record(&client, now);
                }
                let q = booking_row(&state, &booking)
                    .await
                    .map(|r| choices_of(&r))
                    .unwrap_or_default();
                expired(&state, &page, &block, &q).await
            }
            "code.wrong" => {
                state.booking_limits.wrong_by_ip.record(&client, now);
                // The message is ours (`left=<n>`), not the visitor's.
                let left = e
                    .messages
                    .get("")
                    .and_then(|m| m.strip_prefix("left="))
                    .and_then(|n| n.parse::<u32>().ok())
                    .unwrap_or(0);
                let n = if cur() == Lang::Fa {
                    persian_digits(&left.to_string())
                } else {
                    left.to_string()
                };
                let error = w("bk_wrongcode").replace("{n}", &n);
                render_code(
                    &state,
                    StatusCode::OK,
                    &slug,
                    &block_id,
                    &booking,
                    Some(error),
                )
                .await
            }
            code => {
                tracing::warn!(code = %code, "booking confirm refused");
                closed(&state).await
            }
        },
        Err(
            CommandError::Forbidden { .. }
            | CommandError::NotFound(_)
            | CommandError::ModuleDisabled
            | CommandError::ModuleUnknown,
        ) => closed(&state).await,
        Err(CommandError::Busy) => {
            let mut res = render_code(
                &state,
                StatusCode::SERVICE_UNAVAILABLE,
                &slug,
                &block_id,
                &booking,
                Some(w("err_busy").to_owned()),
            )
            .await;
            res.headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from_static("5"));
            res
        }
        Err(e) => server_error(&state, "booking confirm", &e),
    }
}

fn status_label(status: &str) -> &'static str {
    match status {
        "booked" => w("bk_st_booked"),
        "confirmed" => w("bk_st_confirmed"),
        "pending_approval" => w("bk_st_pending"),
        "attended" => w("bk_st_attended"),
        "cancelled" => w("bk_st_cancelled"),
        _ => w("bk_st_gone"),
    }
}

/// [`dates::zone`] of the place a service is given at; a failed read is an
/// error.
async fn service_zone(
    state: &AppState,
    service: &str,
) -> Result<Option<&'static str>, CommandError> {
    let names =
        crate::booking_facts::booking_names((&state.modules, &state.pool), service, None, "")
            .await?;
    Ok(names.timezone.as_deref().and_then(dates::zone))
}

/// The shareable result page: tracking code, status, service, day and time.
/// Never the name or mobile.
pub async fn done_page(
    State(state): State<AppState>,
    Path(p): Path<HashMap<String, String>>,
) -> Response {
    let (slug, block_id, booking) = (
        p["slug"].clone(),
        p["block_id"].clone(),
        p["booking"].clone(),
    );
    if let Some(res) = lang_gate(&state).await {
        return res;
    }
    match booking_block(&state, &slug, &block_id).await {
        Ok(Some(_)) => {}
        Ok(None) => return closed(&state).await,
        Err(res) => return res,
    }
    let Some(row) = booking_row(&state, &booking).await else {
        return not_found(&state).await;
    };
    let status = row["status"].as_str().unwrap_or_default();
    if status == "held" {
        return see_other(&state, code_url(&slug, &block_id, &booking));
    }
    let Some(tracking_code) = row["tracking_code"].as_str().filter(|c| !c.is_empty()) else {
        return not_found(&state).await;
    };
    let names = match names(&state, &row).await {
        Ok(n) => n,
        Err(res) => return res,
    };
    let Summary { service, day, time } = summary(&state, &row, &names);
    page_ctx(
        &state,
        StatusCode::OK,
        "booking/done.html",
        context! {
            tracking_code,
            status => status,
            status_label => status_label(status),
            service,
            day,
            time,
            ticket => href(format!("/b/{slug}/{block_id}/ticket/{booking}")),
            home => href(page_path(&slug)),
        },
    )
    .await
}

/// The patient's cancel link (Task 13). GET only shows the booking; the
/// cancel itself is the page's POST button. The token is a secret: it is
/// never logged, the page is not cached or indexed and sends no referrer.
pub async fn cancel_page(
    State(state): State<AppState>,
    Path(p): Path<HashMap<String, String>>,
    ClientKey(client): ClientKey,
) -> Response {
    let token = p["token"].clone();
    if let Some(res) = lang_gate(&state).await {
        return res;
    }
    run_cancel(&state, &token, &client, false).await
}

pub async fn cancel_post(
    State(state): State<AppState>,
    Path(p): Path<HashMap<String, String>>,
    ClientKey(client): ClientKey,
) -> Response {
    let token = p["token"].clone();
    if let Some(res) = lang_gate(&state).await {
        return res;
    }
    run_cancel(&state, &token, &client, true).await
}

async fn invalid_link(state: &AppState) -> Response {
    notice(
        state,
        StatusCode::NOT_FOUND,
        "booking.link_invalid",
        w("bk_link_t"),
        w("bk_link_m"),
    )
    .await
}

async fn run_cancel(state: &AppState, token: &str, client: &str, cancel: bool) -> Response {
    if !state.modules.is_enabled(MODULE) {
        return closed(state).await;
    }
    let limit = &state.booking_limits.cancels_by_ip;
    if !limit.allow(client, state.clock.now()) {
        return rate_limited(state).await;
    }
    let input = json!({ "token": token, "cancel": cancel });
    let out = match state
        .commands
        .run(&visitor(state), "appointment.cancel_by_link", input)
        .await
    {
        Ok(out) => out,
        Err(CommandError::EntityNotFound | CommandError::Invalid(_)) => {
            return invalid_link(state).await;
        }
        Err(
            CommandError::Forbidden { .. }
            | CommandError::NotFound(_)
            | CommandError::ModuleDisabled
            | CommandError::ModuleUnknown,
        ) => return closed(state).await,
        Err(e) => return server_error(state, "booking cancel", &e),
    };
    let s = |k: &str| out[k].as_str().unwrap_or_default().to_owned();
    let status = s("status");
    let mut res = page_ctx(
        state,
        StatusCode::OK,
        "booking/cancel.html",
        context! {
            status => status.as_str(),
            status_label => status_label(&status),
            just_cancelled => cancel && status == "cancelled",
            cancellable => out["cancellable"].as_bool().unwrap_or(false),
            phone => out["phone"].as_str(),
            service => s("service"),
            day => s("day_label"),
            time => s("time"),
            tracking_code => s("tracking_code"),
            action => href(format!("{}/b/cancel/{}", lp(), url::form_urlencoded::byte_serialize(token.as_bytes()).collect::<String>())),
        },
    )
    .await;
    let h = res.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    h.insert("x-robots-tag", HeaderValue::from_static("noindex"));
    res
}

/// The printable ticket: the clinic, the provider, the service, the Jalali
/// day and time, the status and the tracking code, on one page. Like the done
/// page it never shows the patient's name or mobile (K6); a ticket with the
/// patient's name is the reception's printout from the dashboard.
pub async fn ticket_page(
    State(state): State<AppState>,
    Path(p): Path<HashMap<String, String>>,
) -> Response {
    let (slug, block_id, booking) = (
        p["slug"].clone(),
        p["block_id"].clone(),
        p["booking"].clone(),
    );
    if let Some(res) = lang_gate(&state).await {
        return res;
    }
    match booking_block(&state, &slug, &block_id).await {
        Ok(Some(_)) => {}
        Ok(None) => return closed(&state).await,
        Err(res) => return res,
    }
    let Some(row) = booking_row(&state, &booking).await else {
        return not_found(&state).await;
    };
    let status = row["status"].as_str().unwrap_or_default();
    if status == "held" {
        return see_other(&state, code_url(&slug, &block_id, &booking));
    }
    let Some(tracking_code) = row["tracking_code"].as_str().filter(|c| !c.is_empty()) else {
        return not_found(&state).await;
    };
    let names = match names(&state, &row).await {
        Ok(n) => n,
        Err(res) => return res,
    };
    let Summary { service, day, time } = summary(&state, &row, &names);
    let BookingNames {
        provider,
        provider_title,
        place,
        address,
        ..
    } = names;
    page_ctx(
        &state,
        StatusCode::OK,
        "booking/ticket.html",
        context! {
            tracking_code,
            status_label => status_label(status),
            service,
            day,
            time,
            provider,
            provider_title,
            place,
            address,
            done => href(format!("/b/{slug}/{block_id}/done/{booking}")),
        },
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hold_pointers_map_to_form_fields() {
        let mut e = FieldErrors::default();
        e.insert("/data/mobile".into(), "phone".into(), "x".into());
        e.insert(
            "/data/answers/insurance".into(),
            "required".into(),
            "x".into(),
        );
        e.insert(
            "/data/answers/unknown".into(),
            "required".into(),
            "x".into(),
        );
        let m = field_errors(&e, &["note".into(), "insurance".into()]);
        assert_eq!(m.len(), 2);
        assert_eq!(m["mobile"], "شمارهٔ موبایل درست نیست.");
        assert_eq!(m["q_1"], "این خانه لازم است.");
    }

    #[test]
    fn query_string_encodes_and_skips_missing() {
        let q = BookingQuery::new(Some("a b"), Some("any"), Some("2026-12-16"));
        assert_eq!(q.query_string(), "?s=a+b&p=any&d=2026-12-16");
        assert_eq!(BookingQuery::default().query_string(), "");
        assert!(BookingQuery::new(None, None, Some("bad")).d.is_none());
    }
}
