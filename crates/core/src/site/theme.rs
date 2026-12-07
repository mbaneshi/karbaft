//! Theme tokens: the kernel settings group `theme`, read by the renderer.

use crate::settings::SettingsGroup;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ThemeTokens {
    #[schemars(
        regex(pattern = "^#[0-9A-Fa-f]{6}$"),
        extend("x-label" = "رنگ اصلی", "x-widget" = "color")
    )]
    pub primary: String,
    #[schemars(
        regex(pattern = "^#[0-9A-Fa-f]{6}$"),
        extend("x-label" = "رنگ تأکید", "x-widget" = "color")
    )]
    pub accent: String,
    #[schemars(range(max = 32), extend("x-label" = "گردی گوشه‌ها"))]
    pub radius: u8,
    #[schemars(range(min = 0.5, max = 2.0), extend("x-label" = "مقیاس متن"))]
    pub scale: f32,
}

impl Default for ThemeTokens {
    fn default() -> Self {
        ThemeTokens {
            primary: "#16235A".into(),
            accent: "#C8553D".into(),
            radius: 8,
            scale: 1.0,
        }
    }
}

impl SettingsGroup for ThemeTokens {
    const GROUP: &'static str = "theme";
    const LABEL: &'static str = "پوسته";
    const AUDIT_VALUES: &'static [&'static str] = &["primary", "accent", "radius", "scale"];
}
