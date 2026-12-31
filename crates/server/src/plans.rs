//! Plans on the public site (#92): `GET /plans` lists what the site sells,
//! `POST /plans/{slug}/buy` opens a checkout and sends the payer to the
//! gateway, `GET /plans/receipt/{id}` is the payer's receipt (where the
//! gateway callback lands them).
//!
//! **Who is buying.** End users are subjects, issued by end-user sign-in
//! (#91), read through [`SubjectSource`]. With `[end_users]` configured the
//! app attaches [`crate::end_users::MemberSubjects`]; without it nobody is
//! signed in: the page lists plans, and checkout refuses. Tests may attach a
//! stub source instead.
//!
//! The page links to sign-in (returning to `/plans`) and to the site's
//! `terms` and `refund` pages when those are published.

use crate::{
    app::AppState,
    limiter::{ClientKey, RateLimiter},
    public::{base_ctx, server_error},
};
use async_trait::async_trait;
use axum::{
    Router,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    middleware,
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use chrono::{DateTime, Datelike};
use karb_core::sdk::{Address, Answer, Refuse, Who};
use karb_core::{
    address::{Method, Takes},
    auth::Actor,
    command::{CommandError, FieldErrors},
    ctx::Ctx,
    plans::{self, Plan, Purchase, PurchaseStatus, Quotas, quota},
};
use minijinja::{Value, context};
use serde::Deserialize;
use serde_json::json;
use std::sync::{Arc, OnceLock};

/// Who the end user on this request is: an opaque subject id, or `None`
/// when nobody is signed in. Implemented by end-user sign-in (#91).
#[async_trait]
pub trait SubjectSource: Send + Sync {
    async fn subject(&self, headers: &HeaderMap) -> Option<String>;
}

/// The default without `[end_users]`: nobody is signed in.
pub struct NoSubjects;

#[async_trait]
impl SubjectSource for NoSubjects {
    async fn subject(&self, _headers: &HeaderMap) -> Option<String> {
        None
    }
}

/// Server state for plans: the subject source (attached once) and the
/// per-address checkout limit.
pub struct PlansState {
    subjects: OnceLock<Arc<dyn SubjectSource>>,
    checkout_limiter: RateLimiter,
}

impl Default for PlansState {
    fn default() -> PlansState {
        PlansState {
            subjects: OnceLock::new(),
            // 10 checkouts per address per 10 minutes: each one calls the gateway.
            checkout_limiter: RateLimiter::new(10, chrono::Duration::minutes(10), 10_000),
        }
    }
}

impl PlansState {
    /// Attaches the subject source; false if one was already attached.
    pub fn set_subjects(&self, s: Arc<dyn SubjectSource>) -> bool {
        self.subjects.set(s).is_ok()
    }

    pub async fn subject(&self, headers: &HeaderMap) -> Option<String> {
        match self.subjects.get() {
            Some(s) => s.subject(headers).await,
            None => NoSubjects.subject(headers).await,
        }
    }
}

pub fn public_routes() -> Router<AppState> {
    Router::new()
        .route("/plans", get(list))
        .route(
            "/plans/{slug}/buy",
            post(buy).layer(middleware::from_fn(crate::origin::same_origin)),
        )
        .route("/plans/receipt/{id}", get(receipt))
}

// ------------------------------------------------------------- formatting

const FA_DIGITS: [char; 10] = ['۰', '۱', '۲', '۳', '۴', '۵', '۶', '۷', '۸', '۹'];

/// Latin digits to Persian ones; everything else unchanged.
pub fn fa_digits(s: &str) -> String {
    s.chars()
        .map(|c| match c.to_digit(10) {
            Some(d) if c.is_ascii_digit() => FA_DIGITS[d as usize],
            _ => c,
        })
        .collect()
}

/// `1500000` → `۱٬۵۰۰٬۰۰۰`.
pub fn fa_number(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('٬');
        }
        out.push(c);
    }
    let sign = if n < 0 { "-" } else { "" };
    fa_digits(&format!("{sign}{out}"))
}

