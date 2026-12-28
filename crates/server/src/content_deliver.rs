//! The one call of a channel send (module content). The module marks the send
//! `sending` first and records how it ended; this makes the call between the
//! two, once. It is not the outbox, which sends again when an answer is lost:
//! a channel that customers read must not get the same post twice.

use crate::app::AppState;
use karb_core::auth::Actor;
use karb_core::capability::{Capabilities, CapabilityError};
use karb_core::command::CommandError;
use karb_core::ctx::Ctx;
use serde_json::{Value, json};

/// Takes one queued send and makes it; whether there was one.
pub async fn deliver_once(state: &AppState, caps: &Capabilities) -> Result<bool, CommandError> {
    let ctx = Ctx {
        lang: None,
        actor: Actor::job(&["content:deliver"]),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    // While content is switched off its command says so: nothing to send.
    let out = match state
        .commands
        .run(&ctx, "content.publication.claim", json!({}))
        .await
    {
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
    state
        .commands
        .run(
            &ctx,
            "content.publication.finish",
            json!({"id": id, "ending": ending}),
        )
        .await?;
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
