//! Fleet: the sites we build and keep for customers (which host, which
//! domain, which brand), the latest status each host agent reported, and
//! the requests for new sites. A customer site is plain business data. The
//! report table is module-owned SQL written by the control room's poller
//! through [`FleetStore`].
//!
//! A [`SiteRequest`] holds personal data (the phone number, the business
//! name and city): it has a retention rule and an erase command like a
//! lead, and its event log carries only the non-personal fields. Its life:
//! `fleet.site.request` → `requested`; the founder's `fleet.site.accept` →
//! `accepted` with a job id; the control room's job follower (in the
//! server) posts the job to the host, follows it to `ready` and sends the
//! owner's one-time setup link by SMS, never storing it (`link_failed` when
//! the SMS cannot go). `fleet.site.suspend` / `fleet.site.resume` do the
//! same for a built site. `fleet.site.relink` sends a `link_failed` owner a
//! new link (`relinking`), optionally to a corrected number.

mod request;
mod store;

pub use request::{Accept, RELINKS_PER_DAY, Relink, RequestSite, Resume, Suspend};
pub use store::{FleetStore, HostRow, RequestRow, SETUP, SqliteFleetStore, active_requests};

use karb_core::sdk::{Entity, Module, ModuleBuilder, Value};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Which brand the customer bought through.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = ["کاربافت", "هوشکار", "ای‌آی‌اتوبیز"]))]
pub enum Brand {
    #[default]
    Karbaft,
    Houshkar,
    Aiautobiz,
}

/// A site we run for a customer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["site_id", "host_id", "business_id", "brand", "domain", "notes"],
    "x-icon" = "database",
    "x-section" = "audience",
    "x-description" = "سایت‌هایی که برای مشتری‌ها می‌سازیم و نگه می‌داریم، با سرور و دامنهٔ هر کدام."
))]
pub struct CustomerSite {
    #[schemars(
        length(min = 1, max = 100),
        extend("x-label" = "شناسهٔ سایت", "x-widget" = "text", "x-hint" = "همان شناسهٔ karb-ctl")
    )]
    pub site_id: String,
    #[schemars(length(min = 1, max = 100), extend("x-label" = "سرور", "x-widget" = "text"))]
    pub host_id: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "کسب‌وکار", "x-ref" = "crm_business"))]
    pub business_id: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "برند"))]
    pub brand: Brand,
    #[schemars(length(min = 1, max = 253), extend("x-label" = "دامنه", "x-widget" = "text"))]
    pub domain: String,
    #[serde(default)]
    #[schemars(length(max = 4000), extend("x-label" = "یادداشت", "x-widget" = "textarea"))]
    pub notes: Option<String>,
}

impl Entity for CustomerSite {
    const TYPE: &'static str = "fleet_customer_site";
    const LABEL: &'static str = "سایت مشتری";
    const LABEL_PLURAL: &'static str = "سایت‌های مشتری";
    const TITLE_FIELD: &'static str = "domain";
    const AUDIT_VALUES: &'static [&'static str] = &[
        "site_id",
        "host_id",
        "business_id",
        "brand",
        "domain",
        "notes",
    ];
}

/// Where a site request is. `suspending`, `resuming` and `relinking` are
/// the lifecycle jobs in flight.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(
    inline,
    extend("x-labels" = [
        "در انتظار تأیید", "تأیید شد", "در حال ساخت", "آماده", "ناموفق",
        "پیوند نرسید", "در حال توقف", "متوقف", "در حال ادامه",
        "در حال ارسال دوبارهٔ پیوند"
    ])
)]
pub enum RequestState {
    #[default]
    Requested,
    Accepted,
    Provisioning,
    Ready,
    Failed,
    LinkFailed,
    Suspending,
    Suspended,
    Resuming,
    Relinking,
}

impl RequestState {
    /// A host job is in flight: the follower asks the host about it.
    pub fn in_flight(self) -> bool {
        matches!(
            self,
            RequestState::Accepted
                | RequestState::Provisioning
                | RequestState::Suspending
                | RequestState::Resuming
                | RequestState::Relinking
        )
    }
}

