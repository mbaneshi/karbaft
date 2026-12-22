//! The next step on a deal, chosen by a person. "Not suitable" takes a reason
//! and marks the business rejected, so it is not filed again; choosing any
//! other step takes that back.

use crate::payments::person;
use crate::{Business, NextStep, Opportunity, Verification};
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Entity, Value, anyhow, async_trait, json, sqlx,
};
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetNextStepInput {
    pub opportunity: String,
    pub step: NextStep,
    /// Required for "not suitable": a few words.
    #[serde(default)]
    pub reason: String,
}

pub struct SetNextStep {
    pub db: Db,
}

#[async_trait]
impl Command for SetNextStep {
    const NAME: &'static str = "crm.next_step.set";
    const DESCRIPTION: &'static str = "A person's choice of what to do next on a sales opportunity. Not suitable needs a reason and marks the business rejected; any other step takes that back.";
    const PERMISSION: &'static str = "crm_opportunity:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SetNextStepInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: SetNextStepInput) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let rejects = input.step == NextStep::NotSuitable;
        let reason = input.reason.trim();
        if rejects && (reason.is_empty() || reason.chars().count() > 200) {
            return Ok(json!({"refused": "reason_missing"}));
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let Some((mut deal, version)) = read(
            tx.conn(),
            "SELECT data, version FROM crm_crm_opportunity WHERE id = ?",
            &input.opportunity,
        )
        .await?
        else {
            return Err(CommandError::EntityNotFound);
        };
        let rejected_here = deal["next_step"] == json!(NextStep::NotSuitable);
        let business = deal["business"].as_str().unwrap_or("").to_owned();
        deal["next_step"] = json!(input.step);
        deal["next_step_reason"] = json!(if rejects { reason } else { "" });
        tx.update(ctx, Opportunity::TYPE, &input.opportunity, deal, version)
            .await?;
        if rejects || rejected_here {
            let found = read(
                tx.conn(),
                "SELECT data, version FROM crm_crm_business WHERE id = ?",
                &business,
            )
            .await?;
            if let Some((mut data, version)) = found {
                let was = data["verification"] == json!(Verification::Rejected);
                // What it was before: a business a person checked keeps that date.
                let back = match data["verified_at"].as_str() {
                    Some(at) if !at.is_empty() => Verification::Verified,
                    _ => Verification::Unverified,
                };
                if rejects != was {
                    data["verification"] = json!(if rejects {
                        Verification::Rejected
                    } else {
                        back
                    });
                    tx.update(ctx, Business::TYPE, &business, data, version)
                        .await?;
                }
            }
        }
        tx.commit().await?;
        Ok(json!({"step": input.step}))
    }
}

async fn read(
    conn: &mut sqlx::SqliteConnection,
    sql: &'static str,
    id: &str,
) -> Result<Option<(Value, i64)>, CommandError> {
    let row: Option<(String, i64)> = sqlx::query_as(sql)
        .bind(id)
        .fetch_optional(conn)
        .await
        .map_err(anyhow::Error::from)?;
    row.map(|(data, version)| {
        Ok((
            serde_json::from_str(&data).map_err(anyhow::Error::from)?,
            version,
        ))
    })
    .transpose()
}
