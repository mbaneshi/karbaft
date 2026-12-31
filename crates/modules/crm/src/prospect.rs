//! The client loop's filing step: one found business, with what a look at
//! its own public site showed, becomes a business, a deal and a first
//! message that waits for a person (`crm.prospect.file`).
//!
//! The finder (`tools/lead-scout`) does the finding and the looking; this
//! command only files. It never sends: the message is an ordinary outreach
//! draft, so it waits in the inbox and goes through `crm.outreach.approve`
//! with every rule that command runs. A business is drafted at most once,
//! and never after it was contacted, said no, or moved into talks. The
//! finding in the message is one of this file's fixed sentences, chosen by
//! the audit's flags: no text from the looked-at site is stored or sent.

use crate::outreach::{SQL_BUSINESS, create_draft, fetch, no_visitors, other};
use crate::rows;
use crate::said_no::business_said_no;
use crate::{
    Activity, Business, Opportunity, OutreachChannel, OutreachDraft, Priority, Source, Stage,
    Verification,
};
use chrono::{DateTime, Duration, Utc};
use karb_core::sdk::to_db;
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Entity, FieldErrors, Find, Records, SqliteConnection,
    Tx, Value, async_trait, json, sqlx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What the look at the site ended with (the finder's own words).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(
    inline,
    extend("x-labels" = ["بررسی شد", "سایت ندارد", "باز نشد", "اجازهٔ بررسی نداد", "صفحهٔ وب نبود"])
)]
pub enum AuditStatus {
    #[default]
    Ok,
    NoSite,
    Error,
    RobotsDisallowed,
    NotHtml,
}

/// One look at a business's own public site. Flags only: nothing a person
/// wrote on the site is kept.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["business", "status", "https", "mobile", "booking", "contact", "score", "checked_at"],
    "x-icon" = "list-checks",
    "x-section" = "audience",
    "x-description" = "نتیجهٔ هر بار بررسی سایت یک کسب‌وکار: امن است، روی گوشی درست است، می‌شود نوبت گرفت یا پرسید."
))]
pub struct SiteAudit {
    #[schemars(extend("x-label" = "کسب‌وکار", "x-ref" = "crm_business"))]
    pub business: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "نتیجه"))]
    pub status: AuditStatus,
    #[serde(default)]
    #[schemars(extend("x-label" = "اتصال امن"))]
    pub https: bool,
    #[serde(default)]
    #[schemars(extend("x-label" = "آمادهٔ گوشی"))]
    pub mobile: bool,
    #[serde(default)]
    #[schemars(extend("x-label" = "نوبت‌گیری آنلاین"))]
    pub booking: bool,
    #[serde(default)]
    #[schemars(extend("x-label" = "راه تماس یا پرسش"))]
    pub contact: bool,
    #[schemars(range(min = 0, max = 100), extend("x-label" = "امتیاز"))]
    pub score: i64,
    #[schemars(extend("x-label" = "زمان بررسی", "x-widget" = "datetime"))]
    pub checked_at: String,
    /// The address that was looked at, to tell when the business's site has
    /// changed since. Never edited by hand.
    #[serde(default)]
    #[schemars(extend("x-label" = "نشانی بررسی‌شده", "x-hidden" = true))]
    pub site: String,
}

impl Entity for SiteAudit {
    const TYPE: &'static str = "crm_site_audit";
    const LABEL: &'static str = "بررسی سایت";
    const LABEL_PLURAL: &'static str = "بررسی‌های سایت";
    const TITLE_FIELD: &'static str = "checked_at";
    /// An old look says nothing about the site today.
    const RETENTION_DAYS: Option<u32> = Some(365);
    /// Flags about a public site: nothing personal.
    const AUDIT_VALUES: &'static [&'static str] = &[
        "business",
        "status",
        "https",
        "mobile",
        "booking",
        "contact",
        "score",
        "checked_at",
        "site",
    ];
}

/// The business as the finder read it at its source.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct FoundBusiness {
    pub name: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub city: String,
    #[serde(default)]
    pub district: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub website: String,
    /// The business's public landline, never a person's number.
    #[serde(default)]
    pub phone: String,
    pub source: Source,
    /// The stable id at the source: the same value is the same business.
    pub source_ref: String,
    #[serde(default)]
    pub collected_at: Option<String>,
    /// When a person checked the business at its source; with it the
    /// business is filed as verified.
    #[serde(default)]
    pub verified_at: Option<String>,
    #[serde(default)]
    pub usage_restrictions: String,
}

