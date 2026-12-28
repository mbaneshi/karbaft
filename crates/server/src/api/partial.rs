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
    change::Changes,
    command::{CommandError, FieldErrors},
    ctx::Ctx,
    proposal::{Submitted, Why},
};
use serde_json::Value;
use sqlx::AssertSqlSafe;

/// The kernel's door for a change, over the types the site offers agents.
fn changes(state: &AppState) -> Changes {
    Changes::new(
        state.proposals.clone(),
        state.entities.clone(),
        state.modules.agent_proposed(),
    )
}

/// What a door says `command` takes: for an update, any of the fields the
/// caller may send, none of them required.
pub fn door_schema(state: &AppState, command: &str, schema: Value) -> Value {
    changes(state).schema(command, schema)
}

/// What a door does with a call: a change goes to the kernel's door for
/// changes, any other command through
/// [`karb_core::proposal::Proposals::submit`]. With `published_only`, it is
/// judged as if every row the key may not see were not there.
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
    let changes = changes(state);
    let done = if changes.takes(command) {
        changes
            .propose(ctx, command, &input, why)
            .await
            .map(Submitted::Proposed)
    } else {
        state.proposals.submit(ctx, command, input, why).await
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
        if hidden(state, &def.table, def.public_condition(&def.table), &id).await? {
            let stand_in = format!("00000000-0000-0000-0000-{:012}", swaps.len());
            *slot = stand_in.clone().into();
            swaps.push((stand_in, id));
        }
    }
    Ok(swaps)
}

/// Whether the row is there and the type's public rule hides it; with no rule
/// no row is public.
async fn hidden(
    state: &AppState,
    table: &str,
    public: Option<String>,
    id: &str,
) -> Result<bool, CommandError> {
    let public = public.unwrap_or_else(|| "0".to_owned());
    let sql = format!("SELECT EXISTS(SELECT 1 FROM {table} WHERE id = ? AND NOT ({public}))");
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

/// The fields of the record that `input` left to the store: names only.
pub fn kept(state: &AppState, command: &str, input: &Value) -> Option<Vec<String>> {
    changes(state).kept(command, input)
}
