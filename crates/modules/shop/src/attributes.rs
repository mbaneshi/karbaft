//! A product's attribute values, checked against its category's set. Pure:
//! no database, so the same rules serve the check command, imports and tests.

use crate::category::{AttrKind, AttributeDef};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One attribute of a product: the key of an attribute in its category's
/// set, and the value as the owner typed it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("x-order" = ["key", "value"]))]
pub struct AttrValue {
    #[schemars(
        regex(pattern = "^[a-z][a-z0-9_]{0,30}$"),
        extend(
            "x-label" = "ویژگی",
            "x-widget" = "text",
            "x-hint" = "شناسهٔ ویژگی در دستهٔ کالا؛ مثلاً storage"
        )
    )]
    pub key: String,
    #[schemars(length(min = 1, max = 200), extend("x-label" = "مقدار", "x-widget" = "text"))]
    pub value: String,
}

/// The form values are compared in: Persian and Arabic digits as ASCII,
/// Arabic ي and ك as Persian ی and ک, no zero-width non-joiner, no outer
/// spaces, lowercase. Never stored or shown.
pub fn fold(s: &str) -> String {
    s.trim()
        .chars()
        .filter_map(|c| match c {
            '\u{06F0}'..='\u{06F9}' => char::from_digit(c as u32 - 0x06F0, 10),
            '\u{0660}'..='\u{0669}' => char::from_digit(c as u32 - 0x0660, 10),
            '\u{064A}' | '\u{0649}' => Some('\u{06CC}'),
            '\u{0643}' => Some('\u{06A9}'),
            '\u{200C}' => None,
            other => Some(other),
        })
        .collect::<String>()
        .trim()
        .to_lowercase()
}

/// A folded value with a number's separators as people type them in
/// Persian: `٫`, or a `/` between two digits, is the decimal point; `٬` or
/// `,` between two digits groups thousands and is dropped. Only for the
/// number check: in a text or a choice these characters stay as typed.
fn number_form(folded: &str) -> String {
    let chars: Vec<char> = folded.chars().collect();
    let digit = |i: usize| chars.get(i).is_some_and(char::is_ascii_digit);
    let between_digits = |i: usize| i > 0 && digit(i - 1) && digit(i + 1);
    chars
        .iter()
        .enumerate()
        .filter_map(|(i, &c)| match c {
            '\u{066B}' => Some('.'),
            '/' if between_digits(i) => Some('.'),
            '\u{066C}' | ',' if between_digits(i) => None,
            other => Some(other),
        })
        .collect()
}

/// A plain decimal number: digits, at most one point with digits on both
/// sides, an optional leading minus. No exponent, `inf` or `nan`.
fn is_number(folded: &str) -> bool {
    let number = number_form(folded);
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let unsigned = number.strip_prefix('-').unwrap_or(&number);
    match unsigned.split_once('.') {
        Some((whole, fraction)) => digits(whole) && digits(fraction),
        None => digits(unsigned),
    }
}

