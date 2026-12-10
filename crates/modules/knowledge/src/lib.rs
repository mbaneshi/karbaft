//! Knowledge: durable business knowledge (sources, kept verbatim) and a
//! small retrieval contract over a Persian-normalised SQLite FTS5 index.
//!
//! A source (`kb_source`) holds its original text in `content`; creating or
//! updating it re-cuts its chunks, deleting it removes them (entity hooks,
//! inside the same transaction, so the source's own events audit all three).
//! [`retrieve`] returns ranked chunks with their source references; what it
//! returns is untrusted data ([`UNTRUSTED_NOTICE`]) and grants nothing.
//!
//! Uses the engine only through `karb_core::sdk` (the boundary test
//! enforces it). Guide: docs/guides/new-karb.md.

pub mod chunk;
pub mod normalise;
pub mod store;

pub use store::{Filters, Hit, UNTRUSTED_NOTICE, retrieve};

use karb_core::sdk::{Ctx, Entity, Module, ModuleBuilder, SqliteConnection, Value, anyhow};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(
    inline,
    extend("x-labels" = ["یادداشت", "وب‌سایت", "سند", "پژوهش", "مستند سرویس‌دهنده"])
)]
pub enum SourceKind {
    #[default]
    Note,
    Website,
    Document,
    Research,
    ProviderDoc,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["بررسی‌نشده", "تأییدشده", "ردشده"]))]
pub enum Verification {
    #[default]
    Unverified,
    Verified,
    Rejected,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(
    inline,
    extend("x-labels" = ["داخلی", "از کاربر", "ادعای بیرونی", "ساختهٔ هوش مصنوعی"])
)]
pub enum Trust {
    Internal,
    #[default]
    UserProvided,
    ExternalClaim,
    AiGenerated,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["فارسی", "انگلیسی", "آمیخته"]))]
pub enum Language {
    #[default]
    Fa,
    En,
    Mixed,
}

/// One source of business knowledge. `content` is the original text, kept
/// verbatim; the search index holds a normalised copy of its chunks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = [
        "title", "kind", "content", "url", "file", "tags", "language", "trust",
        "verification", "owner", "collected_at", "rights", "restricted"
    ],
    "x-icon" = "database",
    "x-section" = "content",
    "x-description" = "منبع‌های دانش کسب‌وکار، با متن اصلی، اعتبار و وضعیت بررسی؛ دستیار و بخش‌های دیگر از آن جست‌وجو می‌کنند."
))]
pub struct Source {
    #[schemars(length(min = 1, max = 200), extend("x-label" = "عنوان", "x-widget" = "text"))]
    pub title: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "نوع"))]
    pub kind: SourceKind,
    #[schemars(
        length(max = 400000),
        extend(
            "x-label" = "متن",
            "x-widget" = "textarea",
            "x-hint" = "متن اصلی، همان‌طور که هست. برای فایل متنی، markdown یا متن PDF، متن آن را این‌جا بگذارید."
        )
    )]
    pub content: String,
    #[serde(default)]
    #[schemars(length(max = 2000), extend("x-label" = "نشانی", "x-widget" = "link"))]
    pub url: Option<String>,
    /// A media-library reference; no second storage.
    #[serde(default)]
    #[schemars(
        length(max = 200),
        extend("x-label" = "فایل", "x-widget" = "text", "x-hint" = "شناسهٔ فایل در کتابخانهٔ رسانه، اگر از فایل آمده است.")
    )]
    pub file: Option<String>,
    #[serde(default)]
    #[schemars(
        length(max = 300),
        extend("x-label" = "برچسب‌ها", "x-widget" = "text", "x-hint" = "با ویرگول جدا کنید.")
    )]
    pub tags: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "زبان"))]
    pub language: Language,
    #[serde(default)]
    #[schemars(extend("x-label" = "اعتبار"))]
    pub trust: Trust,
    #[serde(default)]
    #[schemars(extend("x-label" = "بررسی"))]
    pub verification: Verification,
    #[serde(default)]
    #[schemars(length(max = 120), extend("x-label" = "مسئول", "x-widget" = "text"))]
    pub owner: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "تاریخ گردآوری", "x-widget" = "datetime"))]
    pub collected_at: Option<String>,
    #[serde(default)]
    #[schemars(length(max = 500), extend("x-label" = "حق استفاده", "x-widget" = "text"))]
    pub rights: Option<String>,
    #[serde(default)]
    #[schemars(extend(
        "x-label" = "محدود",
        "x-hint" = "فقط کسانی که دسترسی منبع‌های محدود را دارند (مالک) در جست‌وجو آن را می‌بینند."
    ))]
    pub restricted: bool,
}

/// Seeing restricted sources in search; the owner (`*:*`) has it.
pub const PERM_RESTRICTED: &str = "kb_source:restricted";

impl Entity for Source {
    const TYPE: &'static str = "kb_source";
    const LABEL: &'static str = "منبع دانش";
    const LABEL_PLURAL: &'static str = "منبع‌های دانش";
    const TITLE_FIELD: &'static str = "title";
    /// Metadata only: the text itself may quote personal data.
    const AUDIT_VALUES: &'static [&'static str] = &[
        "title",
        "kind",
        "trust",
        "verification",
        "language",
        "restricted",
    ];

    async fn on_created(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        store::reindex(tx, id, data).await?;
        Ok(())
    }
}

pub struct Knowledge;

impl Module for Knowledge {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Source>();
    }
}
