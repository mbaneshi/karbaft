//! The wording by which a client template marks text as a sample: what the
//! owner has still to replace. One list, read by the first-run checklist
//! (`api/onboarding.rs`) and by the templates' own test
//! (`tests/client_templates.rs`), so a template cannot bring a sample phrase
//! the checklist does not know.

use serde_json::Value;

/// Never the bare word «نمونه»: a business writes it truthfully, as in
/// «نمونه‌کار».
pub const SAMPLE_MARKS: &[&str] = &[
    // «(نمونه)», «(نشانی نمونه)», «(زمان نمونه)».
    "نمونه)",
    // The note under a pack's blog post.
    "نمونه است",
    // Placeholder photos.
    "عکس نمونه",
    // Made-up addresses.
    "خیابان نمونه",
    "پاساژ نمونه",
    "ساختمان نمونه",
    "ساختمان پزشکان نمونه",
    "ساختمان مهندسان نمونه",
    // The names a template takes when it is given none.
    "دکتر نمونه",
    "وکالت نمونه",
    "نقشه‌برداری نمونه",
    "رستوران نمونه",
    "زیبایی نمونه",
    "موبایل نمونه",
    "دستی نمونه",
    "فنی نمونه",
    // The made-up numbers a template dials when it is given none.
    "-00000000",
    "-۰۰۰۰۰۰۰۰",
    "989000000000",
];

/// Whether `text` carries a sample mark.
pub fn is_sample_text(text: &str) -> bool {
    SAMPLE_MARKS.iter().any(|m| text.contains(m))
}

/// Whether any text in `value`, at any depth, carries a sample mark.
pub fn holds_sample_text(value: &Value) -> bool {
    match value {
        Value::String(s) => is_sample_text(s),
        Value::Array(list) => list.iter().any(holds_sample_text),
        Value::Object(map) => map.values().any(holds_sample_text),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::holds_sample_text;
    use serde_json::json;

    #[test]
    fn a_mark_is_found_at_any_depth_and_the_bare_word_is_not() {
        assert!(holds_sample_text(
            &json!({"a": [{"b": "ساعت ۹ تا ۱۷ (نمونه)"}]})
        ));
        assert!(holds_sample_text(&json!("خیابان نمونه، پلاک ۱")));
        assert!(holds_sample_text(&json!({"phone": "071-00000000"})));
        assert!(holds_sample_text(&json!({"href": "tel:+989000000000"})));
        assert!(!holds_sample_text(&json!({"phone": "071-32300000"})));
        assert!(!holds_sample_text(
            &json!({"a": "نمونه‌کارها", "b": "یک نمونه بیاورید"})
        ));
        assert!(!holds_sample_text(&json!({"a": 1, "b": null})));
    }
}
