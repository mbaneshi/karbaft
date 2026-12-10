use super::SettingsGroup;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["name", "tagline", "show_tagline", "primary_color"]))]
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
        extend("x-label" = "رنگ اصلی", "x-widget" = "color")
    )]
    pub primary_color: String,
    #[schemars(extend("x-label" = "نمایش شعار", "x-widget" = "boolean"))]
    pub show_tagline: bool,
}

impl Default for SiteSettings {
    fn default() -> Self {
        SiteSettings {
            name: "سایت من".into(),
            tagline: String::new(),
            primary_color: "#16235A".into(),
            show_tagline: true,
        }
    }
}

impl SettingsGroup for SiteSettings {
    const GROUP: &'static str = "site";
    const AUDIT_VALUES: &'static [&'static str] =
        &["name", "tagline", "primary_color", "show_tagline"];
    const LABEL: &'static str = "نام و شعار سایت";
}
