//! The one call of a send that must not be repeated
//! (`ModuleBuilder::sends_once`). The module marks its row before the call
//! (claim) and records how it ended (finish); this makes the call between the
//! two, once. It is not the outbox, which sends again when an answer is lost:
//! a channel that customers read must not get the same message twice.
//!
//! What the two commands say: claim takes `{}` and answers `{"next": null}`
//! or `{"next": {"id", "handle", "text"}}`; finish takes `{"id", "ending"}`,
//! the ending being `sent`, `refused` or `unclear`.

use crate::app::AppState;
use karb_core::auth::Actor;
use karb_core::capability::{Capabilities, CapabilityError};
use karb_core::command::CommandError;
use karb_core::ctx::Ctx;
use serde_json::{Value, json};

/// One module's pair, and the rights its two commands ask.
pub struct Send {
    claim: &'static str,
    finish: &'static str,
    rights: Vec<String>,
}

/// The modules' pairs. Read once: the list of commands builds every schema.
pub fn sends(state: &AppState) -> Vec<Send> {
    let listed = state.commands.list();
    let right = |name: &str| {
        let all = listed.as_array().into_iter().flatten();
        let found = all.filter(|c| c["name"] == name);
        found
            .filter_map(|c| c["permission"].as_str())
            .collect::<String>()
    };
    let pairs = state.modules.sends_once().into_iter();
    pairs
        .map(|[claim, finish]| Send {
            claim,
            finish,
            rights: vec![right(claim), right(finish)],
        })
        .collect()
}

/// Takes one queued send and makes it; whether there was one. A module whose
/// send fails does not take the next one's turn.
pub async fn deliver_once(
    state: &AppState,
    caps: &Capabilities,
    sends: &[Send],
) -> Result<bool, CommandError> {
    let mut failed = None;
    for send in sends {
        match deliver(state, caps, send).await {
            Ok(true) => return Ok(true),
            Ok(false) => {}
            Err(e) => {
                let claim = send.claim;
                tracing::warn!(
                    code = e.code(),
                    claim,
                    "a once-only step failed; a message already sent is not sent again"
                );
                failed = Some(e);
            }
        }
    }
    failed.map_or(Ok(false), Err)
}

async fn deliver(state: &AppState, caps: &Capabilities, send: &Send) -> Result<bool, CommandError> {
    // A job that holds what these two commands ask, and nothing else.
    let rights: Vec<&str> = send.rights.iter().map(String::as_str).collect();
    let ctx = Ctx {
        lang: None,
        actor: Actor::job(&rights),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    // While the module is switched off its command says so: nothing to send.
    let out = match state.commands.run(&ctx, send.claim, json!({})).await {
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
    state.commands.run(&ctx, send.finish, input).await?;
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