/// A request for a new site on one of our hosts (a demo or a trial).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["site", "pack", "release", "business_name", "city", "phone", "consent",
                 "host_id", "state", "failed_step", "link_error"],
    "x-icon" = "clock",
    "x-section" = "audience",
    "x-description" = "درخواست‌های ساخت سایت تازه، از ثبت تا آماده شدن، با شمارهٔ صاحب کسب‌وکار."
))]
pub struct SiteRequest {
    #[schemars(
        length(min = 3, max = 31),
        extend("x-label" = "نام سایت", "x-widget" = "text", "x-hint" = "حروف کوچک انگلیسی، رقم و خط تیره؛ نشانی می‌شود <نام>.karbaft.ir")
    )]
    pub site: String,
    #[schemars(length(min = 2, max = 31), extend("x-label" = "بسته", "x-widget" = "text"))]
    pub pack: String,
    #[serde(default)]
    #[schemars(length(max = 32), extend("x-label" = "نسخه", "x-widget" = "text", "x-hint" = "خالی یعنی نسخهٔ پیش‌فرض سرور"))]
    pub release: Option<String>,
    #[schemars(length(min = 1, max = 100), extend("x-label" = "نام کسب‌وکار", "x-widget" = "text"))]
    pub business_name: String,
    #[schemars(length(min = 1, max = 100), extend("x-label" = "شهر", "x-widget" = "text"))]
    pub city: String,
    #[schemars(extend("x-label" = "موبایل صاحب کسب‌وکار", "x-widget" = "text", "x-type" = "phone"))]
    pub phone: String,
    /// The owner agreed to the terms and to being contacted about the site.
    #[serde(default)]
    #[schemars(extend("x-label" = "رضایت صاحب کسب‌وکار"))]
    pub consent: bool,
    #[schemars(length(min = 1, max = 100), extend("x-label" = "سرور", "x-widget" = "text"))]
    pub host_id: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "وضعیت"))]
    pub state: RequestState,
    /// The host job being followed; set by accept, suspend and resume.
    #[serde(default)]
    #[schemars(extend("x-label" = "شناسهٔ کار", "x-hidden" = true))]
    pub job_id: Option<String>,
    /// The host step that failed; the job stopped there and is not retried.
    #[serde(default)]
    #[schemars(length(max = 64), extend("x-label" = "مرحلهٔ ناموفق", "x-widget" = "text"))]
    pub failed_step: Option<String>,
    /// The setup link went out by SMS (the link itself is never kept).
    #[serde(default)]
    #[schemars(extend("x-label" = "پیوند فرستاده شد", "x-hidden" = true))]
    pub link_sent: bool,
    /// Why the setup link did not reach the owner, while `link_failed`: a
    /// code from [`LINK_ERRORS`], never a provider's message.
    #[serde(default)]
    #[schemars(length(max = 32), extend("x-label" = "دلیل نرسیدن پیوند", "x-widget" = "text"))]
    pub link_error: Option<String>,
    /// When a new link was asked for (`fleet.site.relink`), Unix seconds;
    /// the last few only, for the daily limit.
    #[serde(default)]
    #[schemars(extend("x-label" = "ارسال‌های دوباره", "x-hidden" = true))]
    pub relinked_at: Vec<i64>,
}

/// The values `SiteRequest::link_error` takes. The SMS could not go:
/// `invalid_recipient`, `quota`, `auth`, `unavailable` (the provider),
/// `no_sms` (none configured), `no_zone` (no address to link to). The host
/// did not issue a link: `no_token` (built, but no token came back),
/// `unsupported` (the host has no relink verb), `refused` (the host refused
/// the job, e.g. its daily limit), `host` (the job failed there).
pub const LINK_ERRORS: &[&str] = &[
    "invalid_recipient",
    "quota",
    "auth",
    "unavailable",
    "no_sms",
    "no_zone",
    "no_token",
    "unsupported",
    "refused",
    "host",
];

/// Single line, at most [`karb_fleet_proto::MAX_FREE_TEXT`] characters.
fn one_line(s: &str) -> bool {
    !s.trim().is_empty()
        && s.chars().count() <= karb_fleet_proto::MAX_FREE_TEXT
        && !s.chars().any(char::is_control)
}

impl Entity for SiteRequest {
    const TYPE: &'static str = "fleet_site_request";
    const LABEL: &'static str = "درخواست سایت";
    const LABEL_PLURAL: &'static str = "درخواست‌های سایت";
    const TITLE_FIELD: &'static str = "site";
    /// Kept a year after the last change, then purged (personal data).
    const RETENTION_DAYS: Option<u32> = Some(365);
    const RETENTION_WHERE: Option<&'static str> = Some("t.updated_at < ?1");
    // phone, business_name and city are personal data: never logged (K6).
    const AUDIT_VALUES: &'static [&'static str] = &[
        "site",
        "pack",
        "release",
        "host_id",
        "state",
        "job_id",
        "failed_step",
        "link_sent",
        "link_error",
        "relinked_at",
    ];

    fn check(data: &Value) -> Vec<(String, String)> {
        use karb_fleet_proto::{valid_job_id, valid_pack, valid_release, valid_site};
        let s = |k: &str| data[k].as_str().unwrap_or_default();
        let mut errors = Vec::new();
        let mut bad = |ok: bool, field: &str, code: &str| {
            if !ok {
                errors.push((format!("/{field}"), code.to_owned()));
            }
        };
        bad(valid_site(s("site")), "site", "pattern");
        bad(valid_pack(s("pack")), "pack", "pattern");
        bad(
            data["release"].as_str().is_none_or(valid_release),
            "release",
            "pattern",
        );
        bad(one_line(s("business_name")), "business_name", "pattern");
        bad(one_line(s("city")), "city", "pattern");
        bad(data["consent"] == true, "consent", "consent");
        bad(
            data["job_id"].as_str().is_none_or(valid_job_id),
            "job_id",
            "pattern",
        );
        bad(
            data["link_error"]
                .as_str()
                .is_none_or(|e| LINK_ERRORS.contains(&e)),
            "link_error",
            "pattern",
        );
        errors
    }
}

pub struct Fleet;

impl Module for Fleet {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<CustomerSite>();
        m.entity::<SiteRequest>();
        m.setup(store::SETUP);
        m.command_with(|db| RequestSite { db });
        m.command_with(|db| Accept { db });
        m.command_with(|db| Suspend { db });
        m.command_with(|db| Resume { db });
        m.command_with(|db| Relink { db });
    }
}

#[cfg(test)]
mod tests;
