//! What the server does when a colleague is switched off.
//!
//! The kernel ends sessions, sign-in links, codes and chat links in the same
//! transaction that switches the person off, and from that moment no key of
//! theirs opens anything. What the kernel does not know about follows here,
//! run by a subscription on `user.switched_off` (who: the event's record;
//! by whom: its actor).

use karb_core::sdk::sqlx::SqlitePool;
use karb_core::sdk::{Autonomy, Command, CommandError, Ctx, SubscriptionDecl, anyhow, async_trait};
use karb_core::staff;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The secretary: requests, customers, appointments and orders. No
/// settings, pages, people or keys, and no erase. `write` includes changing
/// and deleting a record of that type.
pub const SECRETARY: &[&str] = &[
    // Requests.
    "lead:read",
    "lead:write",
    "shop_request:read",
    "shop_request:write",
    // Orders (the records arrive with the shop's cart), and what was sold.
    // The count of new ones is numbers only.
    "shop_order:read",
    "shop_order:count",
    "shop_payment_claim:read",
    "shop_product:read",
    "shop_category:read",
    // As a visitor sees it: published questions.
    "faq_item:read",
    // Customers.
    "crm_contact:read",
    "crm_contact:write",
    "crm_business:read",
    "crm_business:write",
    "crm_opportunity:read",
    "crm_opportunity:write",
    "crm_activity:read",
    "crm_activity:write",
    "end_user:read",
    // Appointments; how they are set up is only read.
    "booking:read",
    "booking:write",
    "appointment:visit",
    "booking_settings:read",
    "service:read",
    "service_requirement:read",
    "provider:read",
    "provider_service:read",
    "location:read",
    "availability_rule:read",
    "availability_override:read",
    "resource_pool:read",
    "resource_unit:read",
];

/// The writer: pages, posts and media. No customer data at all.
pub const WRITER: &[&str] = &[
    "page:read",
    "page:write",
    "post:read",
    "post:write",
    "composition:read",
    "composition:write",
    "faq_item:read",
    "faq_item:write",
    // The site's own files; another person's need `storage:members`.
    "storage:read",
    "storage:write",
];

/// Shop orders and nothing else: the list, one order with what the buyer said
/// about paying, and its moves (which record money).
pub const ORDERS: &[&str] = &[
    "shop_order:read",
    "shop_order:write",
    "shop_order:count",
    "shop_payment_claim:read",
];

/// Writes the ready roles, so a new release's lists reach every site.
pub(crate) async fn ensure_roles(pool: &SqlitePool) -> anyhow::Result<()> {
    for (name, perms) in [
        ("secretary", SECRETARY),
        ("orders", ORDERS),
        ("writer", WRITER),
    ] {
        let perms: Vec<String> = perms.iter().map(|p| (*p).to_owned()).collect();
        staff::ensure_role(pool, name, &perms).await?;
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

/// The roles colleagues take turns in, and the command that ends a turn.
pub(crate) async fn register_commands(
    commands: &mut karb_core::command::Commands,
    pool: &SqlitePool,
) -> anyhow::Result<()> {
    ensure_roles(pool).await?;
    commands.register(EndTurns);
    Ok(())
}
