//! The site's chrome: the header and footer slots and the menu, as one
//! kernel settings group (`chrome`). Each slot holds a chrome block
//! (`header`, `footer` in [`super::blocks`]): the group stores its variant
//! and props as flat fields so the generic settings form edits them, and
//! [`ChromeSettings::header_block`] / [`ChromeSettings::footer_block`] read
//! them as nodes (`super::node`) for the renderer.
//!
//! The menu is ordered `{label, href}` items; an empty menu means the
//! automatic one (published pages, then the blog), which is what every
//! site had before this group existed.

use super::blocks::{ENAMAD_CODE, ENAMAD_ID, FooterProps, HeaderProps, block_def};
use super::node::Node;
use crate::command::FieldErrors;
use crate::settings::SettingsGroup;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["نوار", "وسط‌چین"]))]
pub enum HeaderVariant {
    #[default]
    Bar,
    Centered,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["ساده", "ستونی"]))]
pub enum FooterVariant {
    #[default]
    Simple,
    Columns,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["label", "href"]))]
pub struct MenuItem {
    #[schemars(length(min = 1, max = 40), extend("x-label" = "عنوان"))]
    pub label: String,
    #[schemars(
        regex(pattern = "^(#|/|https?://|mailto:|tel:|sms:)"),
        extend("x-label" = "پیوند (مثلاً ‎/about‎)")
    )]
    pub href: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = [
    "header_variant", "header_stay", "menu", "header_cta_label", "header_cta_href",
    "footer_variant", "footer_note", "footer_links",
    "footer_enamad_id", "footer_enamad_code", "footer_credit_hidden"
]))]
pub struct ChromeSettings {
    #[serde(default)]
    #[schemars(extend("x-label" = "چیدمان سربرگ"))]
    pub header_variant: HeaderVariant,
    /// The header stays in view from the tablet screen up. Stored only when on.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[schemars(extend(
        "x-label" = "سربرگ هنگام پیمایش بماند",
        "x-hint" = "از اندازهٔ تبلت به بالا"
    ))]
    pub header_stay: bool,
    /// Empty: the automatic menu (published pages, then the blog).
    #[serde(default)]
    #[schemars(length(max = 12), extend("x-label" = "منو (خالی یعنی خودکار)"))]
    pub menu: Vec<MenuItem>,
    #[serde(default)]
    #[schemars(length(max = 40), extend("x-label" = "متن دکمهٔ سربرگ"))]
    pub header_cta_label: Option<String>,
    #[serde(default)]
    #[schemars(
        regex(pattern = "^(#|/|https?://|mailto:|tel:|sms:)"),
        extend("x-label" = "پیوند دکمهٔ سربرگ")
    )]
    pub header_cta_href: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "چیدمان پانویس"))]
    pub footer_variant: FooterVariant,
    #[serde(default)]
    #[schemars(length(max = 300), extend("x-label" = "متن پانویس"))]
    pub footer_note: Option<String>,
    /// Shown before the privacy notice and the sign-in link, which are
    /// always there.
    #[serde(default)]
    #[schemars(length(max = 8), extend("x-label" = "پیوندهای پانویس"))]
    pub footer_links: Vec<MenuItem>,
    /// The eNamad trust seal (اینماد): its id and code, both or neither.
    /// The footer then shows eNamad's official badge.
    #[serde(default)]
    #[schemars(
        regex(pattern = ENAMAD_ID),
        extend("x-label" = "شناسهٔ نماد اعتماد (اینماد)")
    )]
    pub footer_enamad_id: Option<String>,
    #[serde(default)]
    #[schemars(regex(pattern = ENAMAD_CODE), extend("x-label" = "کد نماد اعتماد"))]
    pub footer_enamad_code: Option<String>,
    /// The developer credit (a link to mbaneshi.ir) is shown unless the
    /// owner hides it.
    #[serde(default)]
    #[schemars(extend("x-label" = "پنهان کردن نام طراح و توسعه‌دهنده (mbaneshi.ir)"))]
    pub footer_credit_hidden: bool,
}

impl Default for ChromeSettings {
    fn default() -> Self {
        ChromeSettings {
            header_variant: HeaderVariant::Bar,
            header_stay: false,
            menu: Vec::new(),
            header_cta_label: None,
            header_cta_href: None,
            footer_variant: FooterVariant::Simple,
            footer_note: None,
            footer_links: Vec::new(),
            footer_enamad_id: None,
            footer_enamad_code: None,
            footer_credit_hidden: false,
        }
    }
}

fn variant_id<T: Serialize>(v: &T) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

impl ChromeSettings {
    /// The header slot as a node: id and type `header`.
    pub fn header_block(&self) -> Node {
        let props = HeaderProps {
            cta_label: self.header_cta_label.clone(),
            cta_href: self.header_cta_href.clone(),
            stay: self.header_stay,
        };
        let props = serde_json::to_value(props).unwrap_or_else(|_| json!({}));
        Node::leaf(
            "header",
            "header",
            Some(variant_id(&self.header_variant)),
            props,
        )
    }