/// Rials shown as toman: `1500000` → `۱۵۰٬۰۰۰ تومان`.
pub fn toman(rial: i64) -> String {
    karb_core::money::toman(rial)
}

/// A stored UTC time as a Jalali day in the site's zone: `۱۶ آذر ۱۴۰۵`.
pub fn jalali_day(at: &str, tz: chrono_tz::Tz) -> String {
    let Ok(t) = DateTime::parse_from_rfc3339(at) else {
        return String::new();
    };
    let local = t.with_timezone(&tz);
    let (y, m, d) = karb_core::jalali::to_jalali(local.year(), local.month(), local.day());
    fa_digits(&format!(
        "{d} {} {y}",
        karb_core::jalali::MONTHS[(m - 1) as usize]
    ))
}

fn bytes_label(n: i64) -> String {
    const UNITS: [(i64, &str); 4] = [
        (1_000_000_000_000, "ترابایت"),
        (1_000_000_000, "گیگابایت"),
        (1_000_000, "مگابایت"),
        (1_000, "کیلوبایت"),
    ];
    for (size, unit) in UNITS {
        if n >= size && n % size == 0 {
            return format!("{} {unit}", fa_number(n / size));
        }
    }
    format!("{} بایت", fa_number(n))
}

/// One line per quota, in Persian; unknown keys show their name.
pub fn quota_lines(q: &Quotas) -> Vec<String> {
    q.0.iter()
        .map(|(k, v)| match k.as_str() {
            quota::STORAGE_BYTES => format!("فضای ذخیره: {}", bytes_label(*v)),
            quota::MAX_FILE_BYTES => format!("بزرگ‌ترین فایل: {}", bytes_label(*v)),
            quota::SHARE_LINKS => format!("پیوند اشتراک هم‌زمان: {}", fa_number(*v)),
            other => format!("{other}: {}", fa_number(*v)),
        })
        .collect()
}

fn plan_ctx(p: &Plan) -> Value {
    context! {
        slug => p.slug.clone(),
        name => p.name.clone(),
        description => p.description.clone(),
        price => toman(p.price_rial),
        duration => format!("{} روز", fa_number(p.duration_days)),
        quotas => quota_lines(&p.quotas),
    }
}

// ------------------------------------------------------------- handlers

async fn page(state: &AppState, status: StatusCode, name: &str, extra: Value) -> Response {
    let (site, theme) = base_ctx(state).await;
    let ctx = context! { site, theme, ..extra };
    match state.renderer.render(name, ctx) {
        Ok(html) => {
            let mut res = (status, Html(html)).into_response();
            res.headers_mut()
                .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            res
        }
        Err(e) => server_error(state, name, &e),
    }
}

async fn notice(
    state: &AppState,
    status: StatusCode,
    code: &str,
    title: &str,
    message: &str,
) -> Response {
    page(
        state,
        status,
        "notice.html",
        context! { code, title, message },
    )
    .await
}

/// The words of the plan pages are Persian so far: a Portuguese site does not
/// serve them. One place, for the list, the purchase and the receipt.
fn persian_words_only(state: &AppState) -> bool {
    state.live.base() == karb_core::text::Lang::Pt
}

async fn list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if persian_words_only(&state) {
        return crate::public::not_found(&state).await;
    }
    let items = match plans::list_plans(&state.pool, false).await {
        Ok(p) => p,
        Err(e) => return server_error(&state, "plan list", &e),
    };
    let signed_in = state.plans.subject(&headers).await.is_some();
    let can_pay = state.payments.has_provider();
    let sign_in = state.end_users.enabled();
    let (terms, refund) = policy_links(&state).await;
    let items: Vec<Value> = items.iter().map(plan_ctx).collect();
    page(
        &state,
        StatusCode::OK,
        "plans.html",
        context! { plans => items, signed_in, can_pay, sign_in, terms, refund },
    )
    .await
}