/// What is wrong with `values` for a category whose attribute set is `set`,
/// as `(pointer, code)` pairs. Pointers are relative to the values list:
/// `/{i}/key` or `/{i}/value`, and `""` (the list itself) when a required
/// attribute has no value, reported once. Each value gets at most one error.
pub fn validate_attributes(set: &[AttributeDef], values: &[AttrValue]) -> Vec<(String, String)> {
    let mut errors = vec![];
    for (i, v) in values.iter().enumerate() {
        let at = |field: &str, code: &str| (format!("/{i}/{field}"), code.to_owned());
        let Some(def) = set.iter().find(|d| d.key == v.key) else {
            errors.push(at("key", "additionalProperties"));
            continue;
        };
        if values[..i].iter().any(|earlier| earlier.key == v.key) {
            errors.push(at("key", "pattern"));
            continue;
        }
        let value = fold(&v.value);
        match def.kind {
            AttrKind::Text => {}
            AttrKind::Number => {
                if !is_number(&value) {
                    errors.push(at("value", "type"));
                }
            }
            AttrKind::Boolean => {
                if !["true", "false", "بله", "خیر"].contains(&value.as_str()) {
                    errors.push(at("value", "type"));
                }
            }
            AttrKind::Choice => {
                if !def.choices.iter().any(|c| fold(&c.value) == value) {
                    errors.push(at("value", "enum"));
                }
            }
        }
    }
    let filled = |key: &str| {
        values
            .iter()
            .any(|v| v.key == key && !fold(&v.value).is_empty())
    };
    if set.iter().any(|d| d.required && !filled(&d.key)) {
        errors.push((String::new(), "required".to_owned()));
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::category::{AttrKind, AttributeDef, Choice};

    fn def(key: &str, label: &str, kind: AttrKind, required: bool) -> AttributeDef {
        AttributeDef {
            key: key.to_owned(),
            label: label.to_owned(),
            kind,
            unit: None,
            choices: vec![],
            required,
            on_site: true,
            varies: false,
        }
    }

    /// The phone set of `tests/catalogue.rs`.
    fn set() -> Vec<AttributeDef> {
        let mut brand = def("brand", "برند", AttrKind::Choice, true);
        brand.choices = ["سامسونگ", "اپل", "شیائومی"]
            .map(|value| Choice {
                value: value.to_owned(),
            })
            .to_vec();
        let mut storage = def("storage", "حافظه", AttrKind::Number, true);
        storage.unit = Some("گیگابایت".to_owned());
        storage.varies = true;
        let mut colour = def("colour", "رنگ", AttrKind::Text, false);
        colour.varies = true;
        let mut imei = def("imei_tracked", "ثبت IMEI", AttrKind::Boolean, false);
        imei.on_site = false;
        vec![
            brand,
            storage,
            colour,
            def("dual_sim", "دو سیم‌کارت", AttrKind::Boolean, false),
            imei,
        ]
    }

    fn vals(pairs: &[(&str, &str)]) -> Vec<AttrValue> {
        pairs
            .iter()
            .map(|(key, value)| AttrValue {
                key: (*key).to_owned(),
                value: (*value).to_owned(),
            })
            .collect()
    }

    #[test]
    fn a_complete_phone_passes() {
        assert!(
            validate_attributes(
                &set(),
                &vals(&[
                    ("brand", "سامسونگ"),
                    ("storage", "256"),
                    ("colour", "مشکی"),
                    ("dual_sim", "بله")
                ])
            )
            .is_empty()
        );
    }

    #[test]
    fn persian_digits_and_arabic_letters_are_accepted() {
        // «۲۵۶» is a number; «شيائومي» typed with Arabic ي matches the choice «شیائومی»
        assert!(
            validate_attributes(&set(), &vals(&[("brand", " شيائومي "), ("storage", "۲۵۶")]))
                .is_empty()
        );
    }

    #[test]
    fn each_fault_names_its_place() {
        let e = validate_attributes(
            &set(),
            &vals(&[
                ("brand", "نوکیا"),
                ("storage", "زیاد"),
                ("dual_sim", "شاید"),
                ("weight", "۲۰۰"),
                ("brand", "اپل"),
            ]),
        );
        assert_eq!(
            e,
            [
                ("/0/value", "enum"),
                ("/1/value", "type"),
                ("/2/value", "type"),
                ("/3/key", "additionalProperties"),
                ("/4/key", "pattern")
            ]
            .map(|(p, c)| (p.to_owned(), c.to_owned()))
        );
    }

    #[test]
    fn a_missing_required_attribute_is_reported_once() {
        assert_eq!(
            validate_attributes(&set(), &vals(&[("colour", "آبی")])),
            [(String::new(), "required".to_owned())]
        );
    }

    /// What is wrong with `value` as a phone's storage (a number).
    fn storage_errors(value: &str) -> Vec<(String, String)> {
        validate_attributes(&set(), &vals(&[("brand", "اپل"), ("storage", value)]))
    }

    #[test]
    fn persian_decimal_and_thousands_separators_count_as_numbers() {
        for value in ["۶٫۷", "۶/۷", "6.7", "۱٬۲۵۰", "1,250"] {
            assert!(storage_errors(value).is_empty(), "{value}");
        }
    }

    #[test]
    fn a_dangling_or_repeated_separator_is_not_a_number() {
        for value in ["۶٫", "/7", "1/2/3"] {
            assert_eq!(
                storage_errors(value),
                [("/1/value".to_owned(), "type".to_owned())],
                "{value}"
            );
        }
    }

    #[test]
    fn separators_mean_nothing_special_outside_a_number() {
        // `fold` itself leaves them alone, so a text or a choice compares as typed.
        assert_eq!(fold("۶/۷"), "6/7");
        assert_eq!(fold("۱٬۲۵۰"), "1\u{066C}250");
        let mut ratio = def("ratio", "نسبت تصویر", AttrKind::Choice, false);
        ratio.choices = vec![Choice {
            value: "16/9".to_owned(),
        }];
        assert!(validate_attributes(&[ratio.clone()], &vals(&[("ratio", "۱۶/۹")])).is_empty());
        assert_eq!(
            validate_attributes(&[ratio], &vals(&[("ratio", "16.9")])),
            [("/0/value".to_owned(), "enum".to_owned())]
        );
    }

    #[test]
    fn an_empty_set_accepts_no_values_only() {
        assert!(validate_attributes(&[], &[]).is_empty());
        assert_eq!(
            validate_attributes(&[], &vals(&[("a", "b")])),
            [("/0/key".to_owned(), "additionalProperties".to_owned())]
        );
    }
}
