//! Helpers shared by settings and entity validation.

use crate::text::{Lang, normalize_on_save_in};
use serde_json::Value;

/// The JSON-Schema keywords the dashboard has Persian copy for; anything else is `invalid`.
pub(crate) fn keyword_code(keyword: &str) -> &'static str {
    const KNOWN: [&str; 11] = [
        "minLength",
        "maxLength",
        "pattern",
        "type",
        "required",
        "additionalProperties",
        "enum",
        "minimum",
        "maximum",
        "minItems",
        "maxItems",
    ];
    KNOWN
        .iter()
        .find(|k| **k == keyword)
        .copied()
        .unwrap_or("invalid")
}

/// `normalize_on_save_in` on every string value (object keys are left alone).
pub(crate) fn normalize_strings(v: Value, lang: Lang) -> Value {
    match v {
        Value::String(s) => Value::String(normalize_on_save_in(lang, &s)),
        Value::Array(a) => {
            Value::Array(a.into_iter().map(|v| normalize_strings(v, lang)).collect())
        }
        Value::Object(o) => Value::Object(
            o.into_iter()
                .map(|(k, v)| (k, normalize_strings(v, lang)))
                .collect(),
        ),
        other => other,
    }
}

/// Schema violations of `data` as `(pointer, code, message)`; a missing
/// required property points at the property itself, not its parent.
pub(crate) fn schema_errors(
    validator: &jsonschema::Validator,
    data: &Value,
) -> Vec<(String, String, String)> {
    use jsonschema::error::ValidationErrorKind;
    validator
        .iter_errors(data)
        .map(|err| {
            let mut pointer = err.instance_path().to_string();
            if let ValidationErrorKind::Required { property } = err.kind()
                && let Some(name) = property.as_str()
            {
                pointer = format!("{pointer}/{}", name.replace('~', "~0").replace('/', "~1"));
            }
            (
                pointer,
                keyword_code(err.kind().keyword()).to_owned(),
                err.to_string(),
            )
        })
        .collect()
}
