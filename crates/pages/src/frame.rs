//! `pages.frame`: what stands around every public page, of this program's
//! groups. A group that cannot be read is `null` here,
//! and said in the log; the reader then takes the default.

use crate::settings::chrome::ChromeSettings;
use crate::settings::phone::PhoneSettings;
use crate::settings::site::SiteSettings;
use karb_core::sdk::{CommandError, NamedRead, Read, Value, json};

pub(crate) fn read() -> NamedRead {
    NamedRead::new("pages.frame")
        .value("site")
        .gives(&[
            "name",
            "tagline",
            "show_tagline",
            "logo_file",
            "favicon_file",
            "primary_color",
        ])
        .value("chrome")
        .gives(&["json"])
        .value("phone")
        .gives(&[
            "fold_menu",
            "action_bar",
            "bar_phone",
            "bar_book_href",
            "bar_call_label",
            "bar_book_label",
        ])
        .load(|read, _| Box::pin(frame(read)))
}

async fn frame(read: &mut Read) -> Result<Value, CommandError> {
    let site = read.settings::<SiteSettings>().await.and_then(value_of);
    let site = site.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "site settings unreadable; the last good ones stay");
        Value::Null
    });
    // The chrome is one text: it holds lists, which a field cannot.
    let chrome = read.settings::<ChromeSettings>().await;
    let chrome = chrome
        .and_then(value_of)
        .map(|v| json!({ "json": v.to_string() }));
    let chrome = chrome.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "chrome settings unreadable; using defaults");
        Value::Null
    });
    let phone = read.settings::<PhoneSettings>().await.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "phone settings unreadable; the features stay off");
        PhoneSettings::default()
    });
    Ok(json!({
        "site": site,
        "chrome": chrome,
        "phone": given(phone),
    }))
}

fn value_of<G: serde::Serialize>(group: G) -> Result<Value, CommandError> {
    Ok(serde_json::to_value(group).map_err(karb_core::sdk::anyhow::Error::from)?)
}

/// The number and what goes with it leave only while the bar is on: they are
/// on every page then, and nowhere otherwise.
fn given(phone: PhoneSettings) -> Value {
    let on = phone.action_bar;
    let of = |v: Option<String>| v.filter(|_| on);
    json!({
        "fold_menu": phone.fold_menu,
        "action_bar": on,
        "bar_phone": of(phone.bar_phone),
        "bar_book_href": of(phone.bar_book_href),
        "bar_call_label": of(phone.bar_call_label),
        "bar_book_label": of(phone.bar_book_label),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bar_that_is_off_gives_no_number() {
        let mut phone = PhoneSettings {
            bar_phone: Some("02100000000".into()),
            bar_book_href: Some("/book".into()),
            ..Default::default()
        };
        let off = given(phone.clone());
        assert!(off["bar_phone"].is_null() && off["bar_book_href"].is_null());
        phone.action_bar = true;
        assert_eq!(given(phone)["bar_phone"], "02100000000");
    }

    /// A field added to the group and not given here would be lost to a page.
    #[test]
    fn the_site_part_gives_every_field_of_the_group() {
        let stored = serde_json::to_value(SiteSettings::default()).unwrap();
        let fields: Vec<&String> = stored.as_object().unwrap().keys().collect();
        assert_eq!(fields.len(), 6, "{fields:?}");
    }
}
