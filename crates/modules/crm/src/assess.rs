//! The next step on a deal, chosen by a person. "Not suitable" takes a reason,
//! marks the business rejected so it is not filed again, and stops what is
//! waiting; choosing any other step takes back that rejection, and only that.
//!
//! The choice is also kept in a side table only this module's commands write.
//! The record's update hook holds the two equal, so a generic create or
//! update cannot choose a step. The table also remembers which deal's choice
//! rejected a business.

use crate::outreach::{SQL_BUSINESS, SQL_OPPORTUNITY, fetch, withdraw_waiting};
use crate::payments::person;
use crate::{Business, NextStep, Opportunity, Verification};
use karb_core::sdk::{
    Autonomy, Column, Command, CommandError, Ctx, Db, Entity, RecordHook, SideTable,
    SqliteConnection, Tx, Value, anyhow, async_trait, json, sqlx,
};
use schemars::JsonSchema;
use serde::Deserialize;

pub const SETUP: &str = "
    CREATE TABLE IF NOT EXISTS crm_next_step (
        opportunity_id TEXT PRIMARY KEY,
        business_id TEXT NOT NULL,
        step TEXT NOT NULL,
        reason TEXT NOT NULL,
        rejected_business INTEGER NOT NULL DEFAULT 0
    );
";

/// The choices, declared so that the deal's hook can read them and that they
/// go with their deal. [`SETUP`] makes the table first. They are written by
/// the statements of this file alone: a reason is a person's words, which no
/// column of a side table may take, so none passes through here.
pub(crate) fn chosen() -> SideTable {
    SideTable::new("crm_next_step")
        .key("opportunity_id", Column::Id)
        .required("business_id", Column::Id)
        .required("step", Column::Word(&[]))
        .required("reason", Column::Word(&[]))
        .required("rejected_business", Column::Flag)
        .goes_with(Opportunity::TYPE)
}

/// Refuses a record whose step or reason is not what a command last wrote.
pub(crate) async fn hold(hook: &mut RecordHook<'_>, id: &str, data: &Value) -> anyhow::Result<()> {
    let row = hook.row(&chosen(), id).await?.unwrap_or_default();
    anyhow::ensure!(
        data["next_step"].as_str().unwrap_or("none") == row["step"].as_str().unwrap_or("none")
            && data["next_step_reason"].as_str().unwrap_or("")
                == row["reason"].as_str().unwrap_or(""),
        "the next step is chosen only through crm.next_step.set"
    );
    Ok(())
}

/// A business that is no longer rejected was taken back by someone: no deal's
/// choice may claim a later rejection.
pub(crate) async fn release(
    conn: &mut SqliteConnection,
    business: &str,
    data: &Value,
) -> anyhow::Result<()> {
    if data["verification"] != json!(Verification::Rejected) {
        sqlx::query("UPDATE crm_next_step SET rejected_business = 0 WHERE business_id = ?")
            .bind(business)
            .execute(conn)
            .await?;
    }
    Ok(())
}

/// Writes the choice on the deal, on the caller's transaction, with any other
/// fields that change with it.
pub(crate) async fn choose(
    tx: &mut Tx,
    ctx: &Ctx,
    opportunity: &str,
    step: NextStep,
    reason: &str,
    also: &[(&str, Value)],
) -> Result<String, CommandError> {
    let (mut deal, version) = fetch(tx.conn(), SQL_OPPORTUNITY, opportunity)
        .await?
        .ok_or(CommandError::EntityNotFound)?;
    let business = deal["business"].as_str().unwrap_or("").to_owned();
    deal["next_step"] = json!(step);
    deal["next_step_reason"] = json!(reason);
    for (field, value) in also {
        deal[*field] = value.clone();
    }
    sqlx::query(
        "INSERT INTO crm_next_step (opportunity_id, business_id, step, reason)
         VALUES (?, ?, ?, ?)
         ON CONFLICT (opportunity_id) DO UPDATE
         SET business_id = excluded.business_id, step = excluded.step, reason = excluded.reason",
    )
    .bind(opportunity)
    .bind(&business)
    .bind(json!(step).as_str().unwrap_or("none").to_owned())
    .bind(reason)
    .execute(tx.conn())
    .await
    .map_err(anyhow::Error::from)?;
    tx.update(ctx, Opportunity::TYPE, opportunity, deal, version)
        .await?;
    Ok(business)
}

