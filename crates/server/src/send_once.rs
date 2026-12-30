//! The one call of a send that must not be repeated
//! (`ModuleBuilder::sends_once`). The module marks its row before the call
//! (claim) and records how it ended (finish); this makes the call between the
//! two, once. It is not the outbox, which sends again when an answer is lost:
//! a channel that customers read must not get the same message twice.

use crate::app::AppState;
use karb_core::auth::Actor;
use karb_core::capability::{Capabilities, CapabilityError};
use karb_core::command::CommandError;
use karb_core::ctx::Ctx;
use serde_json::{Value, json};

/// Takes one queued send and makes it; whether there was one.
pub async fn deliver_once(state: &AppState, caps: &Capabilities) -> Result<bool, CommandError> {
    for [claim, finish] in state.modules.sends_once() {
        if deliver(state, caps, claim, finish).await? {
            return Ok(true);
        }
    }
    Ok(false)
}

async fn deliver(
    state: &AppState,
    caps: &Capabilities,
    claim: &str,
    finish: &str,
) -> Result<bool, CommandError> {
    // A job that holds what these two commands ask, and nothing else.
    let listed = state.commands.list();
    let listed = listed.as_array().into_iter().flatten();
    let rights: Vec<&str> = listed
        .filter(|c| c["name"] == claim || c["name"] == finish)
        .filter_map(|c| c["permission"].as_str())
        .collect();
    let ctx = Ctx {
        lang: None,
        actor: Actor::job(&rights),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    // While the module is switched off its command says so: nothing to send.
    let out = match state.commands.run(&ctx, claim, json!({})).await {
        Ok(out) => out,
        Err(CommandError::ModuleDisabled) => return Ok(false),
        Err(e) => return Err(e),
    };
    let next = &out["next"];
    let (Some(id), Some(handle), Some(text)) = (
        next["id"].as_str(),
        next["handle"].as_str(),
        next["text"].as_str(),
    ) else {
        return Ok(false);
    };
    let ending = ending(caps.messenger().send(handle, text).await);
    let input = json!({"id": id, "ending": ending});
    state.commands.run(&ctx, finish, input).await?;
    Ok(true)
}

/// `refused` only where the answer says the message was not taken.
fn ending(result: Result<String, CapabilityError>) -> Value {
    json!(match result {
        Ok(_) => "sent",
        Err(CapabilityError::Auth | CapabilityError::Quota | CapabilityError::InvalidRecipient) =>
            "refused",
        Err(
            CapabilityError::Unavailable(_)
            | CapabilityError::Unknown(_)
            | CapabilityError::Other(_),
        ) => "unclear",
    })
}
