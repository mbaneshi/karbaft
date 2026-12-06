//! Helpers shared by settings and entity validation.

use crate::text::normalize_on_save;
use serde_json::Value;

/// The JSON-Schema keywords the dashboard has Persian copy for; anything else is `invalid`.
pub(crate) fn keyword_code(keyword: &str) -> &'static str {
    const KNOWN: [&str; 9] = [
        "minLength",
        "maxLength",
        "pattern",
        "type",
        "required",
        "additionalProperties",
        "enum",
        "minimum",
        "maximum",
    ];
    KNOWN
        .iter()
        .find(|k| **k == keyword)
        .copied()
        .unwrap_or("invalid")
}

/// `normalize_on_save` on every string value (object keys are left alone).
pub(crate) fn normalize_strings(v: Value) -> Value {
    match v {
        Value::String(s) => Value::String(normalize_on_save(&s)),
        Value::Array(a) => Value::Array(a.into_iter().map(normalize_strings).collect()),
        Value::Object(o) => Value::Object(
            o.into_iter()
                .map(|(k, v)| (k, normalize_strings(v)))
                .collect(),
        ),
        other => other,
    }
}