/// What the person who qualified the prospect wrote down for the deal.
/// Every field is optional; on a deal that exists, only empty fields are
/// filled.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlanInput {
    #[serde(default)]
    pub observed_problems: String,
    #[serde(default)]
    pub recommended_solution: String,
    /// Estimated delivery effort in working days, 0 to 365.
    #[serde(default)]
    pub effort_days: Option<i64>,
    /// Whole rials.
    #[serde(default)]
    pub estimated_value_rial: Option<i64>,
    #[serde(default)]
    pub priority: Option<Priority>,
    #[serde(default)]
    pub next_action: String,
    #[serde(default)]
    pub next_follow_up: Option<String>,
    /// The username of the person who works the deal.
    #[serde(default)]
    pub owner: String,
}

impl PlanInput {
    fn check(&self) -> Result<(), CommandError> {
        if self.effort_days.is_some_and(|d| !(0..=365).contains(&d)) {
            return Err(invalid("plan.effort_days", "must be 0 to 365"));
        }
        if self.estimated_value_rial.is_some_and(|v| v < 0) {
            return Err(invalid("plan.estimated_value_rial", "must not be negative"));
        }
        Ok(())
    }

    /// Writes each given value into a field of `deal` that is still empty;
    /// returns whether anything changed.
    fn fill(&self, deal: &mut Value) -> bool {
        let mut changed = false;
        let mut put = |key: &str, value: Value, empty: Value| {
            let given = !value.is_null() && value != json!("") && value != empty;
            let unset = deal
                .get(key)
                .is_none_or(|v| v.is_null() || *v == json!("") || *v == empty);
            if given && unset {
                deal[key] = value;
                changed = true;
            }
        };
        put(
            "observed_problems",
            json!(self.observed_problems.trim()),
            Value::Null,
        );
        put(
            "recommended_solution",
            json!(self.recommended_solution.trim()),
            Value::Null,
        );
        put("effort_days", json!(self.effort_days), Value::Null);
        put(
            "estimated_value_rial",
            json!(self.estimated_value_rial),
            Value::Null,
        );
        put("priority", json!(self.priority), json!(Priority::Normal));
        put("next_action", json!(self.next_action.trim()), Value::Null);
        put("next_follow_up", json!(self.next_follow_up), Value::Null);
        put("owner", json!(self.owner.trim()), Value::Null);
        changed
    }
}

/// What the look at the site showed. Every field is required and no other is
/// taken: a missing or misspelt one must never read as a fault of the business.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AuditInput {
    pub status: AuditStatus,
    pub https: bool,
    pub mobile: bool,
    pub booking: bool,
    pub contact: bool,
    pub checked_at: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ProspectInput {
    pub business: FoundBusiness,
    /// Absent when the business has no site, or its site was not looked at.
    #[serde(default)]
    pub audit: Option<AuditInput>,
    /// Which run found it, e.g. `scout:dental:shiraz`.
    #[serde(default)]
    pub campaign: String,
    /// The approved message asset the first message is written from; empty
    /// files the deal without a message.
    #[serde(default)]
    pub asset_tag: String,
    /// A business scoring below this gets a deal and no message.
    #[serde(default)]
    pub min_score: Option<i64>,
    /// The qualifier's notes for the deal.
    #[serde(default)]
    pub plan: Option<PlanInput>,
    /// Only update a business the site already has: one it does not have is
    /// skipped, so what a person erased does not come back.
    #[serde(default)]
    pub update_only: bool,
}

const DEFAULT_MIN_SCORE: i64 = 25;

/// How long a look says something about a site.
const MAX_LOOK_AGE_DAYS: i64 = 30;

/// Whether `at` is a time within the last [`MAX_LOOK_AGE_DAYS`] (a day of
/// clock difference into the future is allowed).
fn fresh(at: &str, now: DateTime<Utc>) -> bool {
    DateTime::parse_from_rfc3339(at.trim()).is_ok_and(|at| {
        let age = now.signed_duration_since(at);
        age <= Duration::days(MAX_LOOK_AGE_DAYS) && age >= -Duration::days(1)
    })
}

/// What one audit's flags lack, heaviest first.
fn findings(mobile: bool, booking: bool, https: bool, contact: bool) -> Vec<(&'static str, i64)> {
    [
        (!mobile, "no_mobile", 30),
        (!booking, "no_booking", 25),
        (!https, "no_https", 20),
        (!contact, "no_contact", 10),
    ]
    .into_iter()
    .filter_map(|(missing, code, weight)| missing.then_some((code, weight)))
    .collect()
}

/// What one audit means: the score (0 to 100, higher = more to offer), the
/// codes behind it and the status stored.
struct Reading {
    status: AuditStatus,
    score: Option<i64>,
    codes: Vec<&'static str>,
}

