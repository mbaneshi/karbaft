//! A record change the assistant proposes: an update says only what to change.
//! Both turn paths (here and the engine's) use these, so they hold the same.

use karb_core::command::{CommandError, FieldErrors};
use karb_core::entity::{EntityDef, EntityStore, partial};
use serde_json::{Value, json};

/// Nothing written: empty text, an empty list, or nothing.
fn is_empty(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::String(s) => s.trim().is_empty(),
        Value::Array(a) => a.is_empty(),
        _ => false,
    }
}

/// The whole input of `<type>.update` for the change `sent`, filled from the
/// stored record at the version it was read. The assistant is shown no
/// record, so an empty value from it never replaces a stored one.
pub async fn update_input(
    store: &EntityStore,
    def: &EntityDef,
    sent: &Value,
) -> Result<Value, CommandError> {
    let mut input = sent.clone();
    let Some(id) = sent["id"].as_str() else {
        return Ok(input);
    };
    let stored = store.get(def, id).await?;
    input["version"] = json!(stored.and_then(|row| row["version"].as_i64()).unwrap_or(0));
    let whole = partial::fill(store, def, input).await?;
    let mut errors = FieldErrors::default();
    let fields = sent["data"].as_object().into_iter().flatten();
    for (field, _) in fields.filter(|(_, v)| is_empty(v)) {
        errors.insert(
            partial::pointer(field),
            "agent.field_empty".to_owned(),
            "an empty value is not written over a field you have not seen; leave it out to keep it"
                .to_owned(),
        );
    }
    match errors.is_empty() {
        true => Ok(whole),
        false => Err(CommandError::Invalid(errors)),
    }
}
