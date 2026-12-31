//! End-user sign-in on the public site (#91): `/u/...`, server-rendered on
//! the site theme, no JavaScript. Present only when the site config has an
//! `[end_users]` section (otherwise every `/u/` path is 404).
//!
//! | Route | What |
//! |---|---|
//! | `GET  /u/sign-in` | phone form (`?next=/path` returns there afterwards) |
//! | `POST /u/sign-in` | sends a code by SMS, shows the code form |
//! | `POST /u/verify` | checks the code, sets the `karb_member` cookie |
//! | `GET  /u/account` | the account: masked phone, export, sign-out, erase |
//! | `GET  /u/account/export` | the account's data as a JSON download (audited) |
//! | `POST /u/account/erase` | erases the account (needs `confirm=yes`) |
//! | `POST /u/sign-out` | ends this session |
//! | `GET  /u/me` | `{subject_id}` or 401, for scripts on the site |
//!
//! **Other capabilities get the current end user with [`Subject`]** (401
//! when nobody is signed in) or [`MaybeSubject`]: the value is the opaque
//! `subject_id` to key rows by. It never comes from the admin cookie; the member
//! cookie opens no dashboard, and under `/v1` only a `Who::Member` address.
//!
//! Throttles (in memory, like admin sign-in): codes per phone and per
//! client address per hour, a site-wide hourly cap from the config, one code
//! per phone per minute, and wrong codes per client address. A code allows
//! [`end_user::MAX_ATTEMPTS`] tries. Phone numbers never reach the logs.

use crate::app::AppState;
use crate::limiter::{ClientKey, RateLimiter};
use crate::problem::Problem;
use crate::public::{base_ctx, server_error};
use crate::storage::{MemberLimits, SubjectResolver};
use crate::wording::t;
use axum::{
    Form, Json, Router,
    extract::{DefaultBodyLimit, FromRequestParts, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header, request::Parts},
    middleware,
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use chrono::{DateTime, Datelike, Duration};
use karb_core::{
    auth::Actor,
    capability::{CapabilityError, SmsSender},
    config::EndUsersConfig,
    ctx::Ctx,
    end_user::{self, CodeError},
    text::Lang,
};
use karb_files::{BlobError, Scope, Storage, StorageError};
use minijinja::context;
use serde::Deserialize;

/// The member cookie: never the admin `karb_session`.
pub const COOKIE_NAME: &str = "karb_member";

/// What the sign-in pages need besides the shared state.
pub struct EndUsers {
    /// None: `[end_users]` is absent and the pages are 404.
    pub config: Option<EndUsersConfig>,
    pub sms: SmsSender,
    /// Codes sent per phone (5 an hour).
    pub codes_by_phone: RateLimiter,
    /// Codes asked for per client address (10 an hour).
    pub codes_by_ip: RateLimiter,
    /// Codes sent by the whole site (`codes_per_hour`).
    pub codes_site: RateLimiter,
    /// Wrong codes per client address (20 per 15 minutes).
    pub wrong_by_ip: RateLimiter,
}

impl EndUsers {
    pub fn new(config: Option<EndUsersConfig>, sms: SmsSender) -> EndUsers {
        let per_hour = config.as_ref().map_or(0, |c| c.codes_per_hour as usize);
        EndUsers {
            config,
            sms,
            codes_by_phone: RateLimiter::new(5, Duration::hours(1), 10_000),
            codes_by_ip: RateLimiter::new(10, Duration::hours(1), 10_000),
            codes_site: RateLimiter::new(per_hour, Duration::hours(1), 1),
            wrong_by_ip: RateLimiter::new(20, Duration::minutes(15), 10_000),
        }
    }

    pub fn enabled(&self) -> bool {
        self.config.is_some()
    }

    /// Whether sign-in codes can actually go out: an SMS provider is set.
    pub fn sms_ready(&self) -> bool {
        self.sms.configured()
    }
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/u/sign-in", get(sign_in_page).post(send_code))
        .route("/u/verify", post(verify))
        .route("/u/account", get(account))
        .route("/u/account/export", get(export))
        .route("/u/account/erase", post(erase))
        .route("/u/sign-out", post(sign_out))
        .route("/u/me", get(me))
        .layer(DefaultBodyLimit::max(4 * 1024))
        .layer(middleware::from_fn(crate::origin::same_origin))
}

// ------------------------------------------------------------- the subject

fn token_from(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|kv| kv.trim().split_once('='))
        .find(|(k, _)| *k == COOKIE_NAME)
        .map(|(_, v)| v.to_owned())
        .filter(|v| !v.is_empty())
}

