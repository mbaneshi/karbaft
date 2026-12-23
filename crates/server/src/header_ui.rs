//! The `header` settings group: how the public header behaves (item 5-2 of
//! spec 2026-12-22-ui-shape-motion). Off until the owner switches it on, and a
//! site with it off renders the same bytes as without the group.
//!
//! It lives here, in the server, and not in the kernel's `chrome` group, so
//! that an older binary ignores the row instead of losing the whole header.

use karb_core::settings::SettingsGroup;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HeaderSettings {
    /// The header stays in view from the tablet screen up.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[schemars(extend(
        "x-label" = "سربرگ هنگام پیمایش بماند",
        "x-hint" = "از اندازهٔ تبلت به بالا"
    ))]
    pub stay: bool,
}

impl SettingsGroup for HeaderSettings {
    const GROUP: &'static str = "header";
    const LABEL: &'static str = "رفتار سربرگ";
    const AUDIT_VALUES: &'static [&'static str] = &["stay"];

    /// An emptied switch of the form is no field at all.
    fn upgrade(mut value: serde_json::Value) -> serde_json::Value {
        if let Some(group) = value.as_object_mut() {
            group.retain(|_, v| !(v.is_null() || v.as_str() == Some("")));
        }
        value
    }
}
