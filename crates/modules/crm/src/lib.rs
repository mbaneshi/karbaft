//! CRM v1: businesses found by discovery (lead-scout, directories, by hand),
//! their contact people, the sales opportunity with each, and what happened
//! along the way. Built only on `karb_core::sdk`; the dashboard's pipeline,
//! CSV import and «پیگیری‌های امروز» write through the generated commands,
//! so every change is in the audit log.
//!
//! Privacy: a contact's name, phone and email are personal data. They stay
//! out of `AUDIT_VALUES`, so Daftar masks them and only an audited reveal or
//! export shows them. No automatic outreach of any kind lives here.

use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Entity, FieldErrors, JobDecl, Lane, Module,
    ModuleBuilder, SqliteConnection, Value, anyhow, async_trait, json, sqlx, zone_in,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Where a business record came from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(
    inline,
    extend("x-labels" = ["اوپن‌استریت‌مپ", "فهرست کسب‌وکارها", "وب‌سایت", "دستی", "فایل ورودی"])
)]
pub enum Source {
    Osm,
    Directory,
    Website,
    #[default]
    Manual,
    Import,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = ["بررسی‌نشده", "تأییدشده", "ردشده"]))]
pub enum Verification {
    #[default]
    Unverified,
    Verified,
    Rejected,
}

/// A business we may work with (e.g. a dental clinic).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("x-order" = [
    "name", "category", "city", "district", "address", "website", "phone",
    "source", "source_ref", "collected_at", "verification", "verified_at", "usage_restrictions", "score", "score_reason",
    "do_not_contact", "notes"
],
    "x-icon" = "map-pin",
    "x-section" = "audience",
    "x-description" = "کسب‌وکارهایی که می‌خواهیم مشتری‌مان شوند، با منبع و شناسهٔ هر کدام."
))]
pub struct Business {
    #[schemars(length(min = 1, max = 200), extend("x-label" = "نام", "x-widget" = "text"))]
    pub name: String,
    #[serde(default)]
    #[schemars(
        length(max = 100),
        extend("x-label" = "نوع کسب‌وکار", "x-widget" = "text", "x-hint" = "مثلاً کلینیک دندان‌پزشکی")
    )]
    pub category: String,
    #[serde(default)]
    #[schemars(length(max = 100), extend("x-label" = "شهر", "x-widget" = "text"))]
    pub city: String,
    #[serde(default)]
    #[schemars(length(max = 100), extend("x-label" = "محله", "x-widget" = "text"))]
    pub district: String,
    #[serde(default)]
    #[schemars(length(max = 500), extend("x-label" = "نشانی", "x-widget" = "text"))]
    pub address: String,
    #[serde(default)]
    #[schemars(length(max = 300), extend("x-label" = "وب‌سایت", "x-widget" = "text"))]
    pub website: String,
    /// The business's public landline; a person's mobile goes on a contact.
    #[serde(default)]
    #[schemars(
        length(max = 40),
        extend("x-label" = "تلفن ثابت", "x-widget" = "text", "x-hint" = "تلفن عمومی کسب‌وکار، نه موبایل یک نفر")
    )]
    pub phone: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "از کجا پیدا شد"))]
    pub source: Source,
    /// A stable id at the source (e.g. `osm:node/123`): the same value twice
    /// is the same business.
    #[serde(default)]
    #[schemars(
        length(max = 300),
        extend("x-label" = "شناسه در منبع", "x-widget" = "text", "x-hint" = "مثلاً osm:node/123 یا نشانی صفحه")
    )]
    pub source_ref: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "زمان جمع‌آوری", "x-widget" = "datetime"))]
    pub collected_at: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "بررسی"))]
    pub verification: Verification,
    /// When a person checked the business at its source.
    #[serde(default)]
    #[schemars(extend("x-label" = "تاریخ بررسی", "x-widget" = "datetime"))]
    pub verified_at: Option<String>,
    #[serde(default)]
    #[schemars(
        length(max = 500),
        extend("x-label" = "محدودیت استفاده", "x-widget" = "text", "x-hint" = "مثلاً شرط مجوز داده")
    )]
    pub usage_restrictions: String,
    /// How good a fit this business looks, 0 to 100.
    #[serde(default)]
    #[schemars(range(min = 0, max = 100), extend("x-label" = "امتیاز"))]
    pub score: Option<i64>,
    #[serde(default)]
    #[schemars(length(max = 300), extend("x-label" = "دلیل امتیاز", "x-widget" = "text"))]
    pub score_reason: String,
    /// The score and reason the client loop last wrote, so a person's own are
    /// left alone. Never edited by hand.
    #[serde(default)]
    #[schemars(extend("x-label" = "امتیاز خودکار", "x-hidden" = true))]
    pub scored_as: String,
    /// When the client loop wrote this business's first message; it writes
    /// one only once, even after the deal is deleted. Never edited by hand.
    #[serde(default)]
    #[schemars(extend("x-label" = "نخستین پیش‌نویس", "x-widget" = "datetime", "x-hidden" = true))]
    pub first_draft_at: Option<String>,
    /// Wins over everything: outreach to this business is refused.
    #[serde(default)]
    #[schemars(extend("x-label" = "تماس نگیرید", "x-hint" = "روشن: هیچ پیام ارسالی برای این کسب‌وکار تأیید نمی‌شود."))]
    pub do_not_contact: bool,
    #[serde(default)]
    #[schemars(length(max = 4000), extend("x-label" = "یادداشت", "x-widget" = "textarea"))]
    pub notes: String,
}

impl Entity for Business {
    const TYPE: &'static str = "crm_business";
    const LABEL: &'static str = "کسب‌وکار";
    const LABEL_PLURAL: &'static str = "کسب‌وکارها";
    const TITLE_FIELD: &'static str = "name";
    /// Public business facts (a landline, not a person's number).
    const AUDIT_VALUES: &'static [&'static str] = &[
        "name",
        "category",
        "city",
        "district",
        "address",
        "website",
        "phone",
        "source",
        "source_ref",
        "collected_at",
        "verification",
        "verified_at",
        "usage_restrictions",
        "score",
        "score_reason",
        "scored_as",
        "first_draft_at",
        "do_not_contact",
        "notes",
    ];

    async fn on_deleted(tx: &mut SqliteConnection, _ctx: &Ctx, id: &str) -> anyhow::Result<()> {
        offer::forget_business(tx, id).await
    }

    async fn on_updated(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        assess::release(tx, id, data).await
    }
}