async fn subject_of(parts: &Parts, state: &AppState) -> Result<Option<String>, Problem> {
    if !state.end_users.enabled() {
        return Ok(None);
    }
    let Some(token) = token_from(&parts.headers) else {
        return Ok(None);
    };
    end_user::session_subject(&state.pool, &token, state.clock.now())
        .await
        .map_err(|e| Problem::internal(&e))
}

/// End-user sign-in as the plans' [`SubjectSource`](crate::plans::SubjectSource)
/// and file storage's [`SubjectResolver`]: whoever holds a live `karb_member`
/// session. `build_app_with` attaches it to plans when `[end_users]` is
/// configured, and to storage when `[apps]` names a mounted module too.
pub struct MemberSubjects {
    pub pool: sqlx::SqlitePool,
    pub clock: std::sync::Arc<dyn karb_core::clock::Clock>,
}

impl MemberSubjects {
    async fn signed_in(&self, headers: &HeaderMap) -> Option<String> {
        let token = token_from(headers)?;
        match end_user::session_subject(&self.pool, &token, self.clock.now()).await {
            Ok(s) => s,
            Err(e) => {
                // Fail closed: nobody is signed in.
                tracing::warn!(error = %e, "member session lookup failed");
                None
            }
        }
    }
}

#[async_trait::async_trait]
impl crate::plans::SubjectSource for MemberSubjects {
    async fn subject(&self, headers: &HeaderMap) -> Option<String> {
        self.signed_in(headers).await
    }
}

#[async_trait::async_trait]
impl SubjectResolver for MemberSubjects {
    async fn subject(&self, parts: &Parts) -> Option<String> {
        self.signed_in(&parts.headers).await
    }

    fn limits(&self) -> Option<MemberLimits> {
        Some(MemberLimits {
            quota_bytes: 104_857_600,
            max_files: 1000,
            uploads_per_hour: 120,
        })
    }
}

/// Erases an end user's account, their files first: a file that will not
/// delete keeps the account, so the erasure can be tried again. False when
/// there is no such account, and then nothing is touched.
pub async fn erase_account(
    state: &AppState,
    subject_id: &str,
    by: &Actor,
    cause: Option<&str>,
) -> anyhow::Result<bool> {
    let now = state.clock.now();
    // Never delete the files of a subject that is not an end user (`site`).
    if end_user::get(&state.pool, subject_id, now).await?.is_none() {
        return Ok(false);
    }
    delete_files(state, subject_id, by, cause).await?;
    let erased = end_user::erase(
        &state.pool,
        &state.modules.customer_entities(),
        subject_id,
        by,
        now,
        cause,
        "end_user.erased",
    )
    .await?;
    // An upload may have finished since the first pass.
    if let Err(e) = delete_files(state, subject_id, by, cause).await {
        tracing::warn!(error = %e, "files of an erased account remain");
    }
    Ok(erased)
}

/// Deletes a file; one that is already gone is what was wanted.
pub(crate) async fn delete_if_there(
    storage: &Storage,
    ctx: &Ctx,
    id: &str,
    scope: Scope<'_>,
) -> Result<(), StorageError> {
    match storage.delete(ctx, id, scope).await {
        Err(StorageError::NotFound | StorageError::Blob(BlobError::NotFound)) => Ok(()),
        done => done,
    }
}

