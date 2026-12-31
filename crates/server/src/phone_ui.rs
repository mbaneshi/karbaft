//! What a visitor on a phone gets on top of the page, drawn from the `phone`
//! settings group (`karb_pages::settings::phone`).

use karb_core::text::Lang;
use karb_pages::settings::phone::PhoneSettings;
use minijinja::{Value, context};

/// What the page draws (`site.bar`): nothing unless the bar is on and has
/// a target. `prefix` is the page's language (`/en`, or empty).
pub(crate) fn bar(phone: &PhoneSettings, prefix: &str, lang: Lang) -> Value {
    let call = phone.bar_phone.as_deref().map(|p| format!("tel:{p}"));
    let book = phone.bar_book_href.as_deref().map(|href| {
        if prefix.is_empty() {
            href.to_owned()
        } else {
            crate::language::localize(prefix, href)
        }
    });
    if !phone.action_bar || (call.is_none() && book.is_none()) {
        return Value::UNDEFINED;
    }
    let word = |own: &Option<String>, key: &str| {
        own.clone()
            .unwrap_or_else(|| crate::wording::t(lang, key).to_owned())
    };
    context! {
        call => call,
        book => book,
        call_label => word(&phone.bar_call_label, "bar_call"),
        book_label => word(&phone.bar_book_label, "bar_book"),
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
        let bar = bar(&phone, "/en", Lang::En);
        assert_eq!(bar.get_attr("book").unwrap().as_str(), Some("/en/nobat"));
        assert_eq!(bar.get_attr("book_label").unwrap().as_str(), Some("Book"));
    }
}
