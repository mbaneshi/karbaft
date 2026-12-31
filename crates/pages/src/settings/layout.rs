//! The `layout` settings group: the page builder's switch (UI primitives
//! stage 5b-2, ADR 0038). It decides what the editor and `page.change` offer
//! (new containers), never what renders; switching it off hides nothing.

use karb_core::sdk::SettingsGroup;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["enabled"]))]
pub struct LayoutSettings {
    /// Offer containers in the page editor and to the assistant.
    #[serde(default)]
    #[schemars(extend(
        "x-label" = "صفحه‌ساز (نسخهٔ آزمایشی)",
        "x-widget" = "boolean",
        "x-hint" = "چیدن آزاد صفحه با پشته، شبکه و کادر. خاموش کردن آن چیزی از صفحه‌ها پاک نمی‌کند."
    ))]
    pub enabled: bool,
}

impl SettingsGroup for LayoutSettings {
    const GROUP: &'static str = "layout";
    const LABEL: &'static str = "صفحه‌ساز";
    const AUDIT_VALUES: &'static [&'static str] = &["enabled"];
}