/// Paths of the published purchase-terms and refund pages, when the site
/// has them (pages with the slugs `terms` and `refund`).
async fn policy_links(state: &AppState) -> (Option<&'static str>, Option<&'static str>) {
    let has = |slug: &'static str| async move {
        crate::public::load_page(state, slug)
            .await
            .ok()
            .flatten()
            .is_some()
    };
    (
        has("terms").await.then_some("/terms"),
        has("refund").await.then_some("/refund"),
    )
}

async fn buy(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    ClientKey(client): ClientKey,
    headers: HeaderMap,
) -> Response {
    if persian_words_only(&state) {
        return crate::public::not_found(&state).await;
    }
    let Some(subject) = state.plans.subject(&headers).await else {
        return notice(
            &state,
            StatusCode::UNAUTHORIZED,
            "plans.sign_in",
            "ابتدا وارد شوید",
            "برای خرید طرح ابتدا وارد حساب خود شوید.",
        )
        .await;
    };
    let now = state.clock.now();
    if !state.plans.checkout_limiter.allow(&client, now) {
        let mut res = notice(
            &state,
            StatusCode::TOO_MANY_REQUESTS,
            "plans.rate_limited",
            "تلاش‌ها زیاد بود",
            "تلاش‌ها زیاد بود؛ چند دقیقه بعد دوباره امتحان کنید.",
        )
        .await;
        res.headers_mut()
            .insert(header::RETRY_AFTER, HeaderValue::from_static("600"));
        return res;
    }
    let ctx = Ctx {
        lang: None,
        actor: Actor::visitor(vec![]),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: Some("plans:checkout".into()),
    };
    match plans::checkout(&state.payments, &state.pool, &ctx, &subject, &slug).await {
        Ok(start) => match HeaderValue::try_from(start.redirect_url) {
            Ok(to) => (StatusCode::SEE_OTHER, [(header::LOCATION, to)]).into_response(),
            Err(e) => server_error(&state, "checkout redirect", &e),
        },
        Err(CommandError::NotFound(_)) => {
            notice(
                &state,
                StatusCode::NOT_FOUND,
                "plans.not_found",
                "این طرح در دسترس نیست",
                "این طرح دیگر فروخته نمی‌شود یا وجود ندارد.",
            )
            .await
        }
        Err(CommandError::CapabilityMissing(_) | CommandError::PaymentUnavailable) => {
            notice(
                &state,
                StatusCode::SERVICE_UNAVAILABLE,
                "payment.unavailable",
                "درگاه پرداخت در دسترس نیست",
                "اکنون امکان پرداخت نیست؛ مبلغی کسر نشده است. کمی بعد دوباره امتحان کنید.",
            )
            .await
        }
        Err(e) => {
            tracing::warn!(error = %e, "checkout failed");
            server_error(&state, "checkout", &e)
        }
    }
}

#[derive(Deserialize)]
struct ReceiptQuery {
    pay: Option<String>,
}

fn status_label(s: PurchaseStatus) -> &'static str {
    match s {
        PurchaseStatus::Pending => "در انتظار پرداخت",
        PurchaseStatus::Paid => "پرداخت‌شده",
        PurchaseStatus::Failed => "ناموفق",
        PurchaseStatus::Expired => "منقضی",
        PurchaseStatus::Refunded => "بازپرداخت‌شده",
    }
}

/// What the gateway callback's `pay=<status>` tells the payer.
fn pay_message(s: &str) -> Option<&'static str> {
    Some(match s {
        "ok" => "پرداخت تأیید شد و خرید شما ثبت و فعال شد.",
        "failed" => "پرداخت انجام نشد یا لغو شد. مبلغی کسر نشده است.",
        "mismatch" => "پرداخت با این سفارش جور نبود و طرحی فعال نشد. با پشتیبانی تماس بگیرید.",
        "pending" => "نتیجهٔ پرداخت هنوز روشن نیست؛ چند دقیقهٔ دیگر خودکار بررسی می‌شود.",
        _ => return None,
    })
}