/// A person at a business. Name, phone and email are personal data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["business", "name", "role", "phone", "bale_id", "email", "how_obtained", "consent_note", "do_not_contact", "offers_ok"],
    "x-icon" = "users",
    "x-section" = "audience",
    "x-description" = "آدم‌های هر کسب‌وکار؛ موبایل و ایمیل دادهٔ شخصی‌اند و در فهرست‌ها پوشیده می‌مانند."
))]
pub struct Contact {
    #[schemars(extend("x-label" = "کسب‌وکار", "x-ref" = "crm_business"))]
    pub business: String,
    #[schemars(length(min = 1, max = 120), extend("x-label" = "نام", "x-widget" = "text"))]
    pub name: String,
    #[serde(default)]
    #[schemars(
        length(max = 100),
        extend("x-label" = "سمت", "x-widget" = "text", "x-hint" = "مثلاً پزشک، مدیر داخلی")
    )]
    pub role: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "موبایل", "x-widget" = "text", "x-type" = "phone"))]
    pub phone: Option<String>,
    /// The person's chat id with the Bale bot; a bot can only write to people
    /// who messaged it first. Personal data: masked.
    #[serde(default)]
    #[schemars(length(max = 100), extend("x-label" = "شناسهٔ بله", "x-widget" = "text"))]
    pub bale_id: Option<String>,
    #[serde(default)]
    #[schemars(length(max = 200), extend("x-label" = "ایمیل", "x-widget" = "text"))]
    pub email: Option<String>,
    #[serde(default)]
    #[schemars(
        length(max = 300),
        extend("x-label" = "از کجا گرفتیم", "x-widget" = "text", "x-hint" = "مثلاً کارت ویزیت، تماس خودش")
    )]
    pub how_obtained: String,
    #[serde(default)]
    #[schemars(
        length(max = 500),
        extend("x-label" = "رضایت", "x-widget" = "text", "x-hint" = "گفته که می‌شود با او تماس گرفت؟ کی و چطور؟")
    )]
    pub consent_note: String,
    /// Wins over everything: outreach to this person is refused.
    #[serde(default)]
    #[schemars(extend("x-label" = "تماس نگیرید", "x-hint" = "روشن: هیچ پیام ارسالی برای این شخص تأیید نمی‌شود."))]
    pub do_not_contact: bool,
    /// Agreed to get offers: advertising goes only to such a person.
    #[serde(default)]
    #[schemars(extend("x-label" = "موافق دریافت تبلیغ", "x-hint" = "فقط وقتی خودش گفته پیام تبلیغاتی می‌خواهد."))]
    pub offers_ok: bool,
}

/// A contact is kept while anything about its business moves: erased when
/// the contact, every opportunity of its business and every activity on
/// those opportunities have been unchanged since the cutoff (lost or idle
/// for 24 months). Row alias `t`, `?1` = the cutoff; the sweep ANDs it
/// with `t.created_at < ?1`.
pub const CONTACT_RETENTION_WHERE: &str = "t.updated_at < ?1
  AND NOT EXISTS (SELECT 1 FROM crm_crm_opportunity o
      WHERE json_extract(o.data, '$.business') = json_extract(t.data, '$.business')
        AND o.updated_at >= ?1)
  AND NOT EXISTS (SELECT 1 FROM crm_crm_activity a
      JOIN crm_crm_opportunity o ON o.id = json_extract(a.data, '$.opportunity')
      WHERE json_extract(o.data, '$.business') = json_extract(t.data, '$.business')
        AND a.updated_at >= ?1)";

/// 24 months.
pub const CONTACT_RETENTION_DAYS: u32 = 730;

impl Entity for Contact {
    const TYPE: &'static str = "crm_contact";
    const LABEL: &'static str = "مخاطب";
    const LABEL_PLURAL: &'static str = "مخاطبان";
    const TITLE_FIELD: &'static str = "name";
    const RETENTION_DAYS: Option<u32> = Some(CONTACT_RETENTION_DAYS);
    const RETENTION_WHERE: Option<&'static str> = Some(CONTACT_RETENTION_WHERE);
    /// Name, phone, Bale id, email and the consent note are personal: masked.
    const AUDIT_VALUES: &'static [&'static str] = &[
        "business",
        "role",
        "how_obtained",
        "do_not_contact",
        "offers_ok",
    ];

    async fn on_created(
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        _id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        said_no::keep(tx, ctx, data).await
    }

    async fn on_updated(
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        _id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        said_no::keep(tx, ctx, data).await
    }
}

/// Where an opportunity stands. `won` is followed by `onboarding`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(
    inline,
    extend(
        "x-labels" = [
            "شناسایی‌شده", "واجد شرایط", "دمو آماده", "آماده تماس", "تماس گرفته شد",
            "پاسخ دریافت شد", "جلسه هماهنگ شد", "پیشنهاد ارسال شد", "در حال مذاکره",
            "پرداخت دریافت شد", "راه‌اندازی شد", "تحویل شد", "فعال", "از دست رفته",
            "نمایش محصول", "قرارداد بستیم"
        ]
    )
)]
/// The fourteen stages of a deal, in the order a deal usually moves (the
/// founder's list and labels of 2026-12-22), then two legacy stages. A deal
/// may move to any stage from any stage: none requires the one before it.
///
/// No stored value is rewritten. `demo` ("product demo", after a meeting) and
/// `won` ("contract closed") meant something the new list has no stage for, so
/// they stay readable with their old labels and are listed in
/// [`LEGACY_STAGES`] (the schema has no keyword for it; the dashboard keeps the
/// same two names): a record that holds one keeps it, and it is not offered
/// for a new move. The
/// keys `meeting`, `proposal` and `onboarding` keep their meaning and only
/// gain the founder's wording.
pub enum Stage {
    #[default]
    Discovered,
    Qualified,
    #[serde(rename = "demo_prepared")]
    DemoPrepared,
    #[serde(rename = "ready_for_contact")]
    ReadyForContact,
    Contacted,
    Responded,
    Meeting,
    Proposal,
    Negotiation,
    #[serde(rename = "payment_received")]
    PaymentReceived,
    Onboarding,
    Delivered,
    Active,
    Lost,
    Demo,
    Won,
}

/// How a deal came to us; `unknown` until someone says.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = [
    "نامشخص", "شبکهٔ خودمان", "معرفی", "کشف (جست‌وجوی خودمان)", "فرم ورودی", "شریک", "دیگر"
]))]
pub enum AcquisitionSource {
    #[default]
    Unknown,
    OwnNetwork,
    Referral,
    Discovery,
    InboundForm,
    Partner,
    Other,
}

/// Stages no new move may choose; a record that already holds one keeps it.
pub const LEGACY_STAGES: [&str; 2] = ["demo", "won"];

/// Stages still worked on: a follow-up is due on them and they can go stale.
pub const OPEN_STAGES: [&str; 10] = [
    "discovered",
    "qualified",
    "demo_prepared",
    "ready_for_contact",
    "contacted",
    "responded",
    "meeting",
    "demo",
    "proposal",
    "negotiation",
];

/// Stages of a deal that became a customer. Being in one is not proof of
/// payment: that is the payment evidence on the deal.
pub const CUSTOMER_STAGES: [&str; 5] = [
    "won",
    "payment_received",
    "onboarding",
    "delivered",
    "active",
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = ["کم", "معمولی", "زیاد"]))]
pub enum Priority {
    Low,
    #[default]
    Normal,
    High,
}

