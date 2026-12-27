//! The `footer` settings group: the grouped footer (spec
//! 2026-12-23-ui-shape-footer-and-menu-groups). Address, hours, titled link
//! groups and social links. The note, the extra links, the seal and the
//! credit stay in the `chrome` group and are drawn in both layouts.
//!
//! It is a group of its own, not new fields of `chrome`, so that an older
//! binary ignores the row and keeps the whole header and footer.

use super::chrome::MenuItem;
use crate::command::FieldErrors;
use crate::settings::SettingsGroup;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["days", "hours"]))]
pub struct FooterHours {
    #[schemars(length(min = 1, max = 60), extend("x-label" = "روزها"))]
    pub days: String,
    #[schemars(length(min = 1, max = 80), extend("x-label" = "ساعت‌ها"))]
    pub hours: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "links"]))]
pub struct FooterGroup {
    #[schemars(length(min = 1, max = 30), extend("x-label" = "عنوان دسته"))]
    pub title: String,
    #[serde(default)]
    #[schemars(length(max = 6), extend("x-label" = "پیوندها"))]
    pub links: Vec<MenuItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = [
    "اینستاگرام", "تلگرام", "واتساپ", "بله", "ایتا", "روبیکا", "آپارات", "لینکدین"
]))]
pub enum Network {
    Instagram,
    Telegram,
    Whatsapp,
    Bale,
    Eitaa,
    Rubika,
    Aparat,
    Linkedin,
}

impl Network {
    /// The hosts a link to this network may sit on.
    fn hosts(self) -> &'static [&'static str] {
        match self {
            Network::Instagram => &["instagram.com"],
            Network::Telegram => &["t.me", "telegram.me"],
            Network::Whatsapp => &["wa.me", "api.whatsapp.com", "chat.whatsapp.com"],
            Network::Bale => &["ble.ir"],
            Network::Eitaa => &["eitaa.com"],
            Network::Rubika => &["rubika.ir"],
            Network::Aparat => &["aparat.com"],
            Network::Linkedin => &["linkedin.com"],
        }
    }

    /// An `https` address on this network's own host, with a path.
    fn owns(self, href: &str) -> bool {
        let Some((host, path)) = href
            .strip_prefix("https://")
            .and_then(|r| r.split_once('/'))
        else {
            return false;
        };
        let host = host.strip_prefix("www.").unwrap_or(host);
        !path.is_empty() && !href.contains(char::is_whitespace) && self.hosts().contains(&host)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["network", "href"]))]
pub struct SocialLink {
    #[schemars(extend("x-label" = "شبکه"))]
    pub network: Network,
    #[schemars(length(max = 200), extend("x-label" = "نشانی صفحه (https://…)"))]
    pub href: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["groups", "address", "phone", "hours", "link_groups", "social"]))]
pub struct FooterSettings {
    /// Draw the footer as groups; with nothing filled in below, the footer
    /// stays as it is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[schemars(extend(
        "x-label" = "پایین صفحهٔ دسته‌بندی‌شده",
        "x-hint" = "متن پانویس، پیوندهای اضافه، نماد اعتماد و نام طراح در «بالا و پایین صفحه» تنظیم می‌شوند."
    ))]
    pub groups: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1, max = 300), extend("x-label" = "نشانی"))]
    pub address: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(
        regex(pattern = "^[0-9\\u06F0-\\u06F9\\u0660-\\u0669+\\- ]{4,20}$"),
        extend("x-label" = "تلفن")
    )]
    pub phone: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = 7), extend("x-label" = "ساعت کاری"))]
    pub hours: Vec<FooterHours>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = 3), extend("x-label" = "دسته‌های پیوند"))]
    pub link_groups: Vec<FooterGroup>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = 6), extend("x-label" = "شبکه‌های اجتماعی"))]
    pub social: Vec<SocialLink>,
}

impl FooterSettings {
    /// Whether the page draws the grouped footer: switched on, with at least
    /// one thing to put in it.
    pub fn draws_groups(&self) -> bool {
        self.groups
            && (self.address.is_some()
                || self.phone.is_some()
                || !self.hours.is_empty()
                || !self.social.is_empty()
                || self.link_groups.iter().any(|g| !g.links.is_empty()))
    }
}

impl SettingsGroup for FooterSettings {
    const GROUP: &'static str = "footer";
    const LABEL: &'static str = "پایین صفحهٔ دسته‌بندی‌شده";
    const AUDIT_VALUES: &'static [&'static str] = &[
        "groups",
        "address",
        "phone",
        "hours",
        "link_groups",
        "social",
    ];

    /// An emptied field of the form is no field at all.
    fn upgrade(mut value: serde_json::Value) -> serde_json::Value {
        if let Some(group) = value.as_object_mut() {
            group.retain(|_, v| !(v.is_null() || v.as_str() == Some("")));
        }
        value
    }

    /// A social link sits on its network's host, each network once; a title
    /// is words, not an address.
    fn check(&self) -> Result<(), FieldErrors> {
        let mut e = FieldErrors::default();
        for (i, s) in self.social.iter().enumerate() {
            if !s.network.owns(&s.href) {
                e.insert(
                    format!("/social/{i}/href"),
                    "pattern".into(),
                    "an https address of your page on this network".into(),
                );
            }
            if self.social[..i].iter().any(|o| o.network == s.network) {
                e.insert(
                    format!("/social/{i}/network"),
                    "invalid".into(),
                    "each network once".into(),
                );
            }
        }
        for (i, g) in self.link_groups.iter().enumerate() {
            if g.title.contains("://") {
                e.insert(
                    format!("/link_groups/{i}/title"),
                    "invalid".into(),
                    "a title is words, not an address".into(),
                );
            }
        }
        if e.is_empty() { Ok(()) } else { Err(e) }
    }
}
