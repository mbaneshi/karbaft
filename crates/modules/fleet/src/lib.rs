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
//!
//! A [`Demo`] is one public demo of a trade (see `demo`).

mod addresses;
mod check;
mod checkin;
mod demo;
mod door;
mod follow;
mod front;
mod poll;
mod request;
mod room;
mod settings;
mod sql;
mod status;
mod store;
mod usage;

pub use demo::{CHECK_CAUSE, CheckResult, Demo, DemoRefused, code as demo_code, own_host};
/// How often a listed demo is asked.
pub const CHECK_EVERY_SECS: i64 = 600;

pub use checkin::{
    COMMAND_TTL_SECS, NoSigner, Outbound, QUEUE_CAP, RATE_PER_MINUTE, READ_VERBS, Signer,
};
pub use front::{MAX_LINKS, Sample};
pub use poll::{MISMATCH, STATUS_PATH, poll_once};
pub use request::{
    Accept, CheckCertificate, NEVER_RAN_STEPS, RETRYABLE_STEPS, RequestSite, Resume, Retry,
    STOP_AFTER, STOPPED, SetHost, SetHostInput, StopWaiting, Suspend,
};
pub use room::Room;
pub use settings::{ControlRoomSettings, OutboundHost, valid_zone};
pub use status::{BLOCKER_SMS, BLOCKER_ZONE, provision_blockers};
pub use store::{FleetStore, HostRow, KEEP_PERMISSION, REPORT_MAX, RequestRow, SqliteFleetStore};
pub use usage::{KEEP_DAYS, MONTH_DAYS, SiteDay, day_of};

use std::time::Duration;

use karb_core::sdk::{
    CommandError, Entity, JobDecl, Lane, Module, ModuleBuilder, SqliteConnection, Value, anyhow,
    sqlx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::future::Future;
use std::pin::Pin;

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

/// The businesses we run a site for.
pub fn client_businesses(
    conn: &mut SqliteConnection,
) -> Pin<Box<dyn Future<Output = Result<Vec<String>, CommandError>> + Send + '_>> {
    Box::pin(async move {
        sqlx::query_scalar(
            "SELECT CAST(json_extract(data, '$.business_id') AS TEXT) FROM fleet_fleet_customer_site
             WHERE json_extract(data, '$.business_id') IS NOT NULL",
        )
        .fetch_all(conn)
        .await
        .map_err(|e| CommandError::Other(e.into()))
    })
}

/// A site we run for a customer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["site_id", "host_id", "business_id", "brand", "domain", "domain_expires_on", "notes"],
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
    /// Typed by a person: a host cannot know when a domain ends.
    #[serde(default)]
    #[schemars(
        regex(pattern = r"^\d{4}-\d{2}-\d{2}$"),
        extend("x-label" = "پایان دامنه", "x-widget" = "date", "x-hint" = "اگر نمی‌دانید خالی بگذارید.")
    )]
    pub domain_expires_on: Option<String>,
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
        "domain_expires_on",
        "notes",
    ];

    fn check(data: &Value) -> Vec<(String, String)> {
        match data["domain_expires_on"].as_str() {
            Some(day) if !day.is_empty() && !real_day(day) => {
                vec![("/domain_expires_on".to_owned(), "date".to_owned())]
            }
            _ => Vec::new(),
        }
    }
}

/// Whether `day` is a day of the calendar, written `YYYY-MM-DD` in full.
fn real_day(day: &str) -> bool {
    chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d")
        .is_ok_and(|d| d.format("%Y-%m-%d").to_string() == day)
}

/// Where a site request is. `suspending` and `resuming` are the two
/// lifecycle jobs in flight.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(
    inline,
    extend("x-labels" = [
        "در انتظار تأیید", "تأیید شد", "در حال ساخت", "آماده", "ناموفق",
        "ارسال نامطمئن", "در حال توقف", "متوقف", "در حال ادامه", "در حال وصل دامنه"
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
    Connecting,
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
                | RequestState::Connecting
        )
    }
}

