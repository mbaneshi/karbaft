//! A change of some fields, for both doors (keys over HTTP, and MCP).
//!
//! `<type>.update` asks the record whole. Through a door the caller sends the
//! id, the version it saw and only the fields to change; the rest comes from
//! the stored record here, when the change is filed.
//!
//! **Guarantees.** A caller sends only fields it may read, and gets back no
//! stored value: the answer names the fields that were kept, and a refusal
//! says nothing about their content. A record changed since the caller saw it
//! is a conflict, at filing and again at accepting.
//!
//! A record type with no field marked for agents has nothing to hide from a
//! write (the caller could not send any of it otherwise), so all its fields
//! may be sent.

use crate::app::AppState;
use karb_core::{
    command::CommandError,
    entity::{EntityDef, partial},
};
use serde_json::Value;
use std::sync::Arc;

/// The record type of an update the doors offer.
fn target(state: &AppState, command: &str) -> Option<Arc<EntityDef>> {
    let type_ = command.strip_suffix(".update")?;
    state
        .modules
        .agent_proposed()
        .into_iter()
        .find(|d| d.type_ == type_)
}

/// What a door says `command` takes: for an update, any of the fields the
/// caller may send, none of them required.
pub fn door_schema(state: &AppState, command: &str, schema: Value) -> Value {
    match target(state, command) {
        Some(def) => partial::schema(&def, schema),
        None => schema,
    }
}

/// The whole input of `command`, filled from the stored record. Any other
/// command, and an input not shaped like an update, comes back as it was, for
/// the command itself to judge.
pub async fn fill(state: &AppState, command: &str, input: Value) -> Result<Value, CommandError> {
    match target(state, command) {
        Some(def) => partial::fill(&state.entities, &def, input).await,
        None => Ok(input),
    }
}

/// The fields of the record that `input` left to the store: names only.
pub fn kept(state: &AppState, command: &str, input: &Value) -> Option<Vec<String>> {
    let def = target(state, command)?;
    let sent = input["data"].as_object()?;
    let fields = def.schema["properties"].as_object()?;
    Some(
        fields
            .keys()
            .filter(|f| !sent.contains_key(*f) && !partial::may_send(&def, f))
            .cloned()
            .collect(),
    )
}

/// [`partial::guard`] for a refusal of an update; any other stays as it is.
pub fn guard(state: &AppState, command: &str, sent: &Value, e: CommandError) -> CommandError {
    match target(state, command) {
        Some(_) => partial::guard(sent, e),
        None => e,
    }
}