/// Deletes every file of `subject_id`, unfinished uploads included.
async fn delete_files(
    state: &AppState,
    subject_id: &str,
    by: &Actor,
    cause: Option<&str>,
) -> anyhow::Result<()> {
    let ids: Vec<String> = sqlx::query_scalar(
        "SELECT id FROM storage_object WHERE subject_id = ? AND state != 'deleted'",
    )
    .bind(subject_id)
    .fetch_all(&state.pool)
    .await?;
    let ctx = Ctx {
        actor: by.clone(),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: cause.map(str::to_owned),
        lang: None,
    };
    let storage = &state.files.storage;
    for id in ids {
        delete_if_there(storage, &ctx, &id, Scope::Subject(subject_id)).await?;
    }
    Ok(())
}

/// The signed-in end user's opaque `subject_id`; 401 when there is none.
/// The one way other capabilities learn who the end user is.
pub struct Subject(pub String);

impl FromRequestParts<AppState> for Subject {
    type Rejection = Problem;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Problem> {
        subject_of(parts, state)
            .await?
            .map(Subject)
            .ok_or_else(Problem::unauthorized)
    }
}

/// Like [`Subject`], but `None` instead of a 401.
pub struct MaybeSubject(pub Option<String>);

impl FromRequestParts<AppState> for MaybeSubject {
    type Rejection = Problem;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Problem> {
        Ok(MaybeSubject(subject_of(parts, state).await?))
    }
}

// ------------------------------------------------------------- rendering

// Keys of the wording table (`crate::wording`), in fa, ar and en.
const T_PHONE: Msg = Msg::Plain("member_err_phone");
const T_TOO_MANY: Msg = Msg::Plain("member_err_too_many");
const T_SMS_DOWN: Msg = Msg::Plain("member_err_sms");
const T_NO_CODE: Msg = Msg::Plain("member_err_no_code");
const T_BURNT: Msg = Msg::Plain("member_err_burnt");
const T_CONFIRM: Msg = Msg::Plain("member_err_confirm");

