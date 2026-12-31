//! The declaration of a record that belongs to a signed-in customer. What
//! follows from it is `crate::customer_records`, which `entity` never names.

use super::is_identifier;
use serde_json::Value;

/// What becomes of a record when its customer's account goes.
#[derive(Debug, Clone, Copy)]
pub enum Customer {
    /// `field` holds the account's id and the record goes with the account;
    /// `gives` are the fields the account's export shows. The generated
    /// commands do not write `field`: the module's own command does.
    GoesWith {
        field: &'static str,
        gives: &'static [&'static str],
    },
}

/// A declaration that does not fit its schema is a wiring bug.
pub(super) fn check(kind: &str, schema: &Value, c: Customer, intake: &[&str], audit: &[&str]) {
    let Customer::GoesWith { field, gives } = c;
    let has = |f: &str| schema["properties"].get(f).is_some();
    assert!(!gives.is_empty(), "{kind}: CUSTOMER gives nothing");
    assert!(is_identifier(field), "{kind}: CUSTOMER field {field:?}");
    for f in gives.iter().chain([&field]) {
        assert!(has(f), "{kind}: CUSTOMER names {f:?}, not in the schema");
    }
    assert!(
        !intake.contains(&field),
        "{kind}: a form may not set {field}"
    );
    // What the log holds stays after the account: no words of a customer.
    for f in audit {
        let free = free_text(schema, &schema["properties"][f]);
        assert!(!free, "{kind}: AUDIT_VALUES {f:?} is free text");
    }
}

/// Whether the property takes any string: not one of a list, not a
/// reference, not a date.
fn free_text(schema: &Value, p: &Value) -> bool {
    if ["enum", "const", "x-ref", "format"]
        .iter()
        .any(|k| p.get(k).is_some())
    {
        return false;
    }
    let is_string = match &p["type"] {
        Value::String(t) => t == "string",
        Value::Array(all) => all.iter().any(|t| t == "string"),
        _ => false,
    };
    let named = p["$ref"].as_str().and_then(|r| r.rsplit('/').next());
    let inside = ["anyOf", "oneOf", "allOf"]
        .iter()
        .filter_map(|k| p[k].as_array())
        .flatten()
        .chain(named.and_then(|n| schema["$defs"].get(n)));
    is_string || inside.into_iter().any(|p| free_text(schema, p))
}