/// What a person chose to do next on a deal. Nothing sets it by itself.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = [
    "انتخاب نشده", "کامل‌کردن شماره", "دیدن سایت", "ساختن سایت نمونه", "مناسب نیست", "پیگیری پاسخ",
    "فرستادن پیشنهاد"
]))]
pub enum NextStep {
    #[default]
    None,
    CompleteNumber,
    LookAtSite,
    PrepareSample,
    NotSuitable,
    // Set when a person records having sent the first message. (A plain comment:
    // a documented variant turns the schema's `enum` into `oneOf`.)
    FollowUp,
    // Listed in the desk only when the deal has a ready offer.
    SendOffer,
}

/// A chance to sign a business up.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("x-order" = [
    "business", "title", "stage", "priority", "owner", "observed_problems", "recommended_solution", "effort_days", "estimated_value_rial", "won_value_rial", "next_action", "next_follow_up", "lost_reason", "demo_url", "source_campaign", "acquisition_source", "notes"
],
    "x-icon" = "chart",
    "x-section" = "audience",
    "x-description" = "هر فرصت فروش، مرحله‌اش و تاریخ پیگیری بعدی."
))]
pub struct Opportunity {
    #[schemars(extend("x-label" = "کسب‌وکار", "x-ref" = "crm_business"))]
    pub business: String,
    #[schemars(
        length(min = 1, max = 200),
        extend("x-label" = "عنوان", "x-widget" = "text", "x-hint" = "مثلاً سایت و نوبت‌دهی برای کلینیک")
    )]
    pub title: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "مرحله"))]
    pub stage: Stage,
    #[serde(default)]
    /// Whole rials (ADR 0003); the board shows toman. Was `estimated_value_toman`
    /// until 2026-12-14, renamed while no stored opportunity had a value.
    #[schemars(range(min = 0), extend("x-label" = "ارزش تخمینی", "x-money" = true))]
    pub estimated_value_rial: Option<i64>,
    #[serde(default)]
    #[schemars(extend("x-label" = "اولویت"))]
    pub priority: Priority,
    /// The username of the person who works this deal.
    #[serde(default)]
    #[schemars(length(max = 100), extend("x-label" = "مسئول", "x-widget" = "text"))]
    pub owner: String,
    #[serde(default)]
    #[schemars(length(max = 1000), extend("x-label" = "مشکل‌های دیده‌شده", "x-widget" = "textarea"))]
    pub observed_problems: String,
    #[serde(default)]
    #[schemars(length(max = 1000), extend("x-label" = "راه‌حل پیشنهادی", "x-widget" = "textarea"))]
    pub recommended_solution: String,
    #[serde(default)]
    #[schemars(range(min = 0, max = 365), extend("x-label" = "برآورد زمان تحویل (روز)"))]
    pub effort_days: Option<i64>,
    #[serde(default)]
    #[schemars(length(max = 300), extend("x-label" = "اقدام بعدی", "x-widget" = "text"))]
    pub next_action: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "پیگیری بعدی", "x-widget" = "datetime"))]
    pub next_follow_up: Option<String>,
    #[serde(default)]
    #[schemars(
        length(max = 500),
        extend("x-label" = "چرا از دست رفت", "x-widget" = "text", "x-show-when" = {"stage": "lost"})
    )]
    pub lost_reason: String,
    #[serde(default)]
    #[schemars(length(max = 300), extend("x-label" = "پیوند نمایش", "x-widget" = "text"))]
    pub demo_url: String,
    /// The short tracking key of `/d/<tag>`; set by `crm.opportunity.attach_demo`.
    #[serde(default)]
    #[schemars(
        regex(pattern = "^([a-f0-9]{12})?$"),
        extend("x-label" = "برچسب پیوند نمایش", "x-widget" = "text", "x-hidden" = true)
    )]
    pub demo_tag: String,
    #[serde(default)]
    #[schemars(length(max = 100), extend("x-label" = "از کدام کمپین", "x-widget" = "text"))]
    pub source_campaign: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "از چه راهی آمد"))]
    pub acquisition_source: AcquisitionSource,
    /// Links to the demo and the proposal until those have their own Karbs.
    #[serde(default)]
    #[schemars(
        length(max = 4000),
        extend("x-label" = "یادداشت و پیوندها", "x-widget" = "textarea", "x-hint" = "پیوند نمایش محصول و پیشنهاد قیمت را اینجا بگذارید")
    )]
    pub notes: String,
    /// Chosen by a person through `crm.next_step.set`.
    #[serde(default)]
    #[schemars(extend("x-label" = "قدم بعدی انتخاب‌شده", "x-hidden" = true))]
    pub next_step: NextStep,
    /// Why the deal is not suitable, in a few words.
    #[serde(default)]
    #[schemars(length(max = 200), extend("x-label" = "دلیل مناسب نبودن", "x-hidden" = true))]
    pub next_step_reason: String,
    /// When the client loop wrote this deal's first message; it writes one only
    /// once, so this stays when the draft is erased. Never edited by hand.
    #[serde(default)]
    #[schemars(extend("x-label" = "نخستین پیش‌نویس", "x-widget" = "datetime", "x-hidden" = true))]
    pub first_draft_at: Option<String>,
    /// Set by the pulse when an open opportunity has had no activity for
    /// `OutreachSettings::stale_days`; never edited by hand.
    #[serde(default)]
    #[schemars(extend("x-label" = "بی‌حرکت", "x-hidden" = true))]
    pub stale: bool,
    /// When the deal was closed; set by `crm.opportunity.mark_won`.
    #[serde(default)]
    #[schemars(extend("x-label" = "تاریخ بستن قرارداد", "x-widget" = "datetime", "x-hidden" = true))]
    pub won_at: Option<String>,
    /// Whole rials (ADR 0003).
    #[serde(default)]
    #[schemars(
        range(min = 0),
        extend("x-label" = "ارزش قرارداد", "x-money" = true)
    )]
    pub won_value_rial: Option<i64>,
    /// Set by the pulse in the same transaction as the referral draft; never edited by hand.
    #[serde(default)]
    #[schemars(extend("x-label" = "درخواست معرفی", "x-widget" = "datetime", "x-hidden" = true))]
    pub referral_asked_at: Option<String>,
}

