//! What a module may declare as a customer's record, checked at the start.
//! No file of the kernel names this one: it joins no circle of areas.

use crate::customer::Customer;
use crate::entity::EntityDef;
use crate::module::ModuleRegistry;
use anyhow::ensure;
use serde_json::Value;
use std::sync::Arc;

impl ModuleRegistry {
    /// Every customer's record type, enabled or not: an account takes its
    /// records with it even while their module is off.
    pub fn customer_entities(&self) -> Vec<Arc<EntityDef>> {
        let all = self.parts().flat_map(|m| m.entities.iter());
        all.filter(|d| d.customer.is_some()).cloned().collect()
    }

    /// Stops the start on a declaration an account's erasure cannot keep.
    pub fn check_customers(&self) -> anyhow::Result<()> {
        self.customer_entities().iter().try_for_each(|d| check(d))
    }
}

fn check(def: &EntityDef) -> anyhow::Result<()> {
    let Some(Customer::GoesWith { field, gives }) = def.customer else {
        return Ok(());
    };
    let kind = &def.type_;
    let has = |f: &str| def.schema["properties"].get(f).is_some();
    ensure!(!gives.is_empty(), "{kind}: CUSTOMER gives nothing");
    for f in gives.iter().chain([&field]) {
        ensure!(has(f), "{kind}: CUSTOMER names {f:?}, not in the schema");
    }
    let intake = def.intake_fields.iter().any(|f| f == field);
    ensure!(!intake, "{kind}: a form may not set {field}");
    // It is a person's data, and is treated as such wherever age says so.
    let aged = def.retention_days.is_some();
    ensure!(aged, "{kind}: a customer's record needs RETENTION_DAYS");
    kept(def, kind)
}

/// What a customer's record keeps to, and every record that goes with it.
fn kept(def: &EntityDef, of: &str) -> anyhow::Result<()> {
    let kind = &def.type_;
    let at = if kind == of {
        kind.clone()
    } else {
        format!("{kind}, which goes with {of}")
    };
    // The generated `<type>.read` and `.find` do not know who is asking.
    let shut = def.agent_fields().is_empty();
    ensure!(shut, "{at}: a customer's record has no x-agent field");
    // Nothing may stand in the way of an account's erasure.
    let free = def.referenced_by.iter().all(|b| def.takes(b)) && def.held_by().is_empty();
    ensure!(free, "{at}: a customer's record may not be held");
    // What the log holds stays after the account: no words of a customer.
    for f in &def.audit_values {
        let fixed = fixed(&def.schema, &def.schema["properties"][f.as_str()]);
        ensure!(fixed, "{at}: AUDIT_VALUES {f:?} may hold free text");
    }
    let mut goes = def.goes().iter();
    goes.try_for_each(|(child, _)| kept(child, of))
}

/// Whether the property can hold no words: a number, yes or no, one of a
/// list or a reference. Anything else counts as free text.
fn fixed(schema: &Value, p: &Value) -> bool {
    let has = |k: &str| p.get(k).is_some();
    if ["enum", "const", "x-ref"].into_iter().any(has) {
        return true;
    }
    if let Some(name) = p["$ref"].as_str().and_then(|r| r.rsplit('/').next()) {
        return fixed(schema, &schema["$defs"][name]);
    }
    let parts = ["anyOf", "oneOf", "allOf"]
        .iter()
        .find_map(|k| p[*k].as_array());
    if let Some(parts) = parts {
        return parts.iter().all(|p| fixed(schema, p));
    }
    let plain = |t: &Value| matches!(t.as_str(), Some("integer" | "number" | "boolean" | "null"));
    match &p["type"] {
        Value::Array(all) => all.iter().all(plain),
        one => plain(one),
    }
}
