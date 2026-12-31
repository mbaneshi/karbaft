//! `?by=<field>&is=<value>`: a list narrowed by one closed field of its type.
//! Closed is a list of words (an enum) or yes/no. Never free text or a
//! number: a search on one would tell whether a hidden value is on file.
//!
//! No index: 10,000 rows and one match, the oldest, take about 7 ms for a
//! page (release build).

use super::EntityDef;
use crate::command::FieldErrors;
use serde_json::{Value, json};

/// A checked condition; only [`EntityDef::only`] makes one.
pub struct Only {
    /// A property of the type's own schema, so safe to name in SQL.
    pub(super) field: String,
    /// What a row without the field reads as: the schema's default.
    pub(super) default: Value,
    /// Taken from the field's list, never from the request; not empty.
    pub(super) values: Vec<Value>,
}

impl EntityDef {
    /// Refuses a field that is not closed, and any value outside its list
    /// (or none at all), each under `/<field>`.
    pub fn only(&self, field: &str, asked: &[&str]) -> Result<Only, FieldErrors> {
        let refused = |code: &str, message: &str| {
            let mut errors = FieldErrors::default();
            errors.insert(format!("/{field}"), code.to_owned(), message.to_owned());
            errors
        };
        let property = &self.schema["properties"][field];
        let Some(mut values) = closed(&self.schema, property) else {
            let message = "only a field with a list of choices, or yes/no, can filter";
            return Err(refused("filter.field", message));
        };
        let word = |v: &Value| v.as_str().map_or_else(|| v.to_string(), str::to_owned);
        let listed = |a: &&str| values.iter().any(|v| word(v) == *a);
        if asked.is_empty() || !asked.iter().all(listed) {
            return Err(refused("filter.value", "not one of the field's choices"));
        }
        values.retain(|v| asked.contains(&word(v).as_str()));
        let default = property["default"].clone();
        Ok(Only {
            field: field.to_owned(),
            default,
            values,
        })
    }
}

/// Every value a property can hold, if they are words from a list or
/// false and true (`null`, an empty `Option`, aside).
fn closed(root: &Value, p: &Value) -> Option<Vec<Value>> {
    if let Some(name) = p["$ref"].as_str().and_then(|r| r.rsplit('/').next()) {
        return closed(root, &root["$defs"][name]);
    }
    if let Some(word) = p["const"].as_str() {
        return Some(vec![json!(word)]);
    }
    if let Some(list) = p["enum"].as_array() {
        let words: Vec<Value> = list.iter().filter(|v| !v.is_null()).cloned().collect();
        return words.iter().all(Value::is_string).then_some(words);
    }
    if let Some(parts) = ["anyOf", "oneOf"].iter().find_map(|k| p[*k].as_array()) {
        let mut all = Vec::new();
        for part in parts.iter().filter(|part| part["type"] != "null") {
            all.extend(closed(root, part)?);
        }
        return Some(all);
    }
    let kind = &p["type"];
    let yes_no = *kind == "boolean" || *kind == json!(["boolean", "null"]);
    yes_no.then(|| vec![json!(false), json!(true)])
}