fn read(website: &str, audit: Option<&AuditInput>) -> Reading {
    let fixed = |status, score, code| Reading {
        status,
        score,
        codes: vec![code],
    };
    if website.trim().is_empty() {
        return fixed(AuditStatus::NoSite, Some(100), "no_site");
    }
    // The look is at a host's first page: an address below it was not looked at.
    if !is_front_page(website) {
        return fixed(AuditStatus::Ok, None, "not_checked");
    }
    let Some(a) = audit else {
        return fixed(AuditStatus::Ok, None, "not_checked");
    };
    match a.status {
        // "No site" about an address we hold: nothing was looked at.
        AuditStatus::NoSite => fixed(AuditStatus::Ok, None, "not_checked"),
        // A look that failed (a block, our own network), a site that asked
        // not to be read, or no page at all: nothing is known about the site.
        AuditStatus::Error | AuditStatus::RobotsDisallowed | AuditStatus::NotHtml => {
            fixed(a.status, None, "not_checked")
        }
        AuditStatus::Ok => {
            let found = findings(a.mobile, a.booking, a.https, a.contact);
            Reading {
                status: AuditStatus::Ok,
                score: Some(found.iter().map(|(_, w)| w).sum()),
                codes: found.into_iter().map(|(c, _)| c).collect(),
            }
        }
    }
}

/// Every code [`sentence`] knows.
const FINDING_CODES: [&str; 5] = [
    "no_site",
    "no_mobile",
    "no_booking",
    "no_https",
    "no_contact",
];

/// The one sentence the first message carries for a finding. Fixed text:
/// a draft never holds anything read from the site.
fn sentence(code: &str) -> Option<&'static str> {
    Some(match code {
        "no_site" => "نشانی سایتی از شما پیدا نکردیم",
        "no_mobile" => "صفحهٔ اول سایت شما برای نمایش روی گوشی تنظیم نشده است",
        "no_booking" => "در صفحهٔ اول سایت شما راهی برای گرفتن نوبت آنلاین ندیدیم",
        "no_https" => "صفحهٔ اول سایت شما اتصال امن (قفل مرورگر) ندارد",
        "no_contact" => "در صفحهٔ اول سایت شما راه روشنی برای تماس یا پرسش ندیدیم",
        _ => return None,
    })
}

// ---------------------------------------------------------------- matching

