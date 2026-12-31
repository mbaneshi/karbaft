//! Plans on the public site (#92): `GET /plans` lists what the site sells,
//! `POST /plans/{slug}/buy` opens a checkout and sends the payer to the
//! gateway, `GET /plans/receipt/{id}` is the payer's receipt (where the
//! gateway callback lands them).
//!
//! **Who is buying.** The customer signed in to the site (#91). Without
//! `[end_users]` nobody is signed in: the page lists plans, and checkout
//! refuses.
//!
//! The page links to sign-in (returning to `/plans`) and to the site's
//! `terms` and `refund` pages when those are published.

use crate::live::Live;
use async_trait::async_trait;
use chrono::{DateTime, Datelike};
use karb_core::sdk::{Address, Answer, Refuse, Who};
use karb_core::{
    address::{Method, Takes},
    auth::Actor,
    clock::Clock,
    command::{CommandError, FieldErrors},
    ctx::Ctx,
    ids::IdGen,
    payment::Payments,
    plans::{self, Plan, Purchase, PurchaseStatus, Quotas, quota},
};
use serde_json::{Value, json};
use std::sync::{Arc, OnceLock};

/// What the plan pages are given by the server.
#[derive(Clone)]
pub struct Host {
    pub pool: sqlx::SqlitePool,
    pub payments: Payments,
    /// Set once the languages are read, before the first request.
    pub live: Arc<OnceLock<Arc<Live>>>,
    /// Whether customers can sign in here.
    pub sign_in: bool,
    pub tz: chrono_tz::Tz,
    pub clock: Arc<dyn Clock>,
    pub ids: Arc<dyn IdGen>,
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
    json!({
        "slug": p.slug,
        "name": p.name,
        "description": p.description,
        "price": toman(p.price_rial),
        "duration": format!("{} روز", fa_number(p.duration_days)),
        "quotas": quota_lines(&p.quotas),
    })
}

// ------------------------------------------------------------- pages

/// The right a signed-in customer buys and reads receipts with.
const BUYS: &str = "plans:buy";

/// Checkouts from one address: each one calls the gateway.
const CHECKOUTS: &str = "plans.checkout";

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
    json!({
        "id": p.id,
        "receipt_no": p.receipt_no.map(fa_number),
        "plan_name": p.plan_name,
        "amount": toman(p.amount_rial),
        "status": p.status,
        "status_label": status_label(p.status),
        "at": jalali_day(&p.at, tz),
        "paid_at": day(&p.paid_at),
        "ref_number": p.ref_number.as_deref().map(fa_digits),
        "starts_at": day(&p.starts_at),
        "expires_at": day(&p.expires_at),
        "refund": p.refund_rial.map(toman),
        "refunded_at": day(&p.refunded_at),
        "quotas": quota_lines(&p.quotas),
    })
}

fn page(status: u16, template: &'static str, data: Value) -> Answer {
    Answer::Page {
        status,
        template,
        data,
        path: "/plans",
    }
}

fn said(code: &str, title: &str, message: &str) -> Value {
    json!({ "code": code, "title": title, "message": message })
}

fn notice(status: u16, code: &str, title: &str, message: &str) -> Answer {
    page(status, "notice.html", said(code, title, message))
}

impl Host {
    /// The words of the plan pages are Persian so far: a Portuguese site does
    /// not serve them. One place, for the list, the purchase and the receipt.
    fn persian_words_only(&self) -> Result<(), Refuse> {
        let pt = karb_core::text::Lang::Pt;
        match self.live.get().is_some_and(|live| live.base() == pt) {
            true => Err(Refuse::NotFound),
            false => Ok(()),
        }
    }

    /// Paths of the published purchase-terms and refund pages, when the site
    /// has them (pages with the slugs `terms` and `refund`).
    async fn policy_links(&self) -> (Option<&'static str>, Option<&'static str>) {
        let has = |slug: &'static str| async move {
            let found = crate::public::published_page(&self.pool, slug).await;
            found.ok().flatten().is_some()
        };
        (
            has("terms").await.then_some("/terms"),
            has("refund").await.then_some("/refund"),
        )
    }
}

/// `GET /plans`.
struct List(Host);

