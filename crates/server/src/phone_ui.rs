//! The `phone` settings group: what a visitor on a phone gets on top of the
//! page (spec 2026-12-22-ui-shape-phone-menu-and-action-bar). Everything is
//! off until the owner switches it on, and a site with it off renders the
//! same bytes as without the group.
//!
//! It lives here, in the server, and not in the kernel's `chrome` group, so
//! that an older binary ignores the row instead of losing the whole header.

use karb_core::command::FieldErrors;
use karb_core::settings::SettingsGroup;
use karb_core::text::Lang;
use minijinja::{Value, context};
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

impl PhoneSettings {
    /// What the page draws (`site.bar`): nothing unless the bar is on and has
    /// a target. `prefix` is the page's language (`/en`, or empty).
    pub(crate) fn bar(&self, prefix: &str, lang: Lang) -> Value {
        let call = self
            .bar_phone
            .as_deref()
            .map(|p| format!("tel:{}", p.replace([' ', '-'], "")));
        let book = self.bar_book_href.as_deref().map(|href| {
            if prefix.is_empty() {
                href.to_owned()
            } else {
                crate::language::localize(prefix, href)
            }
        });
        if !self.action_bar || (call.is_none() && book.is_none()) {
            return Value::UNDEFINED;
        }
        let word = |own: &Option<String>, key: &str| {
            own.clone()
                .unwrap_or_else(|| crate::wording::t(lang, key).to_owned())
        };
        context! {
            call => call,
            book => book,
            call_label => word(&self.bar_call_label, "bar_call"),
            book_label => word(&self.bar_book_label, "bar_book"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_language_gets_its_own_booking_address_and_words() {
        let phone = PhoneSettings {
            action_bar: true,
            bar_book_href: Some("/nobat".into()),
            ..Default::default()
        };
        let bar = phone.bar("/en", Lang::En);
        assert_eq!(bar.get_attr("book").unwrap().as_str(), Some("/en/nobat"));
        assert_eq!(bar.get_attr("book_label").unwrap().as_str(), Some("Book"));
    }
}