impl Entity for Opportunity {
    const TYPE: &'static str = "crm_opportunity";
    const LABEL: &'static str = "فرصت فروش";
    const LABEL_PLURAL: &'static str = "فرصت‌های فروش";
    const TITLE_FIELD: &'static str = "title";
    /// A deal with a recorded payment, voided or not, is kept.
    const HELD_BY: &'static [(&'static str, &'static str)] = &[("crm_payment", "opportunity_id")];
    const AUDIT_VALUES: &'static [&'static str] = &[
        "next_step",
        "next_step_reason",
        "business",
        "title",
        "stage",
        "estimated_value_rial",
        "priority",
        "owner",
        "observed_problems",
        "recommended_solution",
        "effort_days",
        "next_action",
        "next_follow_up",
        "lost_reason",
        "demo_url",
        "demo_tag",
        "source_campaign",
        "acquisition_source",
        "notes",
        "stale",
        "won_at",
        "won_value_rial",
        "referral_asked_at",
        "first_draft_at",
    ];

    async fn on_created(
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        assess::hold(tx, id, data).await?;
        history::record(tx, ctx, id, data).await
    }

    async fn on_updated(
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        assess::hold(tx, id, data).await?;
        history::record(tx, ctx, id, data).await
    }

    async fn on_deleted(tx: &mut SqliteConnection, _ctx: &Ctx, id: &str) -> anyhow::Result<()> {
        assess::forget(tx, id).await?;
        offer::forget_deal(tx, id).await?;
        history::forget(tx, id).await
    }

    /// A lost opportunity says why.
    fn check(data: &Value) -> Vec<(String, String)> {
        let lost = data["stage"] == "lost";
        let reason = data["lost_reason"].as_str().unwrap_or("").trim();
        let mut errors = Vec::new();
        if lost && reason.is_empty() {
            errors.push(("/lost_reason".to_owned(), "minLength".to_owned()));
        }
        let why = data["next_step_reason"].as_str().unwrap_or("").trim();
        if data["next_step"] == "not_suitable" && why.is_empty() {
            errors.push(("/next_step_reason".to_owned(), "minLength".to_owned()));
        }
        errors
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = [
    "یادداشت", "تماس تلفنی", "جلسه", "نمایش محصول", "پیام",
    "پیام ارسال شد", "پاسخ آمد", "پیوند باز شد"
]))]
pub enum ActivityKind {
    #[default]
    Note,
    Call,
    Meeting,
    Demo,
    Message,
    OutreachSent,
    Reply,
    LinkOpened,
}

/// Something that happened on an opportunity. Logged through
/// [`LogActivity`], a set `next_follow_up` also moves the opportunity's own.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["opportunity", "kind", "occurred_at", "summary", "asset_tag", "next_follow_up"],
    "x-icon" = "list-checks",
    "x-section" = "audience",
    "x-description" = "تماس‌ها، جلسه‌ها و یادداشت‌های هر فرصت فروش."
))]
pub struct Activity {
    #[schemars(extend("x-label" = "فرصت فروش", "x-ref" = "crm_opportunity"))]
    pub opportunity: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "نوع"))]
    pub kind: ActivityKind,
    #[schemars(extend("x-label" = "زمان", "x-widget" = "datetime"))]
    pub occurred_at: String,
    #[schemars(length(min = 1, max = 2000), extend("x-label" = "خلاصه", "x-widget" = "textarea"))]
    pub summary: String,
    #[serde(default)]
    #[schemars(length(max = 40), extend("x-label" = "برچسب پیام", "x-widget" = "text"))]
    pub asset_tag: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "پیگیری بعدی", "x-widget" = "datetime"))]
    pub next_follow_up: Option<String>,
}

impl Entity for Activity {
    const TYPE: &'static str = "crm_activity";
    const LABEL: &'static str = "فعالیت";
    const LABEL_PLURAL: &'static str = "فعالیت‌ها";
    const TITLE_FIELD: &'static str = "summary";
    /// The summary may name people: masked.
    const AUDIT_VALUES: &'static [&'static str] = &[
        "opportunity",
        "kind",
        "occurred_at",
        "asset_tag",
        "next_follow_up",
    ];
}

/// `crm.log_activity` input: the activity's data, as for `crm_activity.create`.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct LogActivityInput {
    pub data: Value,
}

/// Logs an activity and, when it sets a next follow-up, moves the
/// opportunity's next follow-up to it: one transaction, both audited.
pub struct LogActivity {
    db: Db,
}

#[async_trait]
impl Command for LogActivity {
    const NAME: &'static str = "crm.log_activity";
    const DESCRIPTION: &'static str = "Log an activity on a sales opportunity; a next follow-up date on it also becomes the opportunity's next follow-up.";
    const PERMISSION: &'static str = "crm_activity:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = LogActivityInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: LogActivityInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let (id, _) = tx.create(ctx, Activity::TYPE, input.data).await?;
        // The stored (validated) activity, read back in the same transaction.
        let (data,): (String,) = sqlx::query_as("SELECT data FROM crm_crm_activity WHERE id = ?")
            .bind(&id)
            .fetch_one(tx.conn())
            .await
            .map_err(anyhow::Error::from)?;
        let activity: Value = serde_json::from_str(&data).map_err(anyhow::Error::from)?;
        let mut opportunity_version = None;
        if let Some(next) = activity["next_follow_up"].as_str() {
            let opp = activity["opportunity"].as_str().unwrap_or_default();
            let (data, version): (String, i64) =
                sqlx::query_as("SELECT data, version FROM crm_crm_opportunity WHERE id = ?")
                    .bind(opp)
                    .fetch_one(tx.conn())
                    .await
                    .map_err(anyhow::Error::from)?;
            let mut data: Value = serde_json::from_str(&data).map_err(anyhow::Error::from)?;
            data["next_follow_up"] = json!(next);
            opportunity_version = Some(
                tx.update(ctx, Opportunity::TYPE, opp, data, version)
                    .await?,
            );
        }
        tx.commit().await?;
        Ok(json!({"id": id, "opportunity_version": opportunity_version}))
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["پیام", "پست", "ویدیو", "صفحهٔ فرود"]))]
pub enum AssetKind {
    #[default]
    Message,
    Post,
    Video,
    Landing,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["پیش‌نویس", "تأییدشده", "منتشرشده", "بازنشسته"]))]
pub enum AssetStatus {
    #[default]
    Draft,
    Approved,
    Published,
    Retired,
}

/// The attribution key: every outgoing message, post and video references
/// one `tag`, and activities and opportunities carry it back so a won deal
/// can be traced to what brought it. The tag is unique (see `SETUP`).
///
/// `body_file` names the source file of the text (a path in the repo or
/// content kit). The author is the kernel row's own `created_by`, and
/// `do_not_contact` lives on the business and contact, so none of the three
/// is repeated here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["kind", "title", "tag", "channel", "status", "body", "body_file"],
    "x-icon" = "list-checks",
    "x-section" = "audience",
    "x-description" = "هر پیام، پست یا ویدیویی که می‌فرستیم، با برچسب یکتایی که فروش را به آن برمی‌گرداند."
))]
pub struct GrowthAsset {
    #[serde(default)]
    #[schemars(extend("x-label" = "نوع"))]
    pub kind: AssetKind,
    #[schemars(length(min = 1, max = 200), extend("x-label" = "عنوان", "x-widget" = "text"))]
    pub title: String,
    #[schemars(
        length(min = 3, max = 40),
        regex(pattern = "^[a-z0-9][a-z0-9-]{2,39}$"),
        extend("x-label" = "برچسب", "x-widget" = "text", "x-hint" = "حروف کوچک انگلیسی، عدد و خط تیره؛ مثلاً dental-sms-1")
    )]
    pub tag: String,
    #[serde(default)]
    #[schemars(length(max = 100), extend("x-label" = "کانال", "x-widget" = "text"))]
    pub channel: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "وضعیت"))]
    pub status: AssetStatus,
    #[serde(default)]
    #[schemars(length(max = 8000), extend("x-label" = "متن", "x-widget" = "textarea"))]
    pub body: String,
    #[serde(default)]
    #[schemars(length(max = 300), extend("x-label" = "فایل متن", "x-widget" = "text"))]
    pub body_file: Option<String>,
}