/// A request for a new site on one of our hosts (a demo or a trial).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["site", "pack", "look", "primary_color", "accent_color", "purpose", "sample_data", "release", "business_name", "city", "public_phone",
        "public_mobile", "address", "map_link", "instagram", "hours", "tagline", "phone", "consent", "lead_id",
                 "host_id", "state", "failed_step", "failed_reason"],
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
    /// One of the pack's looks, by id; none = the pack as written.
    #[serde(default)]
    #[schemars(length(max = 31), extend("x-label" = "ظاهر", "x-widget" = "text"))]
    pub look: Option<String>,
    /// The business's own colours, `#RRGGBB`.
    #[serde(default)]
    #[schemars(length(max = 7), extend("x-label" = "رنگ اصلی", "x-widget" = "text"))]
    pub primary_color: Option<String>,
    #[serde(default)]
    #[schemars(length(max = 7), extend("x-label" = "رنگ دوم", "x-widget" = "text"))]
    pub accent_color: Option<String>,
    /// A sample to show someone, or a real customer's site; none on a
    /// request from before this was asked.
    #[serde(default)]
    #[schemars(length(max = 6), extend("x-label" = "نوع سایت", "x-widget" = "text"))]
    pub purpose: Option<String>,
    /// Sample enquiries and rows on the demo, made up on their face.
    #[serde(default)]
    #[schemars(extend("x-label" = "دادهٔ نمونه"))]
    pub sample_data: bool,
    /// The visitor's message (a lead's id) this request was made from.
    #[serde(default)]
    #[schemars(length(max = 64), extend("x-label" = "سرنخ", "x-widget" = "text"))]
    pub lead_id: Option<String>,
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
    /// The last step the host reported while building the site.
    #[serde(default)]
    #[schemars(length(max = 64), extend("x-label" = "مرحلهٔ ساخت", "x-hidden" = true))]
    pub job_step: Option<String>,
    /// When the request was last accepted: how long a host has been waited for.
    #[serde(default)]
    #[schemars(length(max = 40), extend("x-label" = "فرستاده‌شده در", "x-hidden" = true))]
    pub since: Option<String>,
    /// Why nothing has been heard of a build for too long; it is still
    /// followed. See the job follower.
    #[serde(default)]
    #[schemars(length(max = 64), extend("x-label" = "در انتظار سرور", "x-hidden" = true))]
    pub waiting: Option<String>,
    /// A build of this request stopped on the host with something left there:
    /// the name stays its own, so that no other request's build clears it.
    #[serde(default)]
    #[schemars(extend("x-label" = "نام نگه داشته شده", "x-hidden" = true))]
    pub holds_name: bool,
    /// The step that failed; nothing is retried on its own.
    #[serde(default)]
    #[schemars(length(max = 64), extend("x-label" = "مرحلهٔ ناموفق", "x-widget" = "text"))]
    pub failed_step: Option<String>,
    /// What the host said about the failure, one plain line.
    #[serde(default)]
    #[schemars(length(max = 300), extend("x-label" = "متن سرور", "x-widget" = "text"))]
    pub failed_reason: Option<String>,
    /// The setup link went out by SMS (the link itself is never kept).
    #[serde(default)]
    #[schemars(extend("x-label" = "پیوند فرستاده شد", "x-hidden" = true))]
    pub link_sent: bool,
    /// The business's own domain, once the host has reported it connected.
    #[serde(default)]
    #[schemars(length(max = 253), extend("x-label" = "دامنهٔ اختصاصی", "x-hidden" = true))]
    pub domain: Option<String>,
    /// The name the job in flight gives the site; none = back to its own
    /// `<site>.<zone>`.
    #[serde(default)]
    #[schemars(length(max = 253), extend("x-label" = "دامنهٔ خواسته‌شده", "x-hidden" = true))]
    pub wanted_domain: Option<String>,
    /// The step the last change of name failed at.
    #[serde(default)]
    #[schemars(length(max = 64), extend("x-label" = "خطای دامنه", "x-hidden" = true))]
    pub domain_error: Option<String>,
    /// The own domain's certificate: `waiting`, `ok` or `failed`.
    #[serde(default)]
    #[schemars(length(max = 8), extend("x-label" = "گواهی دامنه", "x-hidden" = true))]
    pub certificate: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "دفعه‌های بررسی گواهی", "x-hidden" = true))]
    pub certificate_tries: u32,
    #[serde(default)]
    #[schemars(length(max = 40), extend("x-label" = "آخرین بررسی گواهی", "x-hidden" = true))]
    pub certificate_checked: Option<String>,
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
    ("handicrafts", &["earth", "azure"]),
    ("law-office", &["modern", "classic"]),
    ("mobile-shop", &["clean", "night"]),
    ("one-page", &["warm", "bold"]),
    ("professional", &["warm", "clear"]),
    ("restaurant", &["garden", "cafe"]),
    ("salon", &["soft", "bold"]),
    ("showcase", &[]),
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
        "job_step",
        "failed_step",
        "link_sent",
        "purpose",
    ];

    /// Once a job has been made for a request, what it is for is fixed: a
    /// client's site is never relabelled a sample afterwards.
    async fn on_updated(
        tx: &mut karb_core::sdk::SqliteConnection,
        _ctx: &karb_core::sdk::Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        // The update's own event is already appended: it holds the old values.
        let before: Option<String> = sqlx::query_scalar(
            "SELECT before FROM event_log
             WHERE entity_type = ?1 AND entity_id = ?2 ORDER BY seq DESC LIMIT 1",
        )
        .bind(Self::TYPE)
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
        let before: Value = serde_json::from_str(before.as_deref().unwrap_or("null"))?;
        if !before["job_id"].is_null()
            && (before["purpose"] != data["purpose"] || data["job_id"].is_null())
        {
            let why = "what a request is for is fixed once it has a job".to_owned();
            let no = karb_core::sdk::FieldErrors::root("fleet.purpose_fixed", why);
            return Err(anyhow::Error::new(karb_core::sdk::CommandError::Invalid(
                no,
            )));
        }
        Ok(())
    }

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
            // Said on the longest detail: the one to shorten.
            DETAIL_FIELDS
                .iter()
                .map(|(f, _)| *f)
                .max_by_key(|f| data[*f].as_str().map_or(0, str::len))
                .unwrap_or("address"),
            "too_long",
        );
        bad(
            data["look"]
                .as_str()
                .is_none_or(|l| karb_fleet_proto::valid_look(l) && look_offered(s("pack"), l)),
            "look",
            "look",
        );
        bad(
            data["purpose"]
                .as_str()
                .is_none_or(|p| p == "sample" || p == "client"),
            "purpose",
            "purpose",
        );
        // Made-up rows never reach a real customer's site.
        bad(
            data["sample_data"] != true || data["purpose"] == "sample",
            "sample_data",
            "sample_only",
        );
        // The showcase pack is nothing but its sample rows.
        bad(
            s("pack") != "showcase" || (data["purpose"] == "sample" && data["sample_data"] == true),
            "pack",
            "showcase_sample",
        );
        for key in ["primary_color", "accent_color"] {
            bad(
                data[key]
                    .as_str()
                    .is_none_or(karb_fleet_proto::valid_colour),
                key,
                "colour",
            );
        }
        bad(data["consent"] == true, "consent", "consent");
        bad(
            data["job_id"].as_str().is_none_or(valid_job_id),
            "job_id",
            "pattern",
        );
        errors
    }
}

