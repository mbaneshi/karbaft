//! A customer's account goes, their tickets go with it (the founder, 31
//! December 2026). The module follows the kernel's own events, so it happens
//! shortly after the account is gone, not in the same transaction.

use karb_core::sdk::{
    Autonomy, Caller, Command, CommandError, Ctx, Db, Find, SubscriptionDecl, Value, async_trait,
    json,
};
use schemars::JsonSchema;
use serde::Deserialize;
use std::time::Duration;

/// Erased on request, and purged when an account is left unused.
pub(crate) const SUBSCRIPTIONS: [SubscriptionDecl; 2] = [
    on("tickets.account_erased", "end_user.erased"),
    on("tickets.account_purged", "end_user.purged"),
];

const fn on(name: &'static str, event: &'static str) -> SubscriptionDecl {
    SubscriptionDecl {
        name,
        event,
        command: Forget::NAME,
        delay: Duration::ZERO,
        perms: &["tickets:system"],
    }
}

/// What a subscription hands its command.
#[derive(Deserialize, JsonSchema)]
pub struct ForgetIn {
    pub entity_type: String,
    /// The account's id.
    pub entity_id: String,
}

pub(crate) struct Forget {
    pub db: Db,
}

#[async_trait]
impl Command for Forget {
    const NAME: &'static str = "tickets.forget";
    const DESCRIPTION: &'static str =
        "System only: deletes the tickets of an account that is gone.";
    const PERMISSION: &'static str = "tickets:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    const CALLERS: &'static [Caller] = Caller::JOBS;
    type Input = ForgetIn;
    type Output = Value;
    async fn execute(&self, ctx: &Ctx, input: ForgetIn) -> Result<Value, CommandError> {
        if input.entity_type != "end_user" {
            return Ok(json!({"deleted": 0}));
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let find = Find::all().eq("subject_id", input.entity_id);
        let rows = tx.records().find("ticket", &find).await?;
        for row in &rows {
            let id = row["id"].as_str().unwrap_or_default();
            let version = row["version"].as_i64().unwrap_or_default();
            tx.delete(ctx, "ticket", id, version).await?;
        }
        // Nothing to delete is nothing to commit: a write must log an event.
        if !rows.is_empty() {
            tx.commit().await?;
        }
        Ok(json!({"deleted": rows.len()}))
    }
}
