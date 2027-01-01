//! The `phone` settings group: what a visitor on a phone gets on top of the
//! page (spec 2026-12-22-ui-shape-phone-menu-and-action-bar). Everything is
//! off until the owner switches it on, and a site with it off renders the
//! same bytes as without the group.
//!
//! It is a group of its own, and not part of the `chrome` group, so that an
//! older binary ignores the row instead of losing the whole header.

use karb_core::sdk::{FieldErrors, SettingsGroup};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = [
    "fold_menu", "action_bar", "bar_phone", "bar_book_href", "bar_call_label", "bar_book_label"
]))]
pub struct PhoneSettings {
    /// The header's links behind a «menu» button on a phone's screen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[schemars(extend("x-label" = "منوی تاشو روی گوشی"))]
    pub fold_menu: bool,
    /// A bar with "call" and "book" at the bottom of a phone's screen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[schemars(extend("x-label" = "نوار تماس و نوبت پایین صفحه"))]
    pub action_bar: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        regex(pattern = "^[0-9+\\- ]{4,20}$"),
        extend("x-label" = "شمارهٔ دکمهٔ تماس")
    )]
    pub bar_phone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        regex(pattern = "^(/($|[^/\\\\])|https://)"),
        extend("x-label" = "پیوند دکمهٔ نوبت", "x-widget" = "link")
    )]
    pub bar_book_href: Option<String>,
    /// Empty: the page language's own word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        length(min = 1, max = 16),
        extend("x-label" = "متن دکمهٔ تماس (خالی یعنی «تماس»)")
    )]
    pub bar_call_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        length(min = 1, max = 16),
        extend("x-label" = "متن دکمهٔ نوبت (خالی یعنی «نوبت بگیرید»)")
    )]
    pub bar_book_label: Option<String>,
}

impl SettingsGroup for PhoneSettings {
    const GROUP: &'static str = "phone";
    const LABEL: &'static str = "نمایش روی گوشی";
    const AUDIT_VALUES: &'static [&'static str] = &[
        "fold_menu",
        "action_bar",
        "bar_book_href",
        "bar_call_label",
        "bar_book_label",
    ];

    /// An emptied field of the form is no field at all.
    fn upgrade(mut value: serde_json::Value) -> serde_json::Value {
        if let Some(group) = value.as_object_mut() {
            group.retain(|_, v| !(v.is_null() || v.as_str() == Some("")));
        }
        value
    }

    /// A bar needs something to do.
    fn check(&self) -> Result<(), FieldErrors> {
        if !self.action_bar || self.bar_phone.is_some() || self.bar_book_href.is_some() {
            return Ok(());
        }
        let mut e = FieldErrors::default();
        for field in ["/bar_phone", "/bar_book_href"] {
            e.insert(
                field.into(),
                "required".into(),
                "the bar needs a phone number or a booking address".into(),
            );
        }
        Err(e)
    }
}