    /// The footer slot as a node: id and type `footer`.
    pub fn footer_block(&self) -> Node {
        let props = FooterProps {
            note: self.footer_note.clone(),
            enamad_id: self.footer_enamad_id.clone(),
            enamad_code: self.footer_enamad_code.clone(),
            credit_hidden: self.footer_credit_hidden,
        };
        let props = serde_json::to_value(props).unwrap_or_else(|_| json!({}));
        Node::leaf(
            "footer",
            "footer",
            Some(variant_id(&self.footer_variant)),
            props,
        )
    }
}

impl SettingsGroup for ChromeSettings {
    const GROUP: &'static str = "chrome";
    const LABEL: &'static str = "بالا و پایین صفحه";
    const AUDIT_VALUES: &'static [&'static str] = &[
        "header_variant",
        "header_stay",
        "menu",
        "header_cta_label",
        "header_cta_href",
        "footer_variant",
        "footer_note",
        "footer_links",
        "footer_enamad_id",
        "footer_enamad_code",
        "footer_credit_hidden",
    ];

    /// "Off" from a form (false or empty) is stored as no key at all.
    fn upgrade(mut value: serde_json::Value) -> serde_json::Value {
        if let Some(group) = value.as_object_mut()
            && group
                .get("header_stay")
                .is_some_and(|v| v == &json!(false) || v == &json!("") || v.is_null())
        {
            group.remove("header_stay");
        }
        value
    }

    /// The slots must hold valid chrome blocks; a button needs both its
    /// text and its link, and the eNamad seal both its id and its code.
    fn check(&self) -> Result<(), FieldErrors> {
        let mut e = FieldErrors::default();
        match (&self.header_cta_label, &self.header_cta_href) {
            (Some(_), None) => e.insert(
                "/header_cta_href".into(),
                "required".into(),
                "a header button needs a link".into(),
            ),
            (None, Some(_)) => e.insert(
                "/header_cta_label".into(),
                "required".into(),
                "a header button needs a text".into(),
            ),
            _ => {}
        }
        match (&self.footer_enamad_id, &self.footer_enamad_code) {
            (Some(_), None) => e.insert(
                "/footer_enamad_code".into(),
                "required".into(),
                "the eNamad seal needs its code".into(),
            ),
            (None, Some(_)) => e.insert(
                "/footer_enamad_id".into(),
                "required".into(),
                "the eNamad seal needs its id".into(),
            ),
            _ => {}
        }
        for slot in [self.header_block(), self.footer_block()] {
            let def = block_def(&slot.type_).expect("chrome block declared");
            if def.variant(slot.variant.as_deref()).is_none() {
                e.insert(
                    format!("/{}_variant", slot.type_),
                    "block.variant".into(),
                    "unknown variant".into(),
                );
            }
        }
        if e.is_empty() { Ok(()) } else { Err(e) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_the_v1_chrome() {
        let c = ChromeSettings::default();
        assert_eq!(c.header_block().variant.as_deref(), Some("bar"));
        assert_eq!(c.footer_block().variant.as_deref(), Some("simple"));
        assert_eq!(
            (c.header_block().id, c.footer_block().id),
            ("header".into(), "footer".into())
        );
        assert_eq!(c.footer_block().type_, "footer");
        assert_eq!(c.header_block().props, json!({}));
        assert!(c.check().is_ok());
        // An empty stored object reads as the default.
        let c: ChromeSettings = serde_json::from_value(json!({})).unwrap();
        assert_eq!(c, ChromeSettings::default());
    }

    #[test]
    fn half_a_button_is_refused() {
        let c = ChromeSettings {
            header_cta_label: Some("تماس".into()),
            ..Default::default()
        };
        let e = c.check().unwrap_err();
        assert!(e.codes.contains_key("/header_cta_href"));
    }

    #[test]
    fn enamad_seal_needs_id_and_code() {
        let c = ChromeSettings {
            footer_enamad_id: Some("9182242".into()),
            ..Default::default()
        };
        assert!(
            c.check()
                .unwrap_err()
                .codes
                .contains_key("/footer_enamad_code")
        );
        let c = ChromeSettings {
            footer_enamad_code: Some("AbCdEf0123456789".into()),
            ..Default::default()
        };
        assert!(
            c.check()
                .unwrap_err()
                .codes
                .contains_key("/footer_enamad_id")
        );
        let c = ChromeSettings {
            footer_enamad_id: Some("9182242".into()),
            footer_enamad_code: Some("AbCdEf0123456789".into()),
            ..Default::default()
        };
        assert!(c.check().is_ok());
        assert_eq!(
            c.footer_block().props,
            json!({"enamad_id": "9182242", "enamad_code": "AbCdEf0123456789"})
        );
    }

    #[test]
    fn developer_credit_is_shown_unless_hidden() {
        let c = ChromeSettings::default();
        assert!(!c.footer_credit_hidden);
        assert_eq!(c.footer_block().props, json!({}));
        let c = ChromeSettings {
            footer_credit_hidden: true,
            ..Default::default()
        };
        assert!(c.check().is_ok());
        assert_eq!(c.footer_block().props, json!({"credit_hidden": true}));
    }
}
