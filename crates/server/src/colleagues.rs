//! What the server does when a colleague is switched off.
//!
//! The kernel ends sessions, sign-in links, codes and chat links in the same
//! transaction that switches the person off, and from that moment no key of
//! theirs opens anything. What the kernel does not know about follows here,
//! run by a subscription on `user.switched_off` (who: the event's record;
//! by whom: its actor).

use karb_core::module::ModuleRegistry;
use karb_core::sdk::sqlx::SqlitePool;
use karb_core::sdk::{Autonomy, Command, CommandError, Ctx, SubscriptionDecl, anyhow, async_trait};
use karb_core::staff;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The secretary: requests, customers, appointments and orders. No
/// settings, pages, people or keys, and no erase. `write` includes changing
/// and deleting a record of that type.
/// What no module's manifest can say yet: the accounts of a site's visitors
/// and its files are the kernel's. Here until those two parts have a manifest.
const KERNEL_RIGHTS: &[(&str, &str)] = &[
    ("secretary", "end_user:read"),
    // The site's own files; another person's need `storage:members`.
    ("writer", "storage:read"),
    ("writer", "storage:write"),
];

/// Writes the ready roles, so a new release's lists reach every site.
pub(crate) async fn ensure_roles(
    pool: &SqlitePool,
    modules: &ModuleRegistry,
) -> anyhow::Result<()> {
    let mut roles = modules.ready_roles(); // the door stands until the row leaves
    for &(name, right) in KERNEL_RIGHTS {
        roles.entry(name).or_default().insert(right.to_owned());
    }
    for (name, rights) in roles {
        let rights: Vec<String> = rights.into_iter().collect();
        staff::ensure_role(pool, name, &rights).await?;
    }
    Ok(())
}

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

/// Its name stands in the job rows of sites: to be taken out after the big
/// version.
///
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

/// The command that ends a turn.
pub(crate) fn register(m: &mut karb_core::module::ModuleBuilder, _: &SqlitePool) {
    m.command(EndTurns);
}
