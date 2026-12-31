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
pub(super) fn check(kind: &str, schema: &Value, c: Customer, intake: &[&str]) {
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
}
