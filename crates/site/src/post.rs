use karb_base::slug::slug_ok;
use karb_core::entity::{Entity, PublicRule};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["title", "slug", "body", "published", "published_at"],
    "x-icon" = "article",
    "x-description" = "نوشته‌ها و خبرهای سایت."
))]
pub struct Post {
    #[schemars(extend("x-label" = "نشانی", "x-widget" = "text"))]
    pub slug: String,
    #[schemars(
        length(min = 1, max = 200),
        extend("x-label" = "عنوان", "x-widget" = "text")
    )]
    pub title: String,
    #[schemars(extend("x-label" = "متن", "x-widget" = "markdown"))]
    pub body: String,
    #[schemars(extend("x-label" = "منتشر شود"))]
    pub published: bool,
    /// UTC ISO-8601 (`2026-12-07T12:22:55.569Z`); the dashboard picks it on
    /// the Jalali calendar in the site's timezone (`x-widget: datetime`).
    #[schemars(extend("x-label" = "زمان انتشار", "x-widget" = "datetime"))]
    pub published_at: Option<String>,
}

impl Entity for Post {
    const TYPE: &'static str = "post";
    const LABEL: &'static str = "نوشته";
    const LABEL_PLURAL: &'static str = "وبلاگ";
    const TITLE_FIELD: &'static str = "title";
    const PUBLIC: Option<PublicRule> = Some(PublicRule {
        flag: Some("published"),
        through: &[],
        fields: &["slug", "title", "body", "published_at"],
    });
    /// Every field: post content is not personal, and revisions restore from these.
    const AUDIT_VALUES: &'static [&'static str] =
        &["slug", "title", "body", "published", "published_at"];

    fn check(data: &Value) -> Vec<(String, String)> {
        if slug_ok(data["slug"].as_str().unwrap_or("")) {
            vec![]
        } else {
            vec![("/slug".to_owned(), "slug".to_owned())]
        }
    }
}