fn fold(s: &str) -> String {
    s.chars()
        .filter(|c| *c != '\u{200c}')
        .map(|c| match c {
            'ي' => 'ی',
            'ك' => 'ک',
            c => c,
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// The last ten digits (Persian and Arabic digits read as Latin).
fn phone_key(s: &str) -> String {
    let digits: Vec<char> = s
        .chars()
        .filter_map(|c| match c {
            '0'..='9' => Some(c),
            '۰'..='۹' => char::from_digit(c as u32 - '۰' as u32, 10),
            '٠'..='٩' => char::from_digit(c as u32 - '٠' as u32, 10),
            _ => None,
        })
        .collect();
    if digits.len() < 8 {
        return String::new();
    }
    digits[digits.len().saturating_sub(10)..].iter().collect()
}

/// What the command last wrote, to tell its own score from a person's.
fn scored_as(score: &Value, reason: &Value) -> String {
    format!("{score}|{}", reason.as_str().unwrap_or(""))
}

/// Whether `url` names a host's first page: no path and no query.
fn is_front_page(url: &str) -> bool {
    let rest = url.trim();
    let rest = rest.split_once("://").map_or(rest, |(_, r)| r);
    let rest = rest.split('#').next().unwrap_or("");
    !rest.contains('?') && rest.split_once('/').is_none_or(|(_, path)| path.is_empty())
}

fn host_of(url: &str) -> String {
    let rest = url.trim().to_lowercase();
    let rest = rest
        .strip_prefix("https://")
        .or_else(|| rest.strip_prefix("http://"))
        .unwrap_or(&rest);
    let host = rest.split(['/', '?', '#', ':']).next().unwrap_or("");
    host.strip_prefix("www.").unwrap_or(host).to_owned()
}

fn domain_key(url: &str) -> String {
    let rest = url.trim().to_lowercase();
    let rest = rest
        .strip_prefix("https://")
        .or_else(|| rest.strip_prefix("http://"))
        .unwrap_or(&rest);
    let host = rest.split(['/', '?', '#', ':']).next().unwrap_or("");
    let path = rest[host.len()..]
        .split('#')
        .next()
        .unwrap_or("")
        .trim_end_matches('/');
    let host = host.strip_prefix("www.").unwrap_or(host);
    // On a host many businesses share, only the path says whose page it is.
    match (shared_host(host), path) {
        (false, _) => host.to_owned(),
        (true, "") => String::new(),
        (true, path) => format!("{host}{path}"),
    }
}

/// Social pages, directories and site builders.
const SHARED_HOSTS: &[&str] = &[
    "instagram.com",
    "facebook.com",
    "t.me",
    "telegram.me",
    "wa.me",
    "ble.ir",
    "eitaa.com",
    "rubika.ir",
    "linkedin.com",
    "linktr.ee",
    "sites.google.com",
    "doctoreto.com",
    "paziresh24.com",
    "nobat.ir",
    "drsaina.com",
    "neshan.org",
    "balad.ir",
    "divar.ir",
    "sheypoor.com",
];

fn shared_host(host: &str) -> bool {
    SHARED_HOSTS
        .iter()
        .any(|s| host == *s || host.strip_suffix(s).is_some_and(|h| h.ends_with('.')))
}

/// A mobile number is a person's, not the business's: it is not stored.
/// Returns the numbers left and whether any was dropped.
fn business_phone(phone: &str) -> (String, bool) {
    let kept: Vec<&str> = phone
        .split([';', ',', '،', '/'])
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    let all = kept.len();
    let kept: Vec<&str> = kept.into_iter().filter(|p| !is_mobile(p)).collect();
    let dropped = kept.len() < all;
    (kept.join("; "), dropped)
}

/// Iranian mobiles are the ten digits that start with 9; area codes do not.
fn is_mobile(phone: &str) -> bool {
    let key = phone_key(phone);
    key.len() == 10 && key.starts_with('9')
}

/// `verified_at` counts only when it is a time.
fn checked_time(at: Option<&str>) -> Option<&str> {
    at.map(str::trim)
        .filter(|at| DateTime::parse_from_rfc3339(at).is_ok())
}

struct Keys {
    phone: String,
    domain: String,
    name_city: String,
}

fn keys(name: &str, city: &str, phone: &str, website: &str) -> Keys {
    let name = fold(name);
    Keys {
        phone: phone_key(phone),
        domain: domain_key(website),
        name_city: if name.is_empty() {
            String::new()
        } else {
            format!("{name}|{}", fold(city))
        },
    }
}

/// The stored business with this `source_ref`, or the `source_ref` of one
/// that shares a phone, a site or a name in the same city (a person decides
/// those: never merged, never filed twice).
enum Known {
    Same(String),
    Like(String),
    New,
}

/// What two records of one business share.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Seen {
    source_ref: Value,
    name: Value,
    city: Value,
    phone: Value,
    website: Value,
}

/// Oldest first, by id. Two reads, because only the business with the same
/// `source_ref` is wanted by id: every other one is read as [`Seen`] alone.
async fn known(records: &mut Records<'_>, b: &FoundBusiness) -> Result<Known, CommandError> {
    let oldest = Find::all().order_by("id");
    let same = oldest.clone().eq("source_ref", b.source_ref.as_str());
    let same = records.find(Business::TYPE, &same.limit(1)).await?;
    if let Some(id) = same.first().and_then(|row| row["id"].as_str()) {
        return Ok(Known::Same(id.to_owned()));
    }
    let mine = keys(&b.name, &b.city, &b.phone, &b.website);
    let shared = |a: &str, b: &str| !a.is_empty() && a == b;
    for v in rows::typed::<Seen>(records, Business::TYPE, &oldest).await? {
        let s = |v: &Value| v.as_str().unwrap_or("").to_owned();
        let theirs = keys(&s(&v.name), &s(&v.city), &s(&v.phone), &s(&v.website));
        if shared(&mine.phone, &theirs.phone)
            || shared(&mine.domain, &theirs.domain)
            || shared(&mine.name_city, &theirs.name_city)
        {
            return Ok(Known::Like(s(&v.source_ref)));
        }
    }
    Ok(Known::New)
}

// ---------------------------------------------------------------- the rule

/// The activities that say someone was in touch.
const CONTACT_KINDS: [&str; 5] = ["outreach_sent", "message", "call", "meeting", "reply"];

/// Whether an activity on one of these deals says someone was in touch.
async fn contacted(records: &mut Records<'_>, deals: &[String]) -> Result<bool, CommandError> {
    #[derive(Default, Deserialize)]
    #[serde(default)]
    struct Did {
        kind: Value,
    }
    for deal in deals {
        let of_deal = Find::all().eq("opportunity", deal.as_str());
        let did = rows::typed::<Did>(records, Activity::TYPE, &of_deal).await?;
        let touch = |d: &Did| d.kind.as_str().is_some_and(|k| CONTACT_KINDS.contains(&k));
        if did.iter().any(touch) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether a stage is one the finder may still write to.
fn untouched(stage: &str) -> bool {
    stage == "discovered" || stage == "qualified"
}

/// Why this business gets no first message, if anything says so. The order
/// is fixed: a "no" comes before everything else.
async fn no_draft(tx: &mut Tx, business: &str) -> Result<Option<&'static str>, CommandError> {
    let (biz, _) = rows::record(&mut tx.records(), Business::TYPE, business)
        .await?
        .ok_or(CommandError::EntityNotFound)?;
    if business_said_no(tx.conn(), business).await? {
        return Ok(Some("do_not_contact"));
    }
    let mut records = tx.records();
    let of_business = Find::all().eq("business", business);
    let mut ids = Vec::new();
    let mut in_talks = false;
    let mut drafted = !biz["first_draft_at"].as_str().unwrap_or("").is_empty();
    for mut row in records.find(Opportunity::TYPE, &of_business).await? {
        let deal = rows::data(&mut row)?;
        in_talks |= !untouched(rows::text_or(&deal["stage"], "discovered")?);
        // One first message per business, ever: the stamp on its deal
        // outlives a draft that was rejected and then erased.
        drafted |= !rows::text_or(&deal["first_draft_at"], "")?.is_empty();
        ids.push(row["id"].as_str().unwrap_or_default().to_owned());
    }
    if in_talks {
        return Ok(Some("already_in_talks"));
    }
    if contacted(&mut records, &ids).await? {
        return Ok(Some("already_contacted"));
    }
    for deal in &ids {
        let of_deal = Find::all().eq("opportunity", deal.as_str());
        drafted |= records.count(OutreachDraft::TYPE, &of_deal).await? > 0;
    }
    Ok(drafted.then_some("already_drafted"))
}

/// Writes `first_draft_at` on the deal and on the business, where it holds
/// none yet: deleting the deal leaves the business's.
async fn stamp_first_draft(
    tx: &mut Tx,
    ctx: &Ctx,
    business: &str,
    opportunity: &str,
) -> Result<(), CommandError> {
    let at = json!(to_db(ctx.clock.now()));
    for (kind, id) in [(Opportunity::TYPE, opportunity), (Business::TYPE, business)] {
        let (mut data, version) = rows::record(&mut tx.records(), kind, id)
            .await?
            .ok_or(CommandError::EntityNotFound)?;
        if data["first_draft_at"].as_str().unwrap_or("").is_empty() {
            data["first_draft_at"] = at.clone();
            tx.update(ctx, kind, id, data, version).await?;
        }
    }
    Ok(())
}

/// What the newest look says is the heaviest thing missing on the business's
/// site, if that look still speaks for it; else why it does not.
async fn latest_finding(
    conn: &mut SqliteConnection,
    business: &str,
    website: &str,
    now: DateTime<Utc>,
) -> Result<Result<Option<&'static str>, &'static str>, CommandError> {
    let look: Option<(String,)> = sqlx::query_as(
        "SELECT data FROM crm_crm_site_audit WHERE json_extract(data, '$.business') = ?
         ORDER BY json_extract(data, '$.checked_at') DESC, created_at DESC LIMIT 1",
    )
    .bind(business)
    .fetch_optional(conn)
    .await
    .map_err(other)?;
    let Some((look,)) = look else {
        return Ok(Err("look_stale"));
    };
    let look: Value = serde_json::from_str(&look).map_err(other)?;
    if !fresh(look["checked_at"].as_str().unwrap_or(""), now) {
        return Ok(Err("look_stale"));
    }
    let flag = |k: &str| look[k] == json!(true);
    Ok(Ok(if look["status"] == json!(AuditStatus::NoSite) {
        if !website.is_empty() {
            return Ok(Err("site_changed"));
        }
        Some("no_site")
    } else {
        let looked_at = look["site"].as_str().unwrap_or("");
        if website.is_empty() || !is_front_page(website) || domain_key(website) != looked_at {
            return Ok(Err("site_changed"));
        }
        findings(
            flag("mobile"),
            flag("booking"),
            flag("https"),
            flag("contact"),
        )
        .first()
        .map(|(code, _)| *code)
    }))
}

/// The sentence a message may say about the site today, if any.
pub(crate) async fn current_sentence(
    conn: &mut SqliteConnection,
    business: &str,
    website: &str,
    now: DateTime<Utc>,
) -> Result<Option<&'static str>, CommandError> {
    let code = latest_finding(conn, business, website.trim(), now).await?;
    Ok(code.ok().flatten().and_then(sentence))
}

/// Why a waiting message that carries a finding may no longer be approved,
/// read again at approval: the business or the look may have changed since.
/// `None` when the draft is not the client loop's and holds no finding.
pub(crate) async fn finding_refusal(
    conn: &mut SqliteConnection,
    business: &str,
    reason: &str,
    body: &str,
    now: DateTime<Utc>,
) -> Result<Option<&'static str>, CommandError> {
    let said: Vec<&str> = FINDING_CODES
        .into_iter()
        .filter(|code| sentence(code).is_some_and(|s| body.contains(s)))
        .collect();
    if reason != PROSPECT_REASON && said.is_empty() {
        return Ok(None);
    }
    let (biz, _) = fetch(conn, SQL_BUSINESS, business)
        .await?
        .ok_or(CommandError::EntityNotFound)?;
    if biz["verification"] == json!(Verification::Rejected) {
        return Ok(Some("business_rejected"));
    }
    let website = biz["website"].as_str().unwrap_or("").trim();
    let current = match latest_finding(conn, business, website, now).await? {
        Ok(current) => current,
        Err(code) => return Ok(Some(code)),
    };
    let holds = current.is_some() && said.iter().all(|code| Some(*code) == current);
    Ok((!holds).then_some("finding_changed"))
}

/// The address the approval card links to for a draft that carries a
/// finding: the business's website, only as a web address.
pub(crate) async fn finding_site(
    conn: &mut SqliteConnection,
    business: &str,
    reason: &str,
) -> Result<Option<String>, CommandError> {
    if reason != PROSPECT_REASON {
        return Ok(None);
    }
    let Some((biz, _)) = fetch(conn, SQL_BUSINESS, business).await? else {
        return Ok(None);
    };
    Ok(web_address(biz["website"].as_str().unwrap_or("")))
}

/// `website` as an http(s) link; `None` for anything else a person typed.
fn web_address(website: &str) -> Option<String> {
    let w = website.trim();
    let lower = w.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        Some(w.to_owned())
    } else if w.contains('.') && !w.contains(':') && !w.contains(char::is_whitespace) {
        Some(format!("https://{w}"))
    } else {
        None
    }
}

