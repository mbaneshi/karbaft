//! What the finder filters and orders by, worked out from a licence when it
//! is imported (stage 2 of #426; ported from rah-andaz `derive.ts`): how many
//! real requirements it has, how many of its inquiries are answered offline,
//! and the working days stated for issuing it.

use std::collections::BTreeSet;
use unicode_normalization::UnicodeNormalization;

/// A punctuation mark or a symbol, as far as the catalogue's labels use them.
fn sign(c: char) -> bool {
    c.is_ascii_punctuation()
        || matches!(c,
            '\u{00A1}'..='\u{00A9}' | '\u{00AB}'..='\u{00B1}' | '\u{00B4}' | '\u{00B6}'..='\u{00B8}'
            | '\u{00BB}' | '\u{00BF}' | '\u{00D7}' | '\u{00F7}'
            | '\u{060C}' | '\u{060D}' | '\u{061B}' | '\u{061F}' | '\u{066A}'..='\u{066D}' | '\u{06D4}'
            | '\u{2010}'..='\u{2027}' | '\u{2030}'..='\u{205E}'
            | '\u{2190}'..='\u{23FF}' | '\u{25A0}'..='\u{27BF}' | '\u{2900}'..='\u{2BFF}'
            | '\u{3001}'..='\u{3003}' | '\u{3008}'..='\u{3011}')
}

/// The label as the rule patterns expect it. The portal prefixes some rows
/// with a bullet (`* شرایط ابطال …`, `.قبول تعهدنامه …`) and writes others in
/// Arabic presentation forms: NFKC folds those back to ordinary letters, and
/// leading punctuation, symbols, digits and spaces are dropped.
fn rule_lead(label: &str) -> String {
    let folded: String = label.nfkc().collect();
    folded
        .trim_start_matches(|c: char| c.is_whitespace() || c.is_numeric() || sign(c))
        .to_owned()
}

/// Rows the portal lists under "conditions" that are not things an applicant
/// must have: suspension and revocation rules, undertakings accepted with a
/// click, and permissions. Counting them would overstate the effort.
pub fn is_rule_like(label: &str) -> bool {
    let t = rule_lead(label);
    t.starts_with("شرایط تعلیق")
        || t.starts_with("شرایط ابطال")
        || t.starts_with("قبول تعهدنامه")
        || t.starts_with("تعهدنامه مجوزهای اعلانی")
        || t.contains("بلامانع است")
}

/// An inquiry answered offline («غیر برخط»).
pub fn is_offline(mode: Option<&str>) -> bool {
    mode.is_some_and(|m| m.contains("غیر"))
}

/// Working days stated for issuing, read from the duration as the import
/// stores it (`7 روز کاری`, `2 ماه`). Months count 22 working days; `None`
/// when the portal gives nothing usable.
pub fn issue_working_days(duration: Option<&str>) -> Option<i64> {
    let text = duration?.trim();
    let digits: String = text.chars().take_while(char::is_ascii_digit).collect();
    let n: i64 = digits.parse().ok()?;
    if n <= 0 {
        return None;
    }
    Some(if text.contains("ماه") { n * 22 } else { n })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
    /// Conditions, documents and inquiries, each label once, without the
    /// rule-like conditions.
    pub requirements: i64,
    /// Inquiries among them that are answered offline.
    pub offline_checks: i64,
}

/// Counts over one licence's items, given as `(kind, label, mode)`.
pub fn counts<'a>(items: impl IntoIterator<Item = (&'a str, &'a str, Option<&'a str>)>) -> Counts {
    let mut seen = BTreeSet::new();
    let mut out = Counts::default();
    for (kind, label, mode) in items {
        if !matches!(kind, "inquiry" | "condition" | "document") {
            continue;
        }
        let label = label.trim();
        if !seen.insert((kind, label)) {
            continue;
        }
        if kind == "condition" && is_rule_like(label) {
            continue;
        }
        out.requirements += 1;
        if kind == "inquiry" && is_offline(mode) {
            out.offline_checks += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_and_undertakings_are_not_real_conditions() {
        assert!(is_rule_like("شرایط تعلیق (لغو موقت) پروانه کسب واحد صنفی"));
        assert!(is_rule_like("قبول تعهدنامه مجوزهای صنفی : استفاده از قفل"));
        assert!(is_rule_like(
            "دریافت بیش از یک پروانه کسب به شرط معرفی مباشر، بلامانع است."
        ));
        assert!(!is_rule_like(
            "حداقل سن برای دریافت پروانه کسب ۱۸ سال تمام است."
        ));
    }

    #[test]
    fn a_bullet_or_presentation_forms_do_not_hide_a_rule() {
        assert!(is_rule_like(
            "* شرایط ابطال (لغو دائم) پروانه کسب واحد صنفی: \r\n1- در صورت عدم"
        ));
        assert!(is_rule_like(
            "* شرایط تعلیق (لغو موقت) پروانه کسب واحد صنفی: در صورت گرانفروشی"
        ));
        assert!(is_rule_like(
            ".قبول تعهدنامه مجوزهای اعلانی (ثبت محور): اینجانب"
        ));
        assert!(is_rule_like(
            "تعهدنامه مجوزهای اعلانی (ثبت محور): \nاینجانب شرایط و مدارک"
        ));
        // "شرایط ابطال" in Arabic presentation forms.
        assert!(is_rule_like("ﺷﺮاﯾﻂ اﺑﻄﺎل"));
        // A bullet alone does not make a real condition a rule, nor does an
        // undertaking the applicant must actually submit.
        assert!(!is_rule_like("* داشتن کارت پایان خدمت یا معافیت"));
        assert!(!is_rule_like("ارائه تعهدنامه دریافت مجوز فعالیت"));
        assert!(!is_rule_like("پرداخت هزینه ابطال تمبر مالیاتی"));
    }

    #[test]
    fn working_days_are_read_and_months_converted() {
        assert_eq!(issue_working_days(Some("7 روز کاری")), Some(7));
        assert_eq!(issue_working_days(Some("2 ماه")), Some(44));
        assert_eq!(issue_working_days(Some("0 روز کاری")), None);
        assert_eq!(issue_working_days(Some("نامشخص")), None);
        assert_eq!(issue_working_days(None), None);
    }

    #[test]
    fn requirements_count_each_label_once_and_leave_rules_out() {
        let c = counts([
            ("condition", "حداقل سن ۱۸ سال", None),
            ("condition", " حداقل سن ۱۸ سال ", None),
            ("condition", "* شرایط ابطال پروانه", None),
            ("document", "کارت ملی", None),
            ("inquiry", "استعلام پست", Some("برخط")),
            ("inquiry", "استعلام اماکن", Some("غیر برخط")),
            ("cost", "هزینه صدور", None),
        ]);
        assert_eq!(
            c,
            Counts {
                requirements: 4,
                offline_checks: 1
            }
        );
    }
}
