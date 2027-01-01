//! A change of some fields, for whoever cannot send a record whole: the doors
//! (keys over HTTP, MCP) and the assistant.
//!
//! **Guarantees.** A caller sends only fields it may read; the rest is taken
//! from the stored record, and a refusal says nothing about their content. A
//! record changed since the caller saw it is a conflict. A record type with no
//! field marked for agents has nothing to hide from a write, so all its fields
//! may be sent.

use super::{EntityDef, EntityStore};
use crate::command::{CommandError, FieldErrors};
use serde_json::{Value, json};

/// Whether a caller that reads as an agent may send `field`.
pub fn may_send(def: &EntityDef, field: &str) -> bool {
    def.agent_fields().is_empty() || def.agent_fields().iter().any(|f| f == field)
}

/// The JSON pointer of a field of the record in an update's input.
pub fn pointer(field: &str) -> String {
    format!("/data/{}", field.replace('~', "~0").replace('/', "~1"))
}

/// Turns the input schema of `<type>.update` into one of a change: any of the
/// fields the caller may send, none of them required.
pub fn schema(def: &EntityDef, mut schema: Value) -> Value {
    if let Some(data) = schema
        .pointer_mut("/properties/data")
        .and_then(Value::as_object_mut)
    {
        data.remove("required");
        data.insert(
            "description".to_owned(),
            json!("Only the fields to change; the others are kept as they are."),
        );
        if let Some(Value::Object(fields)) = data.get_mut("properties") {
            fields.retain(|name, _| may_send(def, name));
        }
    }
    schema
}

/// The whole input of an update, filled from the stored record. An input not
/// shaped like an update comes back as it was, for the command to judge.
pub async fn fill(
    store: &EntityStore,
    def: &EntityDef,
    input: Value,
) -> Result<Value, CommandError> {
    let (Some(id), Some(version), Some(sent)) = (
        input["id"].as_str(),
        input["version"].as_i64(),
        input["data"].as_object(),
    ) else {
        return Ok(input);
    };
    let mut errors = FieldErrors::default();
    for field in sent.keys().filter(|f| !may_send(def, f)) {
        errors.insert(
            pointer(field),
            "api.field_not_readable".to_owned(),
            "this key may not read this field, so it may not send it; it is kept".to_owned(),
        );
    }
    if !errors.is_empty() {
        return Err(CommandError::Invalid(errors));
    }
    let stored = store
        .get(def, id)
        .await?
        .ok_or(CommandError::EntityNotFound)?;
    let current = stored["version"].as_i64().unwrap_or_default();
    if current != version {
        return Err(CommandError::EntityConflict { current });
    }
    // Of what is no record nothing can be kept: only a whole one may replace it.
    let Some(mut data) = stored["data"].as_object().cloned() else {
        return Err(CommandError::Other(anyhow::anyhow!(
            "stored entity corrupt"
        )));
    };
    data.extend(sent.clone());
    let mut whole = input.clone();
    whole["data"] = data.into();
    Ok(whole)
}

/// A refusal of a filled input, without anything said about a field the caller
/// did not send: such a message may quote what is stored.
pub fn guard(sent: &Value, e: CommandError) -> CommandError {
    let CommandError::Invalid(errors) = e else {
        return e;
    };
    let mut safe = FieldErrors::default();
    for (pointer, message) in errors.iter() {
        let theirs = match pointer.strip_prefix("/data") {
            None => true,
            Some(rest) => rest
                .split('/')
                .nth(1)
                .is_some_and(|f| sent["data"].get(f).is_some()),
        };
        let code = errors.codes.get(pointer).cloned().unwrap_or_default();
        let message = if theirs {
            message.clone()
        } else {
            "the stored record is not valid here; the owner has to correct it".to_owned()
        };
        safe.insert(pointer.clone(), code, message);
    }
    CommandError::Invalid(safe)
}