fn invalid(field: &str, why: &str) -> CommandError {
    CommandError::Invalid(FieldErrors::root("format", format!("{field} {why}")))
}

// ------------------------------------------------------------- the command

/// Files one found business. Returns `{outcome: filed|updated|skipped, …}`;
/// `draft` is `{id}`, `{skipped: code}` or `{refused: code}`.
pub struct FileProspect {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for FileProspect {
    const NAME: &'static str = "crm.prospect.file";
    const DESCRIPTION: &'static str = "File one found business with the audit of its public site: the business, a sales opportunity, the audit and its score, and a first message that waits for a person's approval. Sends nothing. The same business is filed once; one that was contacted, said no or is in talks gets no message.";
    const PERMISSION: &'static str = "crm:prospect";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = ProspectInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: ProspectInput) -> Result<Value, CommandError> {
        no_visitors(ctx, Self::NAME)?;
        file_one(&self.db, ctx, Self::NAME, input).await
    }
}

/// One run of the finder: its businesses, filed one by one, each in its own
/// transaction, so a run that stops half way keeps what it filed and the
/// next run skips those. Each is read on its own (as `crm.prospect.file`
/// reads it), so one that cannot be read or filed leaves the rest. The
/// answer holds counts and source ids, never a name or a number.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ImportInput {
    pub prospects: Vec<Value>,
}