impl Entity for GrowthAsset {
    const TYPE: &'static str = "crm_growth_asset";
    const LABEL: &'static str = "ابزار رشد";
    const LABEL_PLURAL: &'static str = "ابزارهای رشد";
    const TITLE_FIELD: &'static str = "title";
    /// The body is free text: masked.
    const AUDIT_VALUES: &'static [&'static str] =
        &["kind", "title", "tag", "channel", "status", "body_file"];
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = ["دستی", "بله", "پیامک"]))]
pub enum OutreachChannel {
    #[default]
    Manual,
    Bale,
    Sms,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = [
    "پیش‌نویس", "تأییدشده", "در صف ارسال", "ارسال شد", "ارسال نشد", "دستی ارسال شد", "ردشده"
]))]
pub enum DraftState {
    #[default]
    Draft,
    // A `manual` draft the founder approved, waiting for `mark_sent`.
    Approved,
    Queued,
    Sent,
    Failed,
    SentManual,
    Rejected,
}

/// A message written for one opportunity, waiting for the founder's click.
/// Nothing is sent from it until it is approved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["opportunity", "contact", "asset_tag", "channel", "body", "reason"],
    "x-icon" = "list-checks",
    "x-section" = "audience",
    "x-description" = "پیام‌های آمادهٔ ارسال؛ هیچ‌کدام بدون تأیید شما فرستاده نمی‌شود."
))]
pub struct OutreachDraft {
    #[schemars(extend("x-label" = "فرصت فروش", "x-ref" = "crm_opportunity"))]
    pub opportunity: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "مخاطب", "x-ref" = "crm_contact"))]
    pub contact: Option<String>,
    #[schemars(
        length(min = 3, max = 40),
        extend("x-label" = "برچسب پیام", "x-widget" = "text")
    )]
    pub asset_tag: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "کانال"))]
    pub channel: OutreachChannel,
    /// The text, with the demo link already filled in. May name people: masked.
    #[schemars(length(min = 1, max = 1000), extend("x-label" = "متن", "x-widget" = "textarea"))]
    pub body: String,
    /// Moved only by the outreach commands: hidden in the generic form.
    #[serde(default)]
    #[schemars(extend("x-label" = "وضعیت", "x-hidden" = true))]
    pub state: DraftState,
    #[serde(default)]
    #[schemars(length(max = 300), extend("x-label" = "دلیل", "x-widget" = "text"))]
    pub reason: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "شناسهٔ صف ارسال", "x-widget" = "text", "x-hidden" = true))]
    pub outbox_id: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "زمان تصمیم", "x-widget" = "datetime", "x-hidden" = true))]
    pub decided_at: Option<String>,
}

impl Entity for OutreachDraft {
    const TYPE: &'static str = "crm_outreach_draft";
    const LABEL: &'static str = "پیش‌نویس پیام";
    const LABEL_PLURAL: &'static str = "پیش‌نویس‌های پیام";
    const TITLE_FIELD: &'static str = "asset_tag";
    /// The body may name people and the reason is free text: masked.
    const AUDIT_VALUES: &'static [&'static str] = &[
        "opportunity",
        "contact",
        "asset_tag",
        "channel",
        "state",
        "outbox_id",
        "decided_at",
    ];

    /// The outreach guard (`guard.rs`): created only undecided unless an
    /// outreach command sealed the write.
    async fn on_created(
        tx: &mut karb_core::sdk::SqliteConnection,
        _ctx: &karb_core::sdk::Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        guard::draft_created(tx, id, data).await
    }

    /// Edited through the form only while it stays undecided.
    async fn on_updated(
        tx: &mut karb_core::sdk::SqliteConnection,
        _ctx: &karb_core::sdk::Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        guard::draft_updated(tx, id, data).await
    }

    /// A decided draft is kept.
    async fn on_deleted(
        tx: &mut karb_core::sdk::SqliteConnection,
        _ctx: &karb_core::sdk::Ctx,
        id: &str,
    ) -> anyhow::Result<()> {
        guard::draft_deleted(tx, id).await
    }
}

/// The single value of `OutreachSettings::key`: the settings are one row
/// (the unique index `crm_crm_outreach_settings_key_uq`, as `booking_settings`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["سایت"]))]
pub enum OutreachKey {
    #[default]
    Site,
}

/// Rules the founder owns, changeable without code. One row; when it does
/// not exist yet, [`OutreachSettings::default`] applies (see [`load_settings`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = [
        "key", "cold_sms_enabled", "optout_line", "daily_cap", "quiet_from_hour",
        "quiet_to_hour", "timezone", "recontact_days", "link_base", "pulse_enabled",
        "followup_asset_tag", "max_followups", "stale_days",
        "referral_asset_tag", "referral_after_days"
    ],
    "x-icon" = "settings",
    "x-section" = "audience",
    "x-menu" = false,
    "x-description" = "قانون‌های ارسال پیام: سقف روزانه، ساعت سکوت، فاصلهٔ تماس مجدد و پیامک سرد."
))]
pub struct OutreachSettings {
    #[serde(default)]
    #[schemars(extend("x-label" = "ردیف", "x-hint" = "همیشه «سایت»؛ تنظیمات فقط یک ردیف دارد."))]
    pub key: OutreachKey,
    #[serde(default)]
    #[schemars(extend("x-label" = "پیامک سرد", "x-hint" = "روشن: پیامک به کسی که هنوز با ما حرف نزده تأیید می‌شود؛ نیازمند جملهٔ لغو عضویت."))]
    pub cold_sms_enabled: bool,
    #[serde(default)]
    #[schemars(length(max = 200), extend("x-label" = "جملهٔ لغو عضویت", "x-widget" = "text", "x-hint" = "به آخر هر پیامک افزوده می‌شود."))]
    pub optout_line: String,
    #[serde(default = "default_daily_cap")]
    #[schemars(range(min = 1, max = 1000), extend("x-label" = "سقف روزانه"))]
    pub daily_cap: u32,
    #[serde(default = "default_quiet_from")]
    #[schemars(range(min = 0, max = 23), extend("x-label" = "شروع ساعت سکوت", "x-hint" = "از ۰ تا ۲۳؛ بازه می‌تواند از نیمه‌شب بگذرد."))]
    pub quiet_from_hour: u8,
    #[serde(default = "default_quiet_to")]
    #[schemars(range(min = 0, max = 23), extend("x-label" = "پایان ساعت سکوت"))]
    pub quiet_to_hour: u8,
    /// Empty: the site's own zone; [`load_settings`] fills it in.
    #[serde(default)]
    #[schemars(length(max = 64), extend("x-label" = "منطقهٔ زمانی", "x-widget" = "text", "x-hint" = "مثلاً Asia/Tehran؛ خالی: منطقهٔ زمانی سایت"))]
    pub timezone: String,
    #[serde(default = "default_recontact_days")]
    #[schemars(range(min = 0, max = 365), extend("x-label" = "فاصلهٔ تماس مجدد (روز)"))]
    pub recontact_days: u32,
    #[serde(default)]
    #[schemars(length(max = 300), extend("x-label" = "نشانی پایهٔ سایت", "x-widget" = "text", "x-hint" = "مثلاً https://example.ir؛ خالی: پیام دارای پیوند تأیید نمی‌شود."))]
    pub link_base: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "ضربان پیگیری", "x-hint" = "روشن: پیگیری‌ها خودکار پیش‌نویس می‌شوند؛ چیزی بدون تأیید شما فرستاده نمی‌شود."))]
    pub pulse_enabled: bool,
    #[serde(default)]
    #[schemars(
        regex(pattern = "^([a-z0-9][a-z0-9-]{2,39})?$"),
        extend("x-label" = "برچسب پیام پیگیری", "x-widget" = "text", "x-hint" = "برچسب یک پیام آمادهٔ بانک پیام‌ها؛ خالی: پیگیری پیش‌نویس نمی‌شود.")
    )]
    pub followup_asset_tag: String,
    #[serde(default = "default_max_followups")]
    #[schemars(range(min = 0, max = 10), extend("x-label" = "حداکثر پیگیری", "x-hint" = "از ۰ تا ۱۰ پیگیری برای هر فرصت."))]
    pub max_followups: u32,
    #[serde(default = "default_stale_days")]
    #[schemars(range(min = 1, max = 365), extend("x-label" = "روز تا بی‌حرکت", "x-hint" = "فرصت باز بدون فعالیت پس از این تعداد روز بی‌حرکت علامت می‌خورد."))]
    pub stale_days: u32,
    #[serde(default)]
    #[schemars(
        regex(pattern = "^([a-z0-9][a-z0-9-]{2,39})?$"),
        extend("x-label" = "برچسب پیام درخواست معرفی", "x-widget" = "text", "x-hint" = "برچسب یک پیام آمادهٔ بانک پیام‌ها؛ خالی: درخواست معرفی پیش‌نویس نمی‌شود.")
    )]
    pub referral_asset_tag: String,
    #[serde(default = "default_referral_after_days")]
    #[schemars(range(min = 1, max = 365), extend("x-label" = "روز تا درخواست معرفی", "x-hint" = "پس از این تعداد روز از بستن قرارداد، پیش‌نویس درخواست معرفی ساخته می‌شود."))]
    pub referral_after_days: u32,
}