#[async_trait]
impl Address for List {
    fn path(&self) -> &'static str {
        "/plans"
    }
    fn who(&self) -> Who {
        Who::MaybeMember(BUYS)
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let host = &self.0;
        host.persian_words_only()?;
        let items = plans::list_plans(&host.pool, false).await.map_err(failed)?;
        let items: Vec<Value> = items.iter().map(plan_ctx).collect();
        let (terms, refund) = host.policy_links().await;
        let data = json!({
            "plans": items,
            "signed_in": req.member().is_some(),
            "can_pay": host.payments.has_provider(),
            "sign_in": host.sign_in,
            "terms": terms,
            "refund": refund,
        });
        Ok(page(200, "plans.html", data))
    }
}

/// `POST /plans/{slug}/buy`.
struct Buy(Host);

#[async_trait]
impl Address for Buy {
    fn path(&self) -> &'static str {
        "/plans/{slug}/buy"
    }
    fn who(&self) -> Who {
        Who::MaybeMember(BUYS)
    }
    fn method(&self) -> Method {
        Method::Post
    }
    fn leaves_site(&self) -> bool {
        true
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let host = &self.0;
        host.persian_words_only()?;
        let Some(subject) = req.member() else {
            return Ok(notice(
                401,
                "plans.sign_in",
                "ابتدا وارد شوید",
                "برای خرید طرح ابتدا وارد حساب خود شوید.",
            ));
        };
        match req.limit(&[(CHECKOUTS, req.caller())]) {
            // The uses stay counted.
            Ok(_) => {}
            Err(Refuse::Full(wait)) => {
                let data = said(
                    "plans.rate_limited",
                    "تلاش‌ها زیاد بود",
                    "تلاش‌ها زیاد بود؛ چند دقیقه بعد دوباره امتحان کنید.",
                );
                return Err(Refuse::FullPage {
                    wait,
                    template: "notice.html",
                    data,
                });
            }
            Err(other) => return Err(other),
        }
        let ctx = Ctx {
            lang: None,
            actor: Actor::visitor(vec![]),
            clock: host.clock.clone(),
            ids: host.ids.clone(),
            cause: Some("plans:checkout".into()),
        };
        let slug = req.param("slug");
        match plans::checkout(&host.payments, &host.pool, &ctx, subject, slug).await {
            Ok(start) => Ok(Answer::Leave(start.redirect_url)),
            Err(CommandError::NotFound(_)) => Ok(notice(
                404,
                "plans.not_found",
                "این طرح در دسترس نیست",
                "این طرح دیگر فروخته نمی‌شود یا وجود ندارد.",
            )),
            Err(CommandError::CapabilityMissing(_) | CommandError::PaymentUnavailable) => {
                Ok(notice(
                    503,
                    "payment.unavailable",
                    "درگاه پرداخت در دسترس نیست",
                    "اکنون امکان پرداخت نیست؛ مبلغی کسر نشده است. کمی بعد دوباره امتحان کنید.",
                ))
            }
            Err(e) => {
                tracing::warn!(error = %e, "checkout failed");
                Err(Refuse::Failed(e.to_string()))
            }
        }
    }
}

/// `GET /plans/receipt/{id}`. Only the customer who bought it sees a receipt;
/// anyone else, signed in or not, gets the same 404.
struct Receipt(Host);

#[async_trait]
impl Address for Receipt {
    fn path(&self) -> &'static str {
        "/plans/receipt/{id}"
    }
    fn who(&self) -> Who {
        Who::MaybeMember(BUYS)
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        let host = &self.0;
        host.persian_words_only()?;
        let found = plans::purchase(&host.pool, req.param("id")).await;
        let found = found.map_err(failed)?;
        let theirs = |p: &Purchase| req.member() == Some(p.subject_id.as_str());
        let Some(p) = found.filter(theirs) else {
            return Ok(notice(
                404,
                "plans.receipt_not_found",
                "رسید پیدا نشد",
                "این رسید وجود ندارد یا برای حساب شما نیست.",
            ));
        };
        let pay = req.query.get("pay").map(String::as_str);
        let (terms, refund) = host.policy_links().await;
        let data = json!({
            "receipt": receipt_ctx(&p, host.tz),
            "message": pay.and_then(pay_message),
            "ok": pay == Some("ok"),
            "terms": terms,
            "refund": refund,
        });
        Ok(page(200, "receipt.html", data))
    }
}

/// The public pages, saving a plan, and giving a purchase back.
pub(crate) fn register(m: &mut karb_core::module::ModuleBuilder, host: &Host) {
    let pool = &host.pool;
    m.limit(CHECKOUTS, 10, std::time::Duration::from_secs(600));
    m.address(List(host.clone()));
    m.address(Buy(host.clone()));
    m.address(Receipt(host.clone()));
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
