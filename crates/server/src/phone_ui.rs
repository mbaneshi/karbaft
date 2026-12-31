//! The `phone` settings group: what a visitor on a phone gets on top of the
//! page (spec 2026-12-22-ui-shape-phone-menu-and-action-bar). Everything is
//! off until the owner switches it on, and a site with it off renders the
//! same bytes as without the group.
//!
//! It lives here, in the server, and not in the kernel's `chrome` group, so
//! that an older binary ignores the row instead of losing the whole header.

use karb_core::text::Lang;
pub use karb_packs::phone::PhoneSettings;
use minijinja::{Value, context};

/// What the page draws of the group.
pub(crate) trait Bar {
    fn bar(&self, prefix: &str, lang: Lang) -> Value;
}

impl Bar for PhoneSettings {
    /// What the page draws (`site.bar`): nothing unless the bar is on and has
    /// a target. `prefix` is the page's language (`/en`, or empty).
    fn bar(&self, prefix: &str, lang: Lang) -> Value {
        let call = self.bar_phone.as_deref().map(|p| format!("tel:{p}"));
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