fn receipt_ctx(p: &Purchase, tz: chrono_tz::Tz) -> Value {
    let day = |t: &Option<String>| t.as_deref().map(|t| jalali_day(t, tz));
    context! {
        id => p.id.clone(),
        receipt_no => p.receipt_no.map(fa_number),
        plan_name => p.plan_name.clone(),
        amount => toman(p.amount_rial),
        status => serde_json::to_value(p.status).ok().and_then(|v| v.as_str().map(str::to_owned)),
        status_label => status_label(p.status),
        at => jalali_day(&p.at, tz),
        paid_at => day(&p.paid_at),
        ref_number => p.ref_number.as_deref().map(fa_digits),
        starts_at => day(&p.starts_at),
        expires_at => day(&p.expires_at),
        refund => p.refund_rial.map(toman),
        refunded_at => day(&p.refunded_at),
        quotas => quota_lines(&p.quotas),
    }
}

/// Only the subject who bought it sees a receipt; anyone else gets 404.
async fn receipt(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<ReceiptQuery>,
    headers: HeaderMap,
) -> Response {
    if persian_words_only(&state) {
        return crate::public::not_found(&state).await;
    }
    let subject = state.plans.subject(&headers).await;
    let found = match plans::purchase(&state.pool, &id).await {
        Ok(p) => p,
        Err(e) => return server_error(&state, "receipt", &e),
    };
    let Some(p) = found.filter(|p| subject.as_deref() == Some(p.subject_id.as_str())) else {
        return notice(
            &state,
            StatusCode::NOT_FOUND,
            "plans.receipt_not_found",
            "رسید پیدا نشد",
            "این رسید وجود ندارد یا برای حساب شما نیست.",
        )
        .await;
    };
    let message = q.pay.as_deref().and_then(pay_message);
    let (terms, refund) = policy_links(&state).await;
    let ok = q.pay.as_deref() == Some("ok");
    page(
        &state,
        StatusCode::OK,
        "receipt.html",
        context! { receipt => receipt_ctx(&p, state.config.tz()), message, ok, terms, refund },
    )
    .await
}

/// Saving a plan, and giving a purchase back.
pub(crate) fn register(m: &mut karb_core::module::ModuleBuilder, pool: &sqlx::SqlitePool) {
    m.command(karb_core::plans::SavePlan::new(pool.clone()));
    m.command(karb_core::plans::RefundPurchase::new(pool.clone()));
    for asked in [Asked::Plans, Asked::Purchases, Asked::Held] {
        m.address(Lists(pool.clone(), asked));
    }
    m.address(Writes("/v1/plans", &["plans:write"], "plans.save"));
    let refund = "/v1/plans/purchases/{id}/refund";
    m.address(Writes(refund, &["plans:refund"], "plans.refund"));
}

/// What the dashboard reads (#92).
#[derive(Clone, Copy)]
enum Asked {
    /// `GET /v1/plans`: `{items}`, archived ones too.
    Plans,
    /// `GET /v1/plans/purchases?paid=1&before=<at>~<id>&limit=`: `{items,
    /// next}`, newest first; `next` is the `before` of the next page.
    Purchases,
    /// `GET /v1/plans/entitlements?subject=`: what one subject holds now,
    /// and their purchases (support lookups).
    Held,
}

struct Lists(sqlx::SqlitePool, Asked);

fn failed(e: anyhow::Error) -> Refuse {
    Refuse::Failed(e.to_string())
}

fn invalid(pointer: &str, code: &str, message: &str) -> Refuse {
    let mut errors = FieldErrors::default();
    errors.insert(pointer.to_owned(), code.to_owned(), message.to_owned());
    Refuse::Command(CommandError::Invalid(errors))
}