pub struct ImportProspects {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for ImportProspects {
    const NAME: &'static str = "crm.import";
    const DESCRIPTION: &'static str = "File a batch of found businesses, each as crm.prospect.file would; answers with counts. Run by the operator from the server's console (karb data import).";
    const PERMISSION: &'static str = "crm:manage";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ImportInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: ImportInput) -> Result<Value, CommandError> {
        no_visitors(ctx, Self::NAME)?;
        let (mut filed, mut updated, mut skipped, mut drafted) = (0u32, 0u32, 0u32, 0u32);
        let mut mobiles = 0u32;
        let (mut failed, mut duplicates, mut refused) = (Vec::new(), Vec::new(), Vec::new());
        for record in input.prospects {
            let source = record["business"]["source_ref"]
                .as_str()
                .unwrap_or("")
                .to_owned();
            // Never the reader's own message: it quotes the value it met.
            let Ok(prospect) = serde_json::from_value::<ProspectInput>(record) else {
                failed.push(json!({"source_ref": source, "code": "unreadable"}));
                continue;
            };
            let out = match file_one(&self.db, ctx, Self::NAME, prospect).await {
                Ok(out) => out,
                Err(CommandError::Invalid(_)) => {
                    failed.push(json!({"source_ref": source, "code": "invalid"}));
                    continue;
                }
                Err(e) => return Err(e),
            };
            if out["mobile_dropped"] == true {
                mobiles += 1;
            }
            if out["reason"] == "possible_duplicate" {
                duplicates.push(json!({"source_ref": source, "like": out["like"]}));
            }
            if let Some(code) = out["draft"]["refused"].as_str() {
                refused.push(json!({"source_ref": source, "code": code}));
            }
            match out["outcome"].as_str() {
                Some("filed") => filed += 1,
                Some("updated") => updated += 1,
                _ => skipped += 1,
            }
            if out["draft"]["id"].is_string() {
                drafted += 1;
            }
        }
        Ok(
            json!({"filed": filed, "updated": updated, "skipped": skipped, "drafted": drafted,
                  "mobiles_dropped": mobiles, "failed": failed,
                  "possible_duplicates": duplicates, "refused": refused}),
        )
    }
}

