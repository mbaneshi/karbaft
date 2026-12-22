use super::SettingsGroup;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

// `primary_color` is kept (stored rows and packs carry it) but hidden: the
// public site's colours come from the `theme` group alone, so a second
// colour here would only mislead. The site screen shows the colours in
// effect instead.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["name", "tagline", "show_tagline", "logo_file", "favicon_file", "blog_details"]))]
pub struct SiteSettings {
    #[schemars(
        length(min = 1, max = 120),
        extend("x-label" = "نام سایت", "x-widget" = "text")
    )]
    pub name: String,
    #[schemars(length(max = 200), extend("x-label" = "شعار", "x-widget" = "text"))]
    pub tagline: String,
    #[schemars(
        regex(pattern = "^#[0-9a-fA-F]{6}$"),
        extend("x-label" = "رنگ اصلی", "x-widget" = "color", "x-hidden" = true)
    )]
    pub primary_color: String,
    #[schemars(extend(
        "x-label" = "نمایش شعار",
        "x-widget" = "boolean",
        "x-hint" = "شعار زیر نام سایت در صفحهٔ اول نشان داده شود یا نه."
    ))]
    pub show_tagline: bool,
    /// The site's logo: the id of a stored `media` file (public at
    /// `/media/{id}?w=<px>`). Templates read it as `site.logo_file`.
    #[serde(default)]
    #[schemars(
        regex(pattern = "^[0-9A-Za-z-]{1,64}$"),
        extend(
            "x-label" = "نشان (لوگو)",
            "x-widget" = "image_file",
            "x-hint" = "کنار نام سایت در سربرگ و پانویس دیده می‌شود. تصویر مربعی یا افقی، PNG یا WebP."
        )
    )]
    pub logo_file: Option<String>,
    /// The browser-tab icon: the id of a stored `media` file. Templates
    /// read it as `site.favicon_file`.
    #[serde(default)]
    #[schemars(
        regex(pattern = "^[0-9A-Za-z-]{1,64}$"),
        extend(
            "x-label" = "آیکون زبانهٔ مرورگر",
            "x-widget" = "image_file",
            "x-hint" = "تصویر کوچک مربعی که کنار عنوان سایت در زبانهٔ مرورگر دیده می‌شود."
        )
    )]
    pub favicon_file: Option<String>,
    /// Dates and summaries in the blog. Off where the setting is absent, so
    /// an existing site keeps its blog as it was; a new site starts with it on.
    #[serde(default)]
    #[schemars(extend(
        "x-label" = "تاریخ و خلاصه در وبلاگ",
        "x-widget" = "boolean",
        "x-hint" = "تاریخ هر نوشته و خلاصهٔ آن در فهرست وبلاگ نشان داده شود."
    ))]
    pub blog_details: bool,
}

impl Default for SiteSettings {
    fn default() -> Self {
        SiteSettings {
            name: "سایت من".into(),
            tagline: String::new(),
            primary_color: "#16235A".into(),
            show_tagline: true,
            logo_file: None,
            favicon_file: None,
            blog_details: false,
        }
    }
}

impl SettingsGroup for SiteSettings {
    const GROUP: &'static str = "site";
    const AUDIT_VALUES: &'static [&'static str] = &[
        "name",
        "tagline",
        "primary_color",
        "show_tagline",
        "logo_file",
        "favicon_file",
        "blog_details",
    ];
    const LABEL: &'static str = "نام و شعار سایت";
}