#[async_trait]
impl Address for Lists {
    fn path(&self) -> &'static str {
        match self.1 {
            Asked::Plans => "/v1/plans",
            Asked::Purchases => "/v1/plans/purchases",
            Asked::Held => "/v1/plans/entitlements",
        }
    }
    fn who(&self) -> Who {
        Who::Person(&["plans:read"])
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let asked = |name: &str| req.query.get(name).map(String::as_str);
        let body = match self.1 {
            Asked::Plans => {
                let items = plans::list_plans(&self.0, true).await.map_err(failed)?;
                json!({ "items": items })
            }
            Asked::Purchases => {
                let limit = match asked("limit") {
                    None => 50,
                    Some(n) => n
                        .parse::<i64>()
                        .map_err(|_| invalid("/limit", "type", "a number is needed"))?
                        .clamp(1, 200),
                };
                let before = asked("before").and_then(|b| b.split_once('~'));
                let paid = matches!(asked("paid"), Some("1" | "true"));
                let items = plans::purchases(&self.0, before, paid, limit + 1).await;
                let mut items = items.map_err(failed)?;
                let more = items.len() as i64 > limit;
                items.truncate(limit as usize);
                let last = items.last().filter(|_| more);
                let next = last.map(|p| format!("{}~{}", p.at, p.id));
                json!({ "items": items, "next": next })
            }
            Asked::Held => {
                let subject = asked("subject").unwrap_or("").trim();
                if subject.is_empty() {
                    let why = "a subject id is required";
                    return Err(invalid("/subject", "required", why));
                }
                let held = plans::entitlements_for(&self.0, subject, req.now()).await;
                let held = held.map_err(failed)?;
                let bought = plans::purchases_for(&self.0, subject).await;
                let bought = bought.map_err(failed)?;
                json!({ "items": held.items, "purchases": bought })
            }
        };
        Ok(Answer::Data { status: 200, body })
    }
}

/// A write of the dashboard's, run through the command registry, so policy
/// and the agent ban apply as for any command.
struct Writes(&'static str, &'static [&'static str], &'static str);

#[async_trait]
impl Address for Writes {
    fn path(&self) -> &'static str {
        self.0
    }
    fn who(&self) -> Who {
        Who::Person(self.1)
    }
    fn method(&self) -> Method {
        Method::Post
    }
    fn takes(&self) -> Takes {
        Takes::Json(64 * 1024)
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let mut input: serde_json::Value = req.body()?;
        if let Some(o) = input.as_object_mut()
            && !req.param("id").is_empty()
        {
            o.insert("purchase_id".into(), req.param("id").into());
        }
        let body = req.run(self.2, input).await?;
        Ok(Answer::Data { status: 200, body })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jalali_day_uses_the_site_zone() {
        // 22:00 UTC is already the next day in Tehran (+03:30).
        assert_eq!(
            jalali_day("2026-12-07T22:00:00.000Z", chrono_tz::Asia::Tehran),
            "۱۷ آذر ۱۴۰۵"
        );
        assert_eq!(jalali_day("nope", chrono_tz::Asia::Tehran), "");
    }

    #[test]
    fn numbers_and_money() {
        assert_eq!(fa_number(1_500_000), "۱٬۵۰۰٬۰۰۰");
        assert_eq!(fa_number(12), "۱۲");
        assert_eq!(toman(1_500_000), "۱۵۰٬۰۰۰ تومان");
        assert_eq!(bytes_label(10_000_000_000), "۱۰ گیگابایت");
        assert_eq!(bytes_label(1_500), "۱٬۵۰۰ بایت");
    }

    #[test]
    fn quota_lines_name_known_keys() {
        let q = Quotas(
            [
                ("storage_bytes".to_owned(), 2_000_000_000),
                ("seats".to_owned(), 3),
            ]
            .into(),
        );
        assert_eq!(quota_lines(&q), ["seats: ۳", "فضای ذخیره: ۲ گیگابایت"]);
    }
}