async fn file_one(
    db: &Db,
    ctx: &Ctx,
    command: &'static str,
    input: ProspectInput,
) -> Result<Value, CommandError> {
    {
        let b = &input.business;
        if b.source_ref.trim().is_empty() {
            return Err(invalid(
                "source_ref",
                "must name the business at its source",
            ));
        }
        if b.name.trim().is_empty() {
            return Err(invalid("name", "must not be empty"));
        }
        if let Some(plan) = &input.plan {
            plan.check()?;
        }
        let verified_at = checked_time(b.verified_at.as_deref());
        let (phone, mobile_dropped) = business_phone(&b.phone);
        let now = to_db(ctx.clock.now());
        let mut tx = db.write(command).await?;

        let found = known(&mut tx.records(), b).await?;
        // For a business already filed, what is stored is the truth: a website
        // a person added wins, and one a person cleared does not come back.
        let stored_website = match &found {
            Known::Same(id) => rows::record(&mut tx.records(), Business::TYPE, id)
                .await?
                .map(|(data, _)| data["website"].as_str().unwrap_or("").trim().to_owned()),
            _ => None,
        };
        let cleared = stored_website.as_deref() == Some("") && !b.website.trim().is_empty();
        let website = stored_website
            .as_deref()
            .filter(|w| !w.is_empty())
            .unwrap_or(&b.website);
        // A look at some other address says nothing about this one, an old
        // look nothing about today, and a page on a shared host is not the
        // business's own site.
        let audit = input.audit.as_ref().filter(|a| {
            domain_key(website) == domain_key(&b.website)
                && !shared_host(&host_of(website))
                && fresh(&a.checked_at, ctx.clock.now())
        });
        let reading = if cleared {
            Reading {
                status: AuditStatus::Ok,
                score: None,
                codes: vec!["not_checked"],
            }
        } else {
            read(website, audit)
        };
        let site = domain_key(website);
        let reason = reading.codes.join(",");
        let mut score = reading.score;

        let (business, outcome) = match found {
            Known::Like(like) => {
                return Ok(
                    json!({"outcome": "skipped", "reason": "possible_duplicate", "like": like}),
                );
            }
            Known::Same(id) => {
                let (mut data, version) = rows::record(&mut tx.records(), Business::TYPE, &id)
                    .await?
                    .ok_or(CommandError::EntityNotFound)?;
                if data["verification"] == json!(Verification::Rejected) {
                    return Ok(json!({"outcome": "skipped", "reason": "rejected", "business": id}));
                }
                // Only the score moves, and only while it is this command's own:
                // a person's score and reason win.
                let ours = data["score"].is_null()
                    || data["scored_as"] == json!(scored_as(&data["score"], &data["score_reason"]));
                if reading.score.is_some()
                    && ours
                    && (data["score"] != json!(reading.score)
                        || data["score_reason"] != json!(reason))
                {
                    data["score"] = json!(reading.score);
                    data["score_reason"] = json!(reason);
                    data["scored_as"] = json!(scored_as(&data["score"], &data["score_reason"]));
                    tx.update(ctx, Business::TYPE, &id, data, version).await?;
                } else if reading.score.is_some() && !ours {
                    score = data["score"].as_i64();
                }
                (id, "updated")
            }
            Known::New if input.update_only => {
                return Ok(json!({"outcome": "skipped", "reason": "gone"}));
            }
            Known::New => {
                let (id, _) = tx
                    .create(
                        ctx,
                        Business::TYPE,
                        json!({"name": b.name.trim(), "category": b.category, "city": b.city,
                               "district": b.district, "address": b.address,
                               "website": b.website, "phone": phone, "source": b.source,
                               "source_ref": b.source_ref, "collected_at": b.collected_at,
                               "verification": if verified_at.is_some() { Verification::Verified } else { Verification::Unverified },
                               "verified_at": verified_at,
                               "usage_restrictions": b.usage_restrictions,
                               "score": reading.score, "score_reason": reason,
                               "scored_as": scored_as(&json!(reading.score), &json!(reason))}),
                    )
                    .await?;
                (id, "filed")
            }
        };

        // One deal per business; a business whose every deal is closed gets
        // no new one from the finder.
        let of_business = Find::all().eq("business", business.as_str());
        let mut deals: Vec<(String, String)> = Vec::new();
        for mut row in tx.records().find(Opportunity::TYPE, &of_business).await? {
            let deal = rows::data(&mut row)?;
            let stage = rows::text_or(&deal["stage"], "discovered")?.to_owned();
            deals.push((row["id"].as_str().unwrap_or_default().to_owned(), stage));
        }
        let opportunity = match deals.iter().find(|(_, stage)| untouched(stage)) {
            Some((id, _)) => {
                // A person's words stay: the plan fills only what is empty.
                if let Some(plan) = &input.plan {
                    let (mut data, version) =
                        rows::record(&mut tx.records(), Opportunity::TYPE, id)
                            .await?
                            .ok_or(CommandError::EntityNotFound)?;
                    if plan.fill(&mut data) {
                        tx.update(ctx, Opportunity::TYPE, id, data, version).await?;
                    }
                }
                Some(id.clone())
            }
            None if deals.is_empty() => {
                // Qualified is what the founder defined it as: a person
                // checked the business and wrote what we would build.
                let qualified = verified_at.is_some()
                    && input
                        .plan
                        .as_ref()
                        .is_some_and(|p| !p.recommended_solution.trim().is_empty());
                let stage = if qualified {
                    Stage::Qualified
                } else {
                    Stage::Discovered
                };
                let mut data = json!({"business": business, "title": format!("سایت برای {}", b.name.trim()),
                               "stage": stage, "source_campaign": input.campaign});
                if let Some(plan) = &input.plan {
                    plan.fill(&mut data);
                }
                let (id, _) = tx.create(ctx, Opportunity::TYPE, data).await?;
                Some(id)
            }
            None => None,
        };

        // The same look is stored once; "no site" is stored once, not per run.
        let checked_at = audit.map_or(now, |a| a.checked_at.clone());
        if let Some(score) = reading.score {
            let of_business = Find::all().eq("business", business.as_str());
            let same = match audit {
                Some(_) => of_business.eq("checked_at", checked_at.as_str()),
                // Stored once while it is fresh, so an old one is renewed.
                None => of_business.eq("status", "no_site").ge(
                    "checked_at",
                    to_db(ctx.clock.now() - Duration::days(MAX_LOOK_AGE_DAYS)),
                ),
            };
            let seen = tx.records().count(SiteAudit::TYPE, &same).await?;
            if seen == 0 {
                let a = audit;
                tx.create(
                    ctx,
                    SiteAudit::TYPE,
                    json!({"business": business, "status": reading.status,
                           "https": a.is_some_and(|a| a.https), "mobile": a.is_some_and(|a| a.mobile),
                           "booking": a.is_some_and(|a| a.booking),
                           "contact": a.is_some_and(|a| a.contact),
                           "score": score, "checked_at": checked_at, "site": site}),
                )
                .await?;
            }
        }

        let min = input.min_score.unwrap_or(DEFAULT_MIN_SCORE);
        let finding = reading.codes.first().and_then(|c| sentence(c));
        let skip = |code: &str| json!({ "skipped": code });
        let draft = if let Some(code) = no_draft(&mut tx, &business).await? {
            skip(code)
        } else if reading.score.is_none() {
            skip("not_audited")
        } else if score < Some(min) {
            skip("low_score")
        } else if input.asset_tag.trim().is_empty() {
            skip("no_message")
        } else if let (Some(opportunity), Some(finding)) = (&opportunity, finding) {
            // By hand: slice 1 holds no person's number, so there is nothing
            // a channel could send to. A refusal writes nothing.
            let made = create_draft(
                &mut tx,
                ctx,
                opportunity,
                input.asset_tag.trim(),
                OutreachChannel::Manual,
                None,
                PROSPECT_REASON,
                Some(finding),
            )
            .await?;
            if made["id"].is_string() {
                stamp_first_draft(&mut tx, ctx, &business, opportunity).await?;
            }
            made
        } else {
            skip("already_in_talks")
        };
        tx.commit().await?;
        Ok(
            json!({"outcome": outcome, "business": business, "opportunity": opportunity,
                  "score": score, "draft": draft, "mobile_dropped": mobile_dropped}),
        )
    }
}