/// A message of the page, said in the site's language when it is rendered.
#[derive(Clone, Copy)]
enum Msg {
    Plain(&'static str),
    /// A sentence with a count in it (`{n}`).
    Count(&'static str, i64),
}

impl Msg {
    fn text(self, lang: Lang) -> String {
        match self {
            Msg::Plain(key) => t(lang, key).to_owned(),
            Msg::Count(key, n) => t(lang, key).replace("{n}", &number(lang, n)),
        }
    }
}

/// A number as the language writes it: Persian digits on a Persian site,
/// Latin digits on the others (as the rest of the public site does).
fn number(lang: Lang, n: i64) -> String {
    match lang {
        Lang::Fa => fa_digits(&n.to_string()),
        Lang::Ar | Lang::En | Lang::Pt => n.to_string(),
    }
}

/// The wording for `key` as HTML: its own text escaped, then each `{mark}`
/// replaced by ready HTML.
fn sentence(lang: Lang, key: &str, parts: &[(&str, &str)]) -> minijinja::Value {
    let mut html = minijinja::HtmlEscape(t(lang, key)).to_string();
    for (mark, with) in parts {
        html = html.replace(mark, with);
    }
    minijinja::Value::from_safe_string(html)
}

#[derive(Default)]
struct View<'a> {
    step: &'a str,
    phone: &'a str,
    hint: String,
    next: &'a str,
    error: Option<Msg>,
    notice: Option<Msg>,
    /// The stored time the account was made.
    since: &'a str,
    sessions: i64,
}

/// The Arabic and English sentences name the code's digits and its minutes in
/// the plural, which holds from 3 to 10.
const _: () = assert!(
    end_user::CODE_DIGITS >= 3
        && end_user::CODE_DIGITS <= 10
        && end_user::CODE_TTL_SECS / 60 >= 3
        && end_user::CODE_TTL_SECS / 60 <= 10
);

async fn render(state: &AppState, status: StatusCode, v: View<'_>) -> Response {
    let (site, theme) = base_ctx(state).await;
    // The language of the header and footer around the page.
    let lang = site
        .get_attr("lang")
        .map(|l| crate::wording::lang_of(&l.to_string()))
        .unwrap_or(Lang::Fa);
    let ttl_minutes = number(lang, end_user::CODE_TTL_SECS / 60);
    let hint = format!(
        "<span class=\"ltr\">{}</span>",
        minijinja::HtmlEscape(&v.hint)
    );
    let ctx = context! {
        intro => sentence(lang, "member_intro", &[("{digits}", &number(lang, end_user::CODE_DIGITS as i64))]),
        code_sent => sentence(lang, "member_code_sent", &[("{hint}", &hint), ("{minutes}", &ttl_minutes)]),
        privacy => sentence(lang, "member_privacy", &[("{link}", "<a href=\"/privacy\">"), ("{end}", "</a>")]),
        site, theme,
        step => v.step,
        phone => v.phone,
        hint => v.hint,
        next => v.next,
        next_q => query_encode(v.next),
        error => v.error.map(|m| m.text(lang)),
        notice => v.notice.map(|m| m.text(lang)),
        since => day(state, lang, v.since),
        sessions => number(lang, v.sessions),
        code_digits => end_user::CODE_DIGITS,
        ttl_minutes => ttl_minutes,
    };
    match state.renderer.render("member.html", ctx) {
        Ok(html) => (
            status,
            [
                (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
                (
                    header::HeaderName::from_static("x-robots-tag"),
                    HeaderValue::from_static("noindex"),
                ),
            ],
            Html(html),
        )
            .into_response(),
        Err(e) => server_error(state, "member.html", &e),
    }
}

async fn not_found(state: &AppState) -> Response {
    let (site, theme) = base_ctx(state).await;
    match state
        .renderer
        .render("not_found.html", context! { site, theme })
    {
        Ok(html) => (StatusCode::NOT_FOUND, Html(html)).into_response(),
        Err(e) => server_error(state, "not_found.html", &e),
    }
}

fn see_other(to: &str) -> Response {
    let to = HeaderValue::from_str(to).unwrap_or(HeaderValue::from_static("/u/account"));
    (StatusCode::SEE_OTHER, [(header::LOCATION, to)]).into_response()
}

/// A same-site path to return to, or `/u/account`. Refuses anything that
/// could leave the site (`//host`, `/\host`, schemes, control characters).
pub fn safe_next(next: Option<&str>) -> &str {
    match next {
        Some(n)
            if n.starts_with('/')
                && !n.starts_with("//")
                && !n.starts_with("/\\")
                && n.len() <= 512
                && n.chars().all(|c| !c.is_control() && c != '\\') =>
        {
            n
        }
        _ => "/u/account",
    }
}

fn cookie(state: &AppState, value: &str, clear: bool) -> HeaderValue {
    let max_age = if clear {
        0
    } else {
        end_user::SESSION_DAYS * 24 * 60 * 60
    };
    let mut c = format!("{COOKIE_NAME}={value}; HttpOnly; SameSite=Lax; Path=/; Max-Age={max_age}");
    if state.config.base_url.scheme() == "https" {
        c.push_str("; Secure");
    }
    HeaderValue::from_str(&c).expect("cookie is ASCII")
}

/// Percent-encodes everything but unreserved characters (a query value).
pub(crate) fn query_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn fa_digits(s: &str) -> String {
    s.chars()
        .map(|c| match c.to_digit(10) {
            Some(d) => char::from_u32('۰' as u32 + d).unwrap_or(c),
            None => c,
        })
        .collect()
}

/// A stored UTC timestamp as a day in the site's zone: the Persian Jalali
/// day on a Persian site (`۱۷ آذر ۱۴۰۵`), the plain day on the others
/// (`2026-12-08`, as the blog and booking pages show it).
fn day(state: &AppState, lang: Lang, stored: &str) -> String {
    let Ok(at) = DateTime::parse_from_rfc3339(stored) else {
        return String::new();
    };
    let local = at.with_timezone(&state.config.tz());
    if lang == Lang::Pt {
        return crate::dates::full(local.date_naive());
    }
    if lang != Lang::Fa {
        return local.format("%Y-%m-%d").to_string();
    }
    let (y, m, d) = karb_core::jalali::to_jalali(local.year(), local.month(), local.day());
    fa_digits(&format!(
        "{d} {} {y}",
        karb_core::jalali::MONTHS[(m - 1) as usize]
    ))
}

// ------------------------------------------------------------- handlers

#[derive(Deserialize, Default)]
struct NextQuery {
    next: Option<String>,
}

async fn sign_in_page(
    State(state): State<AppState>,
    MaybeSubject(who): MaybeSubject,
    Query(q): Query<NextQuery>,
) -> Response {
    if !state.end_users.enabled() {
        return not_found(&state).await;
    }
    let next = safe_next(q.next.as_deref());
    if who.is_some() {
        return see_other(next);
    }
    // No provider to carry a code: say so instead of a form that would fail.
    // A set provider does not prove that it delivers.
    let step = if state.end_users.sms_ready() {
        "phone"
    } else {
        "unavailable"
    };
    render(
        &state,
        StatusCode::OK,
        View {
            step,
            next,
            ..View::default()
        },
    )
    .await
}

#[derive(Deserialize)]
struct SendForm {
    #[serde(default)]
    phone: String,
    next: Option<String>,
    /// Honeypot: people never fill it.
    #[serde(default)]
    website: String,
}

fn too_many(wait: Duration) -> [(header::HeaderName, HeaderValue); 1] {
    let secs = wait.num_seconds().max(1).to_string();
    [(
        header::RETRY_AFTER,
        HeaderValue::from_str(&secs).expect("digits"),
    )]
}

async fn send_code(
    State(state): State<AppState>,
    ClientKey(client): ClientKey,
    Form(f): Form<SendForm>,
) -> Response {
    let eu = &state.end_users;
    if !eu.enabled() {
        return not_found(&state).await;
    }
    if !state.end_users.sms_ready() {
        let view = View {
            step: "unavailable",
            ..View::default()
        };
        return render(&state, StatusCode::SERVICE_UNAVAILABLE, view).await;
    }
    let next = safe_next(f.next.as_deref());
    let phone_form = |error: Msg| View {
        step: "phone",
        next,
        error: Some(error),
        ..View::default()
    };
    let Ok(phone) = end_user::normalize_in(&f.phone, state.config.country) else {
        return render(
            &state,
            StatusCode::UNPROCESSABLE_ENTITY,
            phone_form(T_PHONE),
        )
        .await;
    };
    let code_form = |error: Option<Msg>, notice: Option<Msg>| View {
        step: "code",
        phone: &phone,
        hint: end_user::phone_hint(&phone),
        next,
        error,
        notice,
        ..View::default()
    };
    if !f.website.is_empty() {
        // A bot: look the same as success, send nothing.
        return render(&state, StatusCode::OK, code_form(None, None)).await;
    }
    let now = state.clock.now();
    let wait = [
        eu.codes_by_ip.retry_after(&client, now),
        eu.codes_by_phone.retry_after(&phone, now),
        eu.codes_site.retry_after("site", now),
    ]
    .into_iter()
    .flatten()
    .max();
    if let Some(wait) = wait {
        tracing::warn!(client = %client, "sign-in code throttled");
        return (
            too_many(wait),
            render(
                &state,
                StatusCode::TOO_MANY_REQUESTS,
                phone_form(T_TOO_MANY),
            )
            .await,
        )
            .into_response();
    }
    let issued = match end_user::issue_code(&state.pool, &phone, now).await {
        Ok(i) => i,
        Err(CodeError::TooSoon { wait_secs }) => {
            // The last code is still live: show its form again.
            let msg = Msg::Count("member_wait", wait_secs);
            return render(&state, StatusCode::OK, code_form(None, Some(msg))).await;
        }
        Err(CodeError::InvalidPhone) => {
            return render(
                &state,
                StatusCode::UNPROCESSABLE_ENTITY,
                phone_form(T_PHONE),
            )
            .await;
        }
        Err(e) => return server_error(&state, "issuing a sign-in code", &e),
    };
    eu.codes_by_ip.record(&client, now);
    eu.codes_by_phone.record(&phone, now);
    eu.codes_site.record("site", now);
    let site = state.live.site().name.clone();
    // The message speaks the site's base language, as the page does.
    let (lang, _) = crate::language::available(&state).await;
    let text = t(lang, "member_sms")
        .replace("{code}", &issued.code)
        .replace("{site}", &site);
    if let Err(e) = eu.sms.send_code(&issued.phone, &issued.code, &text).await {
        // Never the number or the text in the log.
        let kind = match e {
            CapabilityError::InvalidRecipient => "invalid recipient",
            CapabilityError::Unavailable(_) => "unavailable",
            CapabilityError::Unknown(_) => "no answer",
            CapabilityError::Quota => "quota",
            CapabilityError::Auth => "auth",
            CapabilityError::Other(_) => "other",
        };
        tracing::warn!(error = kind, "sign-in code sms failed");
        if let Err(e) = end_user::cancel_code(&state.pool, &issued.phone).await {
            tracing::warn!(error = %e, "cancelling an unsent code failed");
        }
        let (status, msg) = if matches!(e, CapabilityError::InvalidRecipient) {
            (StatusCode::UNPROCESSABLE_ENTITY, T_PHONE)
        } else {
            (StatusCode::SERVICE_UNAVAILABLE, T_SMS_DOWN)
        };
        return render(&state, status, phone_form(msg)).await;
    }
    render(&state, StatusCode::OK, code_form(None, None)).await
}

#[derive(Deserialize)]
struct VerifyForm {
    #[serde(default)]
    phone: String,
    #[serde(default)]
    code: String,
    next: Option<String>,
}

async fn verify(
    State(state): State<AppState>,
    ClientKey(client): ClientKey,
    Form(f): Form<VerifyForm>,
) -> Response {
    let eu = &state.end_users;
    if !eu.enabled() {
        return not_found(&state).await;
    }
    let next = safe_next(f.next.as_deref());
    let Ok(phone) = end_user::normalize_in(&f.phone, state.config.country) else {
        return render(
            &state,
            StatusCode::UNPROCESSABLE_ENTITY,
            View {
                step: "phone",
                next,
                error: Some(T_PHONE),
                ..View::default()
            },
        )
        .await;
    };
    let code_form = |error: Msg| View {
        step: "code",
        phone: &phone,
        hint: end_user::phone_hint(&phone),
        next,
        error: Some(error),
        ..View::default()
    };
    let phone_form = |error: Msg| View {
        step: "phone",
        next,
        error: Some(error),
        ..View::default()
    };
    let now = state.clock.now();
    if let Some(wait) = eu.wrong_by_ip.retry_after(&client, now) {
        tracing::warn!(client = %client, "sign-in code check throttled");
        return (
            too_many(wait),
            render(&state, StatusCode::TOO_MANY_REQUESTS, code_form(T_TOO_MANY)).await,
        )
            .into_response();
    }
    match end_user::verify_code(&state.pool, &phone, &f.code, now, state.ids.as_ref()).await {
        Ok(signed) => (
            StatusCode::SEE_OTHER,
            [
                (header::SET_COOKIE, cookie(&state, &signed.token, false)),
                (
                    header::LOCATION,
                    HeaderValue::from_str(next).unwrap_or(HeaderValue::from_static("/u/account")),
                ),
            ],
        )
            .into_response(),
        Err(CodeError::WrongCode { left }) => {
            eu.wrong_by_ip.record(&client, now);
            let msg = Msg::Count("member_err_wrong", left);
            render(&state, StatusCode::UNPROCESSABLE_ENTITY, code_form(msg)).await
        }
        Err(CodeError::Burnt) => {
            eu.wrong_by_ip.record(&client, now);
            render(
                &state,
                StatusCode::UNPROCESSABLE_ENTITY,
                phone_form(T_BURNT),
            )
            .await
        }
        Err(CodeError::NoCode) => {
            eu.wrong_by_ip.record(&client, now);
            render(
                &state,
                StatusCode::UNPROCESSABLE_ENTITY,
                phone_form(T_NO_CODE),
            )
            .await
        }
        Err(CodeError::InvalidPhone) => {
            render(
                &state,
                StatusCode::UNPROCESSABLE_ENTITY,
                phone_form(T_PHONE),
            )
            .await
        }
        Err(e) => server_error(&state, "checking a sign-in code", &e),
    }
}

async fn account(
    State(state): State<AppState>,
    MaybeSubject(who): MaybeSubject,
    Query(q): Query<AccountQuery>,
) -> Response {
    if !state.end_users.enabled() {
        return not_found(&state).await;
    }
    let Some(subject) = who else {
        return see_other("/u/sign-in");
    };
    let user = match end_user::get(&state.pool, &subject, state.clock.now()).await {
        Ok(Some(u)) => u,
        Ok(None) => return see_other("/u/sign-in"),
        Err(e) => return server_error(&state, "loading an account", &e),
    };
    let error = q.erase_error.is_some().then_some(T_CONFIRM);
    render(
        &state,
        StatusCode::OK,
        View {
            step: "account",
            hint: end_user::phone_hint(&user.phone),
            since: &user.created_at,
            sessions: user.sessions,
            error,
            ..View::default()
        },
    )
    .await
}

#[derive(Deserialize, Default)]
struct AccountQuery {
    erase_error: Option<String>,
}

async fn export(State(state): State<AppState>, MaybeSubject(who): MaybeSubject) -> Response {
    if !state.end_users.enabled() {
        return not_found(&state).await;
    }
    let Some(subject) = who else {
        return see_other("/u/sign-in");
    };
    let records = state.modules.customer_entities();
    match end_user::export(&state.pool, &records, &subject, state.clock.now()).await {
        Ok(Some(data)) => (
            [
                (
                    header::CONTENT_DISPOSITION,
                    HeaderValue::from_static("attachment; filename=\"my-account.json\""),
                ),
                (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
            ],
            Json(data),
        )
            .into_response(),
        Ok(None) => see_other("/u/sign-in"),
        Err(e) => server_error(&state, "exporting an account", &e),
    }
}

#[derive(Deserialize)]
struct EraseForm {
    #[serde(default)]
    confirm: String,
}

async fn erase(
    State(state): State<AppState>,
    MaybeSubject(who): MaybeSubject,
    Form(f): Form<EraseForm>,
) -> Response {
    if !state.end_users.enabled() {
        return not_found(&state).await;
    }
    let Some(subject) = who else {
        return see_other("/u/sign-in");
    };
    if f.confirm != "yes" {
        return see_other("/u/account?erase_error=1");
    }
    match erase_account(
        &state,
        &subject,
        &end_user::actor(&subject, Vec::new()),
        None,
    )
    .await
    {
        Ok(_) => {
            let mut res = render(
                &state,
                StatusCode::OK,
                View {
                    step: "erased",
                    ..View::default()
                },
            )
            .await;
            res.headers_mut()
                .insert(header::SET_COOKIE, cookie(&state, "", true));
            res
        }
        Err(e) => server_error(&state, "erasing an account", &e),
    }
}

/// Always clears the cookie, even with no (or an expired) session.
async fn sign_out(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if !state.end_users.enabled() {
        return not_found(&state).await;
    }
    if let Some(token) = token_from(&headers)
        && let Err(e) = end_user::sign_out(&state.pool, &token).await
    {
        return server_error(&state, "signing out", &e);
    }
    (
        StatusCode::SEE_OTHER,
        [
            (header::SET_COOKIE, cookie(&state, "", true)),
            (header::LOCATION, HeaderValue::from_static("/")),
        ],
    )
        .into_response()
}

async fn me(State(state): State<AppState>, who: Result<Subject, Problem>) -> Response {
    if !state.end_users.enabled() {
        return not_found(&state).await;
    }
    match who {
        Ok(Subject(subject_id)) => {
            Json(serde_json::json!({ "subject_id": subject_id })).into_response()
        }
        Err(p) => p.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fa_digits_map() {
        assert_eq!(fa_digits("12 x"), "۱۲ x");
    }

    #[test]
    fn next_stays_on_the_site() {
        assert_eq!(safe_next(Some("/files/abc?x=1")), "/files/abc?x=1");
        for bad in [
            "//evil.example",
            "/\\evil.example",
            "https://evil.example",
            "",
            "a/b",
            "/a\nb",
        ] {
            assert_eq!(safe_next(Some(bad)), "/u/account", "{bad:?}");
        }
        assert_eq!(safe_next(None), "/u/account");
    }
}