async fn set_verification(
    tx: &mut Tx,
    ctx: &Ctx,
    business: &str,
    to: impl FnOnce(&Value) -> Option<Verification>,
) -> Result<bool, CommandError> {
    let Some((mut data, version)) = fetch(tx.conn(), SQL_BUSINESS, business).await? else {
        return Ok(false);
    };
    let Some(to) = to(&data) else {
        return Ok(false);
    };
    data["verification"] = json!(to);
    tx.update(ctx, Business::TYPE, business, data, version)
        .await?;
    Ok(true)
}

/// Sets or clears a deal's claim to having rejected its business.
async fn claim(
    conn: &mut SqliteConnection,
    opportunity: &str,
    holds: bool,
) -> Result<(), CommandError> {
    sqlx::query("UPDATE crm_next_step SET rejected_business = ? WHERE opportunity_id = ?")
        .bind(holds)
        .bind(opportunity)
        .execute(conn)
        .await
        .map_err(anyhow::Error::from)?;
    Ok(())
}

/// Takes back the rejection this deal made, unless another deal of the
/// business is still not suitable: then the claim passes to it.
async fn take_back(
    tx: &mut Tx,
    ctx: &Ctx,
    opportunity: &str,
    business: &str,
) -> Result<(), CommandError> {
    let held: Option<(bool,)> =
        sqlx::query_as("SELECT rejected_business FROM crm_next_step WHERE opportunity_id = ?")
            .bind(opportunity)
            .fetch_optional(tx.conn())
            .await
            .map_err(anyhow::Error::from)?;
    if held != Some((true,)) {
        return Ok(());
    }
    claim(tx.conn(), opportunity, false).await?;
    let other: Option<(String,)> = sqlx::query_as(
        "SELECT opportunity_id FROM crm_next_step
         WHERE business_id = ? AND opportunity_id != ? AND step = 'not_suitable' LIMIT 1",
    )
    .bind(business)
    .bind(opportunity)
    .fetch_optional(tx.conn())
    .await
    .map_err(anyhow::Error::from)?;
    if let Some((other,)) = other {
        return claim(tx.conn(), &other, true).await;
    }
    set_verification(tx, ctx, business, |data| {
        // What it was before: a business a person checked keeps that date.
        let back = match data["verified_at"].as_str() {
            Some(at) if !at.is_empty() => Verification::Verified,
            _ => Verification::Unverified,
        };
        (data["verification"] == json!(Verification::Rejected)).then_some(back)
    })
    .await?;
    Ok(())
}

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
    const DESCRIPTION: &'static str = "A person's choice of what to do next on a sales opportunity. Not suitable needs a reason, marks the business rejected and stops what is waiting; any other step takes that rejection back.";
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
        let business = choose(
            &mut tx,
            ctx,
            &input.opportunity,
            input.step,
            if rejects { reason } else { "" },
            if rejects {
                &[("next_follow_up", Value::Null)]
            } else {
                &[]
            },
        )
        .await?;
        if rejects {
            let did = set_verification(&mut tx, ctx, &business, |data| {
                (data["verification"] != json!(Verification::Rejected))
                    .then_some(Verification::Rejected)
            })
            .await?;
            if did {
                claim(tx.conn(), &input.opportunity, true).await?;
            }
            withdraw_waiting(&mut tx, ctx, &business).await?;
        } else {
            take_back(&mut tx, ctx, &input.opportunity, &business).await?;
        }
        tx.commit().await?;
        Ok(json!({"step": input.step}))
    }
}
