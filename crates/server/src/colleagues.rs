//! What the server does when a colleague is switched off.
//!
//! The kernel ends sessions, sign-in links, codes and chat links in the same
//! transaction that switches the person off, and from that moment no key of
//! theirs opens anything. What the kernel does not know about follows here,
//! run by a subscription on `user.switched_off` (who: the event's record;
//! by whom: its actor).

use karb_core::sdk::{Autonomy, Command, CommandError, Ctx, SubscriptionDecl, async_trait};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The server's own subscriptions, beside the modules'.
pub(crate) fn subscriptions() -> Vec<(String, SubscriptionDecl)> {
    vec![(
        "server".to_owned(),
        SubscriptionDecl {
            name: "server.user_switched_off",
            event: "user.switched_off",
            command: EndTurns::NAME,
            delay: std::time::Duration::ZERO,
            perms: &["colleagues:system"],
        },
    )]
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct SwitchedOff {
    #[allow(dead_code)]
    pub entity_type: String,
    #[allow(dead_code)]
    pub entity_id: String,
    #[allow(dead_code)]
    pub event: String,
    #[allow(dead_code)]
    pub at: String,
}

#[derive(Serialize)]
pub(crate) struct Ended {
    pub turns: u64,
}

/// The one place for ending the person's unfinished assistant turns. The
/// engine does not offer that yet; until it does, a turn of theirs stops at
/// its next step because no such user is on.
pub(crate) struct EndTurns;

#[async_trait]
impl Command for EndTurns {
    const NAME: &'static str = "colleagues.end_turns";
    const DESCRIPTION: &'static str = "End the unfinished assistant turns of a user who was switched off. Run by the subscription on user.switched_off. System only.";
    const PERMISSION: &'static str = "colleagues:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SwitchedOff;
    type Output = Ended;

    async fn execute(&self, _ctx: &Ctx, _input: SwitchedOff) -> Result<Ended, CommandError> {
        Ok(Ended { turns: 0 })
    }
}