fn default_referral_after_days() -> u32 {
    30
}

fn default_max_followups() -> u32 {
    2
}
fn default_stale_days() -> u32 {
    30
}
fn default_daily_cap() -> u32 {
    20
}
fn default_quiet_from() -> u8 {
    21
}
fn default_quiet_to() -> u8 {
    9
}
fn default_recontact_days() -> u32 {
    14
}

impl Default for OutreachSettings {
    fn default() -> Self {
        Self {
            key: OutreachKey::Site,
            cold_sms_enabled: false,
            optout_line: String::new(),
            daily_cap: default_daily_cap(),
            quiet_from_hour: default_quiet_from(),
            quiet_to_hour: default_quiet_to(),
            timezone: String::new(),
            recontact_days: default_recontact_days(),
            link_base: String::new(),
            pulse_enabled: false,
            followup_asset_tag: String::new(),
            max_followups: default_max_followups(),
            stale_days: default_stale_days(),
            referral_asset_tag: String::new(),
            referral_after_days: default_referral_after_days(),
        }
    }
}

impl Entity for OutreachSettings {
    const TYPE: &'static str = "crm_outreach_settings";
    const LABEL: &'static str = "تنظیمات ارسال پیام";
    const LABEL_PLURAL: &'static str = "تنظیمات ارسال پیام";
    const TITLE_FIELD: &'static str = "key";
    const AUDIT_VALUES: &'static [&'static str] = &[
        "key",
        "cold_sms_enabled",
        "optout_line",
        "daily_cap",
        "quiet_from_hour",
        "quiet_to_hour",
        "timezone",
        "recontact_days",
        "link_base",
        "pulse_enabled",
        "followup_asset_tag",
        "max_followups",
        "stale_days",
        "referral_asset_tag",
        "referral_after_days",
    ];

    /// A real time zone name, distinct quiet-hour ends (equal would mean
    /// never or always quiet), an opt-out line whenever cold SMS is on, and a
    /// base address that is an `https://` origin.
    fn check(data: &Value) -> Vec<(String, String)> {
        let mut out = vec![];
        if let Some(tz) = data["timezone"].as_str()
            && !tz.is_empty()
            && tz.parse::<chrono_tz::Tz>().is_err()
        {
            out.push(("/timezone".to_owned(), "timezone".to_owned()));
        }
        if let (Some(from), Some(to)) = (
            data["quiet_from_hour"].as_u64(),
            data["quiet_to_hour"].as_u64(),
        ) && from == to
        {
            out.push(("/quiet_to_hour".to_owned(), "quiet_hours".to_owned()));
        }
        if data["cold_sms_enabled"] == true
            && data["optout_line"].as_str().unwrap_or("").trim().is_empty()
        {
            out.push(("/optout_line".to_owned(), "optout_required".to_owned()));
        }
        if let Some(base) = data["link_base"].as_str()
            && !base.is_empty()
            && (!valid_demo_url(base) || base.contains(['?', '#']))
        {
            out.push(("/link_base".to_owned(), "format".to_owned()));
        }
        out
    }

    /// Written only by `crm.outreach.settings_set` (the outreach guard).
    async fn on_created(
        tx: &mut karb_core::sdk::SqliteConnection,
        _ctx: &karb_core::sdk::Ctx,
        _id: &str,
        _data: &Value,
    ) -> anyhow::Result<()> {
        guard::settings_written(tx).await
    }

    async fn on_updated(
        tx: &mut karb_core::sdk::SqliteConnection,
        _ctx: &karb_core::sdk::Ctx,
        _id: &str,
        _data: &Value,
    ) -> anyhow::Result<()> {
        guard::settings_written(tx).await
    }

    async fn on_deleted(
        tx: &mut karb_core::sdk::SqliteConnection,
        _ctx: &karb_core::sdk::Ctx,
        _id: &str,
    ) -> anyhow::Result<()> {
        guard::settings_written(tx).await
    }
}

/// The settings row as saved, or the defaults while none has been: an empty
/// time zone stays empty. Only for writing the row back.
pub(crate) async fn stored_settings(
    conn: &mut SqliteConnection,
) -> Result<OutreachSettings, CommandError> {
    let row: Option<(String,)> =
        sqlx::query_as("SELECT data FROM crm_crm_outreach_settings LIMIT 1")
            .fetch_optional(&mut *conn)
            .await
            .map_err(anyhow::Error::from)?;
    match row {
        Some((d,)) => Ok(serde_json::from_str(&d).map_err(anyhow::Error::from)?),
        None => Ok(OutreachSettings::default()),
    }
}

/// The settings in force: [`stored_settings`] with the site's time zone where
/// the row has none. Read it in the same transaction as the decision it
/// governs.
pub async fn load_settings(conn: &mut SqliteConnection) -> Result<OutreachSettings, CommandError> {
    let mut settings = stored_settings(conn).await?;
    if settings.timezone.is_empty() {
        settings.timezone = zone_in(conn).await?.name().to_owned();
    }
    Ok(settings)
}

