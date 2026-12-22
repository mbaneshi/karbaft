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
//! same for a built site.

mod request;
mod store;

pub use request::{Accept, RequestSite, Resume, Suspend};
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

/// Where a site request is. `suspending` and `resuming` are the two
/// lifecycle jobs in flight.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(
    inline,
    extend("x-labels" = [
        "در انتظار تأیید", "تأیید شد", "در حال ساخت", "آماده", "ناموفق",
        "پیوند نرسید", "در حال توقف", "متوقف", "در حال ادامه"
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
        )
    }
}

/// A request for a new site on one of our hosts (a demo or a trial).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["site", "pack", "look", "release", "business_name", "city", "public_phone",
        "public_mobile", "address", "map_link", "instagram", "hours", "tagline", "phone", "consent",
                 "host_id", "state", "failed_step"],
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
    /// What the site prints about the business (RFC §10.9): each optional,
    /// one line, in the form `karb pack apply --vars` takes. `public_phone`
    /// and `public_mobile` are the numbers visitors call; neither is the
    /// owner's own mobile, `phone` below, which only receives the setup link.
    #[serde(default)]
    #[schemars(length(max = 20), extend("x-label" = "تلفن ثابت روی سایت", "x-widget" = "text"))]
    pub public_phone: Option<String>,
    #[serde(default)]
    #[schemars(length(max = 20), extend("x-label" = "موبایل روی سایت", "x-widget" = "text"))]
    pub public_mobile: Option<String>,
    #[serde(default)]
    #[schemars(length(max = 200), extend("x-label" = "نشانی", "x-widget" = "text"))]
    pub address: Option<String>,
    #[serde(default)]
    #[schemars(length(max = 300), extend("x-label" = "پیوند نقشه", "x-widget" = "text"))]
    pub map_link: Option<String>,
    #[serde(default)]
    #[schemars(length(max = 100), extend("x-label" = "اینستاگرام", "x-widget" = "text"))]
    pub instagram: Option<String>,
    #[serde(default)]
    #[schemars(length(max = 80), extend("x-label" = "ساعت کاری", "x-widget" = "text"))]
    pub hours: Option<String>,
    #[serde(default)]
    #[schemars(length(max = 100), extend("x-label" = "شعار", "x-widget" = "text"))]
    pub tagline: Option<String>,
    /// One of the pack's looks, by id, or `default` for the pack as
    /// written; none = picked from the site's name ([`look_to_build`]).
    #[serde(default)]
    #[schemars(length(max = 31), extend("x-label" = "ظاهر", "x-widget" = "text"))]
    pub look: Option<String>,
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
}

/// The request's fields that hold a detail, with the key each has in a
/// pack's vars file (`karb_fleet_proto::DETAIL_KEYS`).
pub const DETAIL_FIELDS: &[(&str, &str)] = &[
    ("public_phone", "phone"),
    ("public_mobile", "mobile"),
    ("address", "address"),
    ("map_link", "map_link"),
    ("instagram", "instagram"),
    ("hours", "hours"),
    ("tagline", "tagline"),
];

/// The looks each pack of this repository offers besides the pack as
/// written: what `karb pack directions` lists for it. A test keeps this in
/// step with `packs/`.
pub const PACK_LOOKS: &[(&str, &[&str])] = &[
    ("dental", &["calm", "warm"]),
    ("dental-leads", &["calm", "warm"]),
    ("engineering", &["blueprint", "earth"]),
    ("handicrafts", &[]),
    ("law-office", &[]),
    ("mobile-shop", &[]),
    ("professional", &[]),
    ("restaurant", &[]),
    ("salon", &[]),
];

/// Whether `look` can be asked for with `pack`. A pack this table does not
/// know (one of the host's own) is left to the host, which asks the pack
/// itself before it builds anything.
pub fn look_offered(pack: &str, look: &str) -> bool {
    PACK_LOOKS
        .iter()
        .find(|(p, _)| *p == pack)
        .is_none_or(|(_, looks)| looks.contains(&look))
}

/// The request's word for "the pack as written": a choice, unlike no look.
pub const LOOK_AS_WRITTEN: &str = "default";

/// The look a site is built with. A look that was chosen is kept
/// (`default` is the pack as written: none). With no choice, one is picked
/// from the site's name among the pack as written and its looks, so two
/// businesses of one trade differ without anyone choosing; the same name
/// always gives the same look. A pack with no looks, or one this table does
/// not know, is built as written.
pub fn look_to_build(pack: &str, site: &str, chosen: Option<&str>) -> Option<String> {
    match chosen {
        Some(LOOK_AS_WRITTEN) => None,
        Some(look) => Some(look.to_owned()),
        None => {
            let looks = PACK_LOOKS.iter().find(|(p, _)| *p == pack)?.1;
            // FNV-1a: fixed by its definition, so a release never moves a site's look.
            let hash = site.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
                (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
            });
            let pick = (hash % (looks.len() as u64 + 1)) as usize;
            pick.checked_sub(1).map(|i| looks[i].to_owned())
        }
    }
}

impl SiteRequest {
    /// The details as a host takes them.
    pub fn details(&self) -> karb_fleet_proto::ClientDetails {
        karb_fleet_proto::ClientDetails {
            phone: self.public_phone.clone(),
            mobile: self.public_mobile.clone(),
            address: self.address.clone(),
            map_link: self.map_link.clone(),
            instagram: self.instagram.clone(),
            hours: self.hours.clone(),
            tagline: self.tagline.clone(),
        }
    }
}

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
        for (field, key) in DETAIL_FIELDS {
            bad(
                data[*field]
                    .as_str()
                    .is_none_or(|v| karb_fleet_proto::valid_detail(key, v)),
                field,
                "pattern",
            );
        }
        // With the name and the city, the details fit the host's vars file.
        let detail = |f: &str| data[f].as_str().map(str::to_owned);
        let details = karb_fleet_proto::ClientDetails {
            phone: detail("public_phone"),
            mobile: detail("public_mobile"),
            address: detail("address"),
            map_link: detail("map_link"),
            instagram: detail("instagram"),
            hours: detail("hours"),
            tagline: detail("tagline"),
        };
        bad(
            karb_fleet_proto::vars_file(s("business_name"), s("city"), &details).is_some(),
            "address",
            "too_long",
        );
        bad(
            data["look"].as_str().is_none_or(|l| {
                l == LOOK_AS_WRITTEN
                    || (karb_fleet_proto::valid_look(l) && look_offered(s("pack"), l))
            }),
            "look",
            "look",
        );
        bad(data["consent"] == true, "consent", "consent");
        bad(
            data["job_id"].as_str().is_none_or(valid_job_id),
            "job_id",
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
    }
}

#[cfg(test)]
mod tests;
