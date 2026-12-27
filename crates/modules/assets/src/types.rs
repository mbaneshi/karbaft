//! What is said about one stored file. The bytes are the kernel's; the only
//! link is `object_id`. Consent is not here (`store`): it can name people.

use crate::store;
use karb_core::sdk::{Ctx, Entity, SqliteConnection, Value, anyhow};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(
    inline,
    extend("x-labels" = [
        "کار خودمان", "CC BY", "CC BY-SA", "CC BY-NC", "CC BY-NC-SA",
        "مالکیت عمومی", "با اجازه", "نامعلوم"
    ])
)]
pub enum LicenceKind {
    Own,
    CcBy,
    CcBySa,
    CcByNc,
    CcByNcSa,
    PublicDomain,
    Licensed,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = [
        "title", "alt", "caption", "description", "tags", "language", "source_url", "author",
        "licence_kind", "licence_text", "attribution", "group", "pair_id", "sort",
        "archived", "focal_x", "focal_y"
    ],
    "x-icon" = "folder",
    "x-section" = "content",
    "x-menu" = false,
    "x-description" = "نام، متن جایگزین، برچسب و منبع هر پرونده."
))]
pub struct Asset {
    /// The stored file this row describes.
    #[schemars(length(min = 1, max = 64), extend("x-label" = "پرونده", "x-hidden" = true))]
    pub object_id: String,
    /// Copied when the row is made, for search.
    #[serde(default)]
    #[schemars(length(max = 300), extend("x-label" = "نام پرونده", "x-hidden" = true))]
    pub filename: String,
    #[serde(default)]
    #[schemars(length(max = 120), extend("x-label" = "گونه", "x-hidden" = true))]
    pub content_type: String,
    #[serde(default)]
    #[schemars(length(max = 200), extend("x-label" = "عنوان", "x-widget" = "text"))]
    pub title: String,
    #[serde(default)]
    #[schemars(length(max = 500), extend("x-label" = "متن جایگزین", "x-widget" = "text"))]
    pub alt: String,
    #[serde(default)]
    #[schemars(length(max = 1000), extend("x-label" = "زیرنویس", "x-widget" = "textarea"))]
    pub caption: String,
    #[serde(default)]
    #[schemars(length(max = 4000), extend("x-label" = "توضیح", "x-widget" = "textarea"))]
    pub description: String,
    #[serde(default)]
    #[schemars(
        length(max = 300),
        extend("x-label" = "برچسب‌ها", "x-widget" = "text", "x-hint" = "با ویرگول جدا کنید.")
    )]
    pub tags: String,
    #[serde(default)]
    #[schemars(length(max = 20), extend("x-label" = "زبان", "x-widget" = "text"))]
    pub language: String,
    #[serde(default)]
    #[schemars(length(max = 2000), extend("x-label" = "نشانی منبع", "x-widget" = "link"))]
    pub source_url: Option<String>,
    #[serde(default)]
    #[schemars(length(max = 200), extend("x-label" = "پدیدآورنده", "x-widget" = "text"))]
    pub author: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "پروانه"))]
    pub licence_kind: LicenceKind,
    #[serde(default)]
    #[schemars(length(max = 1000), extend("x-label" = "متن پروانه", "x-widget" = "textarea"))]
    pub licence_text: String,
    #[serde(default)]
    #[schemars(length(max = 300), extend("x-label" = "متن ذکر منبع", "x-widget" = "text"))]
    pub attribution: String,
    #[serde(default)]
    #[schemars(length(max = 100), extend("x-label" = "گروه", "x-widget" = "text"))]
    pub group: String,
    /// The other half of a before-and-after pair, by its stored file id.
    #[serde(default)]
    #[schemars(length(max = 64), extend("x-label" = "جفت", "x-widget" = "text"))]
    pub pair_id: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "ترتیب"))]
    pub sort: i64,
    #[serde(default)]
    #[schemars(extend("x-label" = "بایگانی"))]
    pub archived: bool,
    #[serde(default)]
    #[schemars(range(min = 0.0, max = 1.0), extend("x-label" = "نقطهٔ مهم، افقی"))]
    pub focal_x: Option<f64>,
    #[serde(default)]
    #[schemars(range(min = 0.0, max = 1.0), extend("x-label" = "نقطهٔ مهم، عمودی"))]
    pub focal_y: Option<f64>,
}

impl Entity for Asset {
    const TYPE: &'static str = "assets_asset";
    const LABEL: &'static str = "شرح پرونده";
    const LABEL_PLURAL: &'static str = "شرح پرونده‌ها";
    const TITLE_FIELD: &'static str = "title";
    /// Alt text and captions can name people: never logged (K6).
    const AUDIT_VALUES: &'static [&'static str] = &["title", "licence_kind", "archived", "group"];

    async fn on_created(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        store::reindex(tx, id, data).await
    }

    async fn on_updated(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        store::reindex(tx, id, data).await
    }

    async fn on_deleted(tx: &mut SqliteConnection, _ctx: &Ctx, id: &str) -> anyhow::Result<()> {
        store::remove(tx, id).await
    }
}
