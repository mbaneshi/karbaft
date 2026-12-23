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
//!
//! A change names only rows the key may see: for a key that reads published
//! records only, any other row answers as one that does not exist.

use crate::app::AppState;
use karb_core::{
    command::{CommandError, FieldErrors},
    ctx::Ctx,
    entity::EntityDef,
    proposal::{Submitted, Why},
};
use serde_json::{Map, Value, json};
use sqlx::AssertSqlSafe;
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

fn may_send(def: &EntityDef, field: &str) -> bool {
    def.agent_fields().is_empty() || def.agent_fields().iter().any(|f| f == field)
}

/// What a door says `command` takes: for an update, any of the fields the
/// caller may send, none of them required.
pub fn door_schema(state: &AppState, command: &str, mut schema: Value) -> Value {
    let Some(def) = target(state, command) else {
        return schema;
    };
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
            fields.retain(|name, _| may_send(&def, name));
        }
    }
    schema
}

/// What a door does with a call: the change is completed from the stored
/// record and goes through [`karb_core::proposal::Proposals::submit`]. With
/// `published_only`, it is judged as if every row the key may not see were
/// not there.
pub async fn file(
    state: &AppState,
    ctx: &Ctx,
    command: &str,
    sent: &Value,
    published_only: bool,
    why: Why<'_>,
) -> Result<Submitted, CommandError> {
    let mut input = sent.clone();
    let swaps = if published_only {
        hide(state, command, &mut input).await?
    } else {
        Vec::new()
    };
    let done = match fill(state, command, input).await {
        Ok(whole) => state
            .proposals
            .submit(ctx, command, whole, why)
            .await
            .map_err(|e| guard(state, command, sent, e)),
        Err(e) => Err(e),
    };
    done.map_err(|e| unhide(e, &swaps))
}

/// Puts an id that no row has where a create or an update names a row that no
/// visitor sees, so that whatever judges the call next answers exactly as for
/// a missing row. Returns (stand-in, the id sent).
async fn hide(
    state: &AppState,
    command: &str,
    input: &mut Value,
) -> Result<Vec<(String, String)>, CommandError> {
    let mut swaps = Vec::new();
    let Some((type_, verb @ ("create" | "update"))) = command.split_once('.') else {
        return Ok(swaps);
    };
    let Some(def) = state.modules.entity(type_) else {
        return Ok(swaps);
    };
    let mut named = Vec::new();
    if verb == "update" {
        named.push(("/id".to_owned(), def.clone()));
    }
    for r in &def.refs {
        if let Some(target) = state.modules.entity(&r.target) {
            named.push((format!("/data/{}", r.field), target));
        }
    }
    for (at, def) in named {
        let Some(slot) = input.pointer_mut(&at) else {
            continue;
        };
        let Some(id) = slot.as_str().map(str::to_owned) else {
            continue;
        };
        if hidden(state, &def, &id).await? {
            let stand_in = format!("00000000-0000-0000-0000-{:012}", swaps.len());
            *slot = stand_in.clone().into();
            swaps.push((stand_in, id));
        }
    }
    Ok(swaps)
}

/// Whether the row is there and the type's public rule hides it; with no rule
/// no row is public.
async fn hidden(state: &AppState, def: &EntityDef, id: &str) -> Result<bool, CommandError> {
    let public = def
        .public_condition(&def.table)
        .unwrap_or_else(|| "0".to_owned());
    let sql = format!(
        "SELECT EXISTS(SELECT 1 FROM {} WHERE id = ? AND NOT ({public}))",
        def.table
    );
    Ok(sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(id)
        .fetch_one(&state.pool)
        .await
        .map_err(anyhow::Error::from)?)
}

/// A refusal quotes the id that was sent, not its stand-in.
fn unhide(e: CommandError, swaps: &[(String, String)]) -> CommandError {
    let CommandError::Invalid(errors) = e else {
        return e;
    };
    let mut told = FieldErrors::default();
    for (pointer, message) in errors.iter() {
        let message = swaps.iter().fold(message.clone(), |m, (stand_in, sent)| {
            m.replace(&format!("{stand_in:?}"), &format!("{sent:?}"))
        });
        let code = errors.codes.get(pointer).cloned().unwrap_or_default();
        told.insert(pointer.clone(), code, message);
    }
    CommandError::Invalid(told)
}

/// The whole input of `command`, filled from the stored record. Any other
/// command, and an input not shaped like an update, comes back as it was, for
/// the command itself to judge.
pub async fn fill(state: &AppState, command: &str, input: Value) -> Result<Value, CommandError> {
    let Some(def) = target(state, command) else {
        return Ok(input);
    };
    let (Some(id), Some(version), Some(sent)) = (
        input["id"].as_str(),
        input["version"].as_i64(),
        input["data"].as_object(),
    ) else {
        return Ok(input);
    };
    let mut errors = FieldErrors::default();
    for field in sent.keys().filter(|f| !may_send(&def, f)) {
        errors.insert(
            format!("/data/{}", field.replace('~', "~0").replace('/', "~1")),
            "api.field_not_readable".to_owned(),
            "this key may not read this field, so it may not send it; it is kept".to_owned(),
        );
    }
    if !errors.is_empty() {
        return Err(CommandError::Invalid(errors));
    }
    let stored = state
        .entities
        .get(&def, id)
        .await?
        .ok_or(CommandError::EntityNotFound)?;
    let current = stored["version"].as_i64().unwrap_or_default();
    if current != version {
        return Err(CommandError::EntityConflict { current });
    }
    let mut data: Map<String, Value> = stored["data"].as_object().cloned().unwrap_or_default();
    data.extend(sent.clone());
    let mut whole = input.clone();
    whole["data"] = data.into();
    Ok(whole)
}

/// The fields of the record that `input` left to the store: names only.
pub fn kept(state: &AppState, command: &str, input: &Value) -> Option<Vec<String>> {
    let def = target(state, command)?;
    let sent = input["data"].as_object()?;
    let fields = def.schema["properties"].as_object()?;
    Some(
        fields
            .keys()
            .filter(|f| !sent.contains_key(*f) && !may_send(&def, f))
            .cloned()
            .collect(),
    )
}

/// A refusal of a filled input, without anything said about a field the caller
/// did not send: such a message may quote what is stored.
pub fn guard(state: &AppState, command: &str, sent: &Value, e: CommandError) -> CommandError {
    if target(state, command).is_none() {
        return e;
    }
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
