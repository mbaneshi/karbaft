//! What a visitor on a phone gets on top of the page, drawn from what
//! `pages.frame` gives of the `phone` settings group.

use karb_core::sdk::Lang;
use karb_public::{Phone, render::Host};
use minijinja::{Value, context};

/// What the page draws (`site.bar`): nothing unless the bar is on and has
/// a target. `book` is the booking address in the page's language.
pub(crate) fn bar(phone: &Phone, book: Option<String>, words: Host, lang: Lang) -> Value {
    let call = phone.bar_phone.as_deref().map(|p| format!("tel:{p}"));
    if !phone.action_bar || (call.is_none() && book.is_none()) {
        return Value::UNDEFINED;
    }
    let word = |own: &Option<String>, key: &str| {
        own.clone()
            .unwrap_or_else(|| (words.words)(lang, key).to_owned())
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
        let phone = Phone {
            action_bar: true,
            bar_book_href: Some("/nobat".into()),
            ..Default::default()
        };
        let book = crate::language::localize("/en", "/nobat");
        let bar = bar(&phone, Some(book), crate::render::HOST, Lang::En);
        assert_eq!(bar.get_attr("book").unwrap().as_str(), Some("/en/nobat"));
        assert_eq!(bar.get_attr("book_label").unwrap().as_str(), Some("Book"));
    }
}
