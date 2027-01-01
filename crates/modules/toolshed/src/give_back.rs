//! `loan.give_back`, and `loan.remind`, which only writes a line in the log.

use crate::MODULE;
use karb_core::sdk::{
    Audit, Autonomy, Command, CommandError, Ctx, Db, Value, anyhow, async_trait, cancel_key, json,
};
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LoanInput {
    pub id: String,
}

fn other(e: impl Into<anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

pub struct GiveBack {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for GiveBack {
    const NAME: &'static str = "loan.give_back";
    const DESCRIPTION: &'static str = "Mark a lent tool as given back today.";
    const PERMISSION: &'static str = "loan:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = LoanInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: LoanInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let found = tx.records().get("loan", &i.id).await.map_err(other)?;
        let Some(loan) = found else {
            return Err(CommandError::EntityNotFound);
        };
        let mut data = loan["data"].clone();
        let today = ctx.clock.now().format("%Y-%m-%d").to_string();
        data["returned_on"] = json!(today);
        let version = loan["version"].as_i64().unwrap_or_default();
        tx.update(ctx, "loan", &i.id, data, version).await?;
        let key = format!("due:{}", i.id);
        cancel_key(tx.conn(), ctx, MODULE, &key)
            .await
            .map_err(other)?;
        tx.commit().await?;
        Ok(json!({ "id": i.id, "returned_on": today }))
    }
}

pub struct Remind {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Remind {
    const NAME: &'static str = "loan.remind";
    const DESCRIPTION: &'static str = "System only: notes in the log that a lent tool is due.";
    const PERMISSION: &'static str = "loan:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = LoanInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: LoanInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let found = tx.records().get("loan", &i.id).await.map_err(other)?;
        let out = found.is_some_and(|l| l["data"]["returned_on"] == "");
        if out {
            tx.audit(
                ctx,
                Audit {
                    entity_type: "loan",
                    entity_id: &i.id,
                    event: "loan.reminder_due",
                    changed: &[],
                },
            )
            .await?;
            tx.commit().await?;
        }
        Ok(json!({ "due": out }))
    }
}