#[derive(Default)]
pub struct Fleet {
    room: Option<Room>,
}

impl Fleet {
    /// With the room's parts on a control room; `None` anywhere else.
    pub fn new(room: Option<Room>) -> Fleet {
        Fleet { room }
    }
}

impl Module for Fleet {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<CustomerSite>();
        m.entity::<SiteRequest>();
        m.entity::<Demo>();
        m.setup(store::report_table());
        m.setup(usage::days_table());
        m.setup(demo::SETUP);
        let room_of_check = self.room.clone();
        m.command_with(move |db| {
            // Fixed at start, as the providers are; the status address has no
            // `Db` of its own to ask.
            if let Some(room) = &room_of_check {
                let _ = room.sms_ready.set(db.has("sms"));
            }
            check::Check {
                db,
                room: room_of_check.clone(),
            }
        });
        m.address(door::Door {
            room: self.room.is_some(),
        });
        m.command_with(|db| store::KeepReport { db });
        m.command_with(|db| RequestSite { db });
        m.command_with(|db| Accept { db });
        m.command_with(|db| Retry { db });
        m.command_with(|db| StopWaiting { db });
        m.command_with(|db| Suspend { db });
        m.command_with(|db| SetHost { db });
        m.command_with(|db| CheckCertificate { db });
        m.command_with(|db| Resume { db });
        let of_poll = self.room.clone();
        m.command_with(move |db| poll::Poll {
            db,
            room: of_poll.clone(),
        });
        let (of_follow, turn) = (self.room.clone(), std::sync::Arc::default());
        m.command_with(move |db| follow::Follow {
            db,
            room: of_follow.clone(),
            one_at_a_time: std::sync::Arc::clone(&turn),
        });
        if let Some(room) = &self.room {
            m.settings::<ControlRoomSettings>();
            m.job(JobDecl {
                name: "fleet.demo_check",
                command: "fleet.demo.check",
                every: Duration::from_secs(60),
                perms: &["fleet_demo:write"],
                lane: Lane::Heavy,
            });
            let every = Duration::from_secs(room.poll_secs);
            m.job(JobDecl {
                name: "fleet.poll",
                command: "fleet.poll",
                every,
                perms: &["fleet_report:write"],
                lane: Lane::Network,
            });
            m.job(JobDecl {
                name: "fleet.follow",
                command: "fleet.follow",
                every,
                perms: &["fleet_site_request:write"],
                lane: Lane::Network,
            });
            m.address(status::Status(room.clone()));
            m.address(addresses::Usage);
            m.address(addresses::Domain(room.clone()));
            m.address(checkin::Checkin(room.clone()));
        }
    }
}

#[cfg(test)]
mod tests;