/// The `reason` on a draft this command wrote.
pub const PROSPECT_REASON: &str = "prospect";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_fold_what_differs_only_in_writing() {
        assert_eq!(phone_key("+98 71 3230-0001"), "7132300001");
        assert_eq!(phone_key("۰۷۱۳۲۳۰۰۰۰۱"), "7132300001");
        assert_eq!(phone_key("123"), "");
        assert_eq!(
            domain_key("http://WWW.Example.ir/contact?x=1"),
            "example.ir"
        );
        assert_eq!(domain_key(""), "");
        assert_eq!(fold(" كلينيک  دندان‌پزشکی "), fold("کلینیک دندانپزشکی"));
    }

    #[test]
    fn every_code_a_message_can_lead_with_has_a_sentence() {
        for code in FINDING_CODES {
            assert!(sentence(code).is_some(), "{code}");
        }
        assert!(sentence("not_checked").is_none());
    }

    #[test]
    fn a_sentence_about_the_site_says_only_its_first_page_was_looked_at() {
        for code in FINDING_CODES.into_iter().filter(|c| *c != "no_site") {
            assert!(sentence(code).unwrap().contains("صفحهٔ اول"), "{code}");
        }
    }

    #[test]
    fn only_a_web_address_is_linked() {
        assert_eq!(web_address("a.ir").as_deref(), Some("https://a.ir"));
        assert_eq!(web_address("http://a.ir/").as_deref(), Some("http://a.ir/"));
        for no in [
            "",
            "javascript:alert(1)",
            "data:text/html,x",
            "tel:123",
            "a site",
        ] {
            assert_eq!(web_address(no), None, "{no}");
        }
    }
}