/// A demo address a visitor may be sent to: `https://`, a host with at least
/// two labels, no userinfo, no whitespace, at most 300 characters.
pub fn valid_demo_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    if url.len() > 300
        || !url.is_ascii()
        || url.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return false;
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.contains('@') || authority.contains('\\') {
        return false;
    }
    let host = authority.split(':').next().unwrap_or("");
    let labels: Vec<&str> = host.split('.').collect();
    labels.len() >= 2
        && labels
            .iter()
            .all(|l| !l.is_empty() && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AttachDemoInput {
    pub opportunity: String,
    pub demo_url: String,
}

/// Stores the demo address on an opportunity with a short tracking tag
/// (kept when the address changes) and notes it as a `demo` activity.
pub struct AttachDemo {
    db: Db,
}

#[async_trait]
impl Command for AttachDemo {
    const NAME: &'static str = "crm.opportunity.attach_demo";
    const DESCRIPTION: &'static str = "Attach a demo address to a sales opportunity and give it a short tracking link /d/<tag>; the tag stays when the address changes.";
    const PERMISSION: &'static str = "crm_opportunity:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = AttachDemoInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: AttachDemoInput) -> Result<Value, CommandError> {
        if !valid_demo_url(&input.demo_url) {
            return Err(CommandError::Invalid(FieldErrors::root(
                "format",
                "demo_url must be an https:// address".to_owned(),
            )));
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let found: Option<(String, i64)> =
            sqlx::query_as("SELECT data, version FROM crm_crm_opportunity WHERE id = ?")
                .bind(&input.opportunity)
                .fetch_optional(tx.conn())
                .await
                .map_err(anyhow::Error::from)?;
        let Some((data, version)) = found else {
            return Err(CommandError::EntityNotFound);
        };
        let mut data: Value = serde_json::from_str(&data).map_err(anyhow::Error::from)?;
        let mut tag = data["demo_tag"].as_str().unwrap_or("").to_owned();
        if tag.is_empty() {
            // The tag is the only secret behind the public `/d/<tag>` link.
            // The head of a UUIDv7 is a timestamp and a counter, so only the
            // last 6 hex chars (24 bits of rand_b) of each of two independent
            // ids are used: 2 x 24 = 48 random bits in 12 hex characters.
            let tail = |id: String| {
                let id = id.replace('-', "");
                id[id.len().saturating_sub(6)..].to_ascii_lowercase()
            };
            tag = format!("{}{}", tail(ctx.ids.new_id()), tail(ctx.ids.new_id()));
        }
        data["demo_url"] = json!(input.demo_url);
        data["demo_tag"] = json!(tag);
        tx.update(ctx, Opportunity::TYPE, &input.opportunity, data, version)
            .await?;
        tx.create(
            ctx,
            Activity::TYPE,
            json!({"opportunity": input.opportunity, "kind": "demo",
                   "occurred_at": ctx.clock.now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string(),
                   "summary": "پیوند دمو ثبت شد"}),
        )
        .await?;
        tx.commit().await?;
        Ok(json!({"tag": tag, "link_path": format!("/d/{tag}")}))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct MarkWonInput {
    pub opportunity: String,
    /// Whole rials; absent when the amount is not known yet.
    #[serde(default)]
    pub value_rial: Option<i64>,
}

/// Closes a deal by hand: stage `won`, the close time and amount stored, the
/// follow-up machinery cleared, one fixed-text note logged. One transaction.
pub struct MarkWon {
    db: Db,
}

#[async_trait]
impl Command for MarkWon {
    const NAME: &'static str = "crm.opportunity.mark_won";
    const DESCRIPTION: &'static str = "Move a sales opportunity to payment received, with the contract amount in rials if known; clears its follow-up. This is not payment evidence: the deal is not counted as a paying customer until a person records the payment.";
    const PERMISSION: &'static str = "crm_opportunity:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = MarkWonInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: MarkWonInput) -> Result<Value, CommandError> {
        if input.value_rial.is_some_and(|v| v < 0) {
            return Ok(json!({"refused": "value_negative"}));
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let found: Option<(String, i64)> =
            sqlx::query_as("SELECT data, version FROM crm_crm_opportunity WHERE id = ?")
                .bind(&input.opportunity)
                .fetch_optional(tx.conn())
                .await
                .map_err(anyhow::Error::from)?;
        let Some((data, version)) = found else {
            return Err(CommandError::EntityNotFound);
        };
        let mut data: Value = serde_json::from_str(&data).map_err(anyhow::Error::from)?;
        let stage = data["stage"].as_str().unwrap_or("discovered");
        if stage == "lost" || CUSTOMER_STAGES.contains(&stage) {
            return Ok(json!({"refused": "already_closed"}));
        }
        let now = ctx.clock.now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string();
        data["stage"] = json!("payment_received");
        data["won_at"] = json!(now);
        data["won_value_rial"] = json!(input.value_rial);
        data["next_follow_up"] = Value::Null;
        data["stale"] = json!(false);
        tx.update(ctx, Opportunity::TYPE, &input.opportunity, data, version)
            .await?;
        tx.create(
            ctx,
            Activity::TYPE,
            json!({"opportunity": input.opportunity, "kind": "note",
                   "occurred_at": now, "summary": "قرارداد بسته شد"}),
        )
        .await?;
        tx.commit().await?;
        Ok(json!({"stage": "payment_received", "won_at": now}))
    }
}

/// Whether `tag` has the shape `attach_demo` mints: 12 lowercase hex.
fn valid_demo_tag(tag: &str) -> bool {
    tag.len() == 12 && tag.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct OpenDemoLinkInput {
    pub tag: String,
    /// False for a preview (`HEAD`, a link-preview agent): resolve only.
    pub record: bool,
}

/// A repeat open of the same link inside this window adds no activity.
const OPEN_DEBOUNCE_MINUTES: i64 = 10;

/// `link_opened` rows of one opportunity newer than `cutoff`.
async fn recent_opens(
    conn: &mut karb_core::sdk::sqlx::SqliteConnection,
    opportunity: &str,
    cutoff: &str,
) -> Result<i64, CommandError> {
    let (n,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM crm_crm_activity
         WHERE json_extract(data, '$.opportunity') = ?
           AND json_extract(data, '$.kind') = 'link_opened'
           AND json_extract(data, '$.occurred_at') > ?",
    )
    .bind(opportunity)
    .bind(cutoff)
    .fetch_one(conn)
    .await
    .map_err(anyhow::Error::from)?;
    Ok(n)
}

/// The public `/d/<tag>` link: returns the stored demo address and, with
/// `record`, notes one `link_opened` activity (none if the opportunity has
/// one newer than ten minutes). The row holds no IP, agent or referrer.
///
/// A visitor holds only `crm:demo_open`, not `crm_activity:write`, but
/// entity writes inside a command's transaction are not checked against the
/// actor's permissions (the same as `appointment.hold`). The command itself
/// is the gate: it writes exactly one fixed-shape activity on an opportunity
/// the tag names, and nothing else, so no system actor is needed.
/// A malformed or unknown tag, an empty `demo_url` and a stored `demo_url`
/// that fails [`valid_demo_url`] (the generic entity update does not run it)
/// are all `NotFound`, and nothing is written.
pub struct OpenDemoLink {
    db: Db,
}

#[async_trait]
impl Command for OpenDemoLink {
    const NAME: &'static str = "crm.demo_link.open";
    const DESCRIPTION: &'static str = "Resolve a demo tracking link /d/<tag> to its demo address and, when asked, note a link_opened activity (at most one per ten minutes). Visitors only; reads one opportunity.";
    const PERMISSION: &'static str = "crm:demo_open";
    const AUTONOMY: Autonomy = Autonomy::Never;
    const CALLERS: &'static [karb_core::sdk::Caller] = karb_core::sdk::Caller::WITH_VISITORS;
    type Input = OpenDemoLinkInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: OpenDemoLinkInput) -> Result<Value, CommandError> {
        if !valid_demo_tag(&input.tag) {
            return Err(CommandError::EntityNotFound);
        }
        // Resolve and debounce on a read snapshot: an unknown tag, a
        // preview and a repeat open never take the site-wide write lock.
        let now = ctx.clock.now();
        let fmt = "%Y-%m-%dT%H:%M:%S%.3fZ";
        let cutoff = (now - chrono::Duration::minutes(OPEN_DEBOUNCE_MINUTES))
            .format(fmt)
            .to_string();
        let (id, url, recent) = {
            let mut read = self.db.read().await?;
            let found: Option<(String, String)> = sqlx::query_as(
                "SELECT id, data FROM crm_crm_opportunity
                 WHERE json_extract(data, '$.demo_tag') = ?
                   AND json_extract(data, '$.demo_tag') != ''",
            )
            .bind(&input.tag)
            .fetch_optional(read.conn())
            .await
            .map_err(anyhow::Error::from)?;
            let Some((id, data)) = found else {
                return Err(CommandError::EntityNotFound);
            };
            let data: Value = serde_json::from_str(&data).map_err(anyhow::Error::from)?;
            let url = data["demo_url"].as_str().unwrap_or("");
            if !valid_demo_url(url) {
                return Err(CommandError::EntityNotFound);
            }
            let recent = recent_opens(read.conn(), &id, &cutoff).await?;
            (id, url.to_owned(), recent)
        };
        if input.record && recent == 0 {
            let mut tx = self.db.write(Self::NAME).await?;
            // Re-check under the write lock: two opens may race.
            if recent_opens(tx.conn(), &id, &cutoff).await? == 0 {
                tx.create(
                    ctx,
                    Activity::TYPE,
                    json!({"opportunity": id, "kind": "link_opened",
                           "occurred_at": now.format(fmt).to_string(),
                           "summary": "پیوند دمو باز شد"}),
                )
                .await?;
                tx.commit().await?;
            }
        }
        Ok(json!({"demo_url": url}))
    }
}

/// Unique fields. The store reports a violation of an index named
/// `<table>_<field>_uq` as `<field>.taken` on that field.
const SETUP: &str = "
    CREATE UNIQUE INDEX IF NOT EXISTS crm_crm_growth_asset_tag_uq
        ON crm_crm_growth_asset (json_extract(data, '$.tag'));
    CREATE UNIQUE INDEX IF NOT EXISTS crm_crm_opportunity_demo_tag_uq
        ON crm_crm_opportunity (json_extract(data, '$.demo_tag'))
        WHERE json_extract(data, '$.demo_tag') != '';
    CREATE UNIQUE INDEX IF NOT EXISTS crm_crm_outreach_settings_key_uq
        ON crm_crm_outreach_settings (json_extract(data, '$.key'));";

pub struct Crm;

impl Module for Crm {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Business>();
        m.entity::<Contact>();
        m.entity::<Opportunity>();
        m.entity::<Activity>();
        m.entity::<GrowthAsset>();
        m.entity::<OutreachDraft>();
        m.entity::<OutreachSettings>();
        m.entity::<prospect::SiteAudit>();
        m.setup(SETUP);
        m.setup(guard::SETUP);
        m.setup(direct::SETUP);
        m.setup(history::SETUP);
        m.setup(assess::SETUP);
        m.setup(payments::SETUP);
        offer::register(m);
        notice::register(m);
        m.setup(said_no::SETUP);
        m.command_with(|db| said_no::ClosedBusinesses { db });
        m.command_with(|db| assess::SetNextStep { db });
        m.command_with(|db| first_contact::Prepare { db });
        m.command_with(|db| first_contact::Sent { db });
        m.command_with(|db| first_contact::Starters { db });
        m.command_with(|db| payments::RecordPayment { db });
        m.command_with(|db| payments::VoidPayment { db });
        m.command_with(|db| payments::Payments { db });
        m.command_with(|db| history::StageHistory { db });
        m.command_with(|db| LogActivity { db });
        m.command_with(|db| AttachDemo { db });
        m.command_with(|db| MarkWon { db });
        m.command_with(|db| OpenDemoLink { db });
        m.command_with(|db| outreach::DraftOutreach { db });
        m.command_with(|db| outreach::CheckOutreach { db });
        m.command_with(|db| outreach::ApproveOutreach { db });
        m.command_with(|db| outreach::RejectOutreach { db });
        m.command_with(|db| outreach::MarkSentOutreach { db });
        m.command_with(|db| outreach::LogReply { db });
        m.command_with(|db| outreach::ReconcileOutreach { db });
        m.command_with(|db| outreach::EraseOutreach { db });
        m.command_with(|db| outreach::SetOutreachSettings { db });
        m.command_with(|db| pulse::PulseRun { db });
        m.command_with(|db| prospect::FileProspect { db });
        m.command_with(|db| prospect::ImportProspects { db });
        m.command_with(|db| referral::ReferralAsk { db });
        for subscription in referral::SUBSCRIPTIONS {
            m.on(subscription);
        }
        m.inbox_with(|db| inbox::DraftsWaiting { db });
        // Drafts due follow-ups and flags stale
        // opportunities (the command checks that the owner switched the
        // pulse on).
        m.job(JobDecl {
            name: "crm.pulse",
            command: "crm.pulse.run",
            every: Duration::from_secs(10 * 60),
            perms: &["crm:system"],
            lane: Lane::Default,
        });
    }
}

mod assess;
mod channel;
pub mod direct;
pub mod first_contact;
mod guard;
mod history;
mod inbox;
pub mod notice;
mod nudge;
mod offer;
mod payments;
pub use nudge::{NUDGE_TEXT, Nudge, nudge_target, unreminded_offers};
pub use offer::{MAX_VALID_DAYS, OfferReply};
mod prospect;
mod said_no;
pub use channel::Channel;
/// The outreach guard's boot SQL (tables, seal reset, monotone backfill);
/// public so a test can run it again as a reboot would.
#[doc(hidden)]
pub use guard::SETUP as GUARD_SETUP;
pub use prospect::{AuditStatus, SiteAudit};
pub mod outreach;
pub use outreach::check_limits;
mod pulse;
mod referral;
pub use pulse::{FOLLOWUP_REASON, REFERRAL_REASON};

#[cfg(test)]
mod tests;
