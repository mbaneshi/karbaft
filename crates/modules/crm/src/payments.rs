//! Payment evidence: money a person says was collected, with its date and
//! reference, and who verified it.
//!
//! A paying customer is counted from these rows, never from a deal's stage.
//! The rows are written only by the two commands below, which only a person
//! may run; the generated record commands cannot reach them. A row is never
//! edited or removed: a mistake is voided, with a reason, and stays. It holds
//! no contact data, and a deal that holds one, voided or not, is not deleted
//! (`Opportunity::HELD_BY`).

use crate::outreach::no_visitors;
use crate::{CUSTOMER_STAGES, Opportunity};
use karb_core::sdk::{
    ActorKind, Audit, Autonomy, Command, CommandError, Ctx, Currency, Db, Entity, Value, anyhow,
    async_trait, currency_in, json, sqlx,
};
use schemars::JsonSchema;
use serde::Deserialize;

pub const SETUP: &str = "
    CREATE TABLE IF NOT EXISTS crm_payment (
        id INTEGER PRIMARY KEY,
        opportunity_id TEXT NOT NULL,
        business_id TEXT NOT NULL,
        amount_rial INTEGER NOT NULL,
        paid_on TEXT NOT NULL,
        reference TEXT NOT NULL,
        verified_by TEXT NOT NULL,
        verified_at TEXT NOT NULL,
        voided_by TEXT,
        voided_at TEXT,
        void_reason TEXT
    );
";

fn other(e: sqlx::Error) -> CommandError {
    CommandError::Other(e.into())
}

/// Only a person vouches for money.
pub(crate) fn person(ctx: &Ctx, command: &str) -> Result<(), CommandError> {
    no_visitors(ctx, command)?;
    match ctx.actor.kind {
        ActorKind::Human => Ok(()),
        _ => Err(CommandError::Forbidden {
            reason: "only a person may do this".to_owned(),
        }),
    }
}

fn refused(code: &str) -> Result<Value, CommandError> {
    Ok(json!({ "refused": code }))
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RecordPaymentInput {
    pub opportunity: String,
    /// Whole rials actually collected.
    pub amount_rial: i64,
    /// The day the money arrived, `YYYY-MM-DD`.
    pub paid_on: String,
    /// What proves it: a bank tracking number, a receipt number.
    pub reference: String,
}

pub struct RecordPayment {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for RecordPayment {
    const NAME: &'static str = "crm.payment.record";
    const DESCRIPTION: &'static str = "Record money collected on a sales opportunity, with its date and reference; whoever runs it is recorded as having verified it. An open opportunity moves to payment received.";
    const PERMISSION: &'static str = "crm_payment:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = RecordPaymentInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: RecordPaymentInput) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let reference = input.reference.trim();
        let now = ctx.clock.now();
        if input.amount_rial <= 0 {
            return refused("amount_not_positive");
        }
        if reference.is_empty() || reference.chars().count() > 120 {
            return refused("reference_missing");
        }
        let Ok(day) = input.paid_on.parse::<chrono::NaiveDate>() else {
            return refused("date_invalid");
        };
        // A day ahead covers every time zone's "today".
        if day > (now + chrono::Duration::days(1)).date_naive() {
            return refused("date_in_future");
        }
        let mut tx = self.db.write(Self::NAME).await?;
        // Payments are stored as whole rials (SQL column): closed on a site
        // whose currency is not rial (ADR 00NN, M2).
        if currency_in(tx.conn())
            .await
            .map_err(crate::outreach::other)?
            != Currency::IRR
        {
            return refused("currency_closed");
        }
        let found: Option<(String, i64)> =
            sqlx::query_as("SELECT data, version FROM crm_crm_opportunity WHERE id = ?")
                .bind(&input.opportunity)
                .fetch_optional(tx.conn())
                .await
                .map_err(other)?;
        let Some((data, version)) = found else {
            return Err(CommandError::EntityNotFound);
        };
        let mut data: Value = serde_json::from_str(&data).map_err(anyhow::Error::from)?;
        let stage = data["stage"].as_str().unwrap_or("discovered").to_owned();
        if stage == "lost" {
            return refused("deal_lost");
        }
        let business = data["business"].as_str().unwrap_or("").to_owned();
        let (used,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM crm_payment WHERE reference = ? AND voided_at IS NULL",
        )
        .bind(reference)
        .fetch_one(tx.conn())
        .await
        .map_err(other)?;
        if used > 0 {
            return refused("reference_used");
        }
        let at = now.format(crate::outreach::TS).to_string();
        sqlx::query(
            "INSERT INTO crm_payment (opportunity_id, business_id, amount_rial, paid_on,
                                      reference, verified_by, verified_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&input.opportunity)
        .bind(&business)
        .bind(input.amount_rial)
        .bind(day.to_string())
        .bind(reference)
        .bind(&ctx.actor.username)
        .bind(&at)
        .execute(tx.conn())
        .await
        .map_err(other)?;
        tx.audit(
            ctx,
            Audit {
                entity_type: Opportunity::TYPE,
                entity_id: &input.opportunity,
                event: "crm_opportunity.payment_recorded",
                changed: &[],
            },
        )
        .await?;
        let open = !CUSTOMER_STAGES.contains(&stage.as_str());
        if open {
            data["stage"] = json!("payment_received");
            data["won_at"] = json!(at);
            data["next_follow_up"] = Value::Null;
            data["stale"] = json!(false);
            tx.update(ctx, Opportunity::TYPE, &input.opportunity, data, version)
                .await?;
        }
        tx.commit().await?;
        let stage = if open { "payment_received" } else { &stage };
        Ok(json!({ "recorded": true, "stage": stage }))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VoidPaymentInput {
    pub id: i64,
    pub reason: String,
}

pub struct VoidPayment {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for VoidPayment {
    const NAME: &'static str = "crm.payment.void";
    const DESCRIPTION: &'static str = "Void a recorded payment that was entered by mistake, with the reason; the row stays and is no longer counted.";
    const PERMISSION: &'static str = "crm_payment:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = VoidPaymentInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: VoidPaymentInput) -> Result<Value, CommandError> {
        person(ctx, Self::NAME)?;
        let reason = input.reason.trim();
        if reason.is_empty() || reason.chars().count() > 200 {
            return refused("reason_missing");
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let found: Option<(String, Option<String>)> =
            sqlx::query_as("SELECT opportunity_id, voided_at FROM crm_payment WHERE id = ?")
                .bind(input.id)
                .fetch_optional(tx.conn())
                .await
                .map_err(other)?;
        let Some((opportunity, voided)) = found else {
            return Err(CommandError::EntityNotFound);
        };
        if voided.is_some() {
            return refused("already_voided");
        }
        sqlx::query(
            "UPDATE crm_payment SET voided_by = ?, voided_at = ?, void_reason = ? WHERE id = ?",
        )
        .bind(&ctx.actor.username)
        .bind(ctx.clock.now().format(crate::outreach::TS).to_string())
        .bind(reason)
        .bind(input.id)
        .execute(tx.conn())
        .await
        .map_err(other)?;
        tx.audit(
            ctx,
            Audit {
                entity_type: Opportunity::TYPE,
                entity_id: &opportunity,
                event: "crm_opportunity.payment_voided",
                changed: &[],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(json!({ "voided": true }))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PaymentsInput {}

pub struct Payments {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Payments {
    const NAME: &'static str = "crm.payments";
    const DESCRIPTION: &'static str =
        "The verified payments of sales opportunities, without the voided ones, oldest first.";
    const PERMISSION: &'static str = "crm_opportunity:read";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = PaymentsInput;
    type Output = Value;

    async fn execute(&self, _ctx: &Ctx, _input: PaymentsInput) -> Result<Value, CommandError> {
        type Row = (i64, String, String, i64, String, String, String, String);
        let mut read = self.db.read().await?;
        let rows: Vec<Row> = sqlx::query_as(
            "SELECT id, opportunity_id, business_id, amount_rial, paid_on, reference,
                    verified_by, verified_at
             FROM crm_payment WHERE voided_at IS NULL ORDER BY id",
        )
        .fetch_all(read.conn())
        .await
        .map_err(other)?;
        let payments: Vec<Value> = rows
            .into_iter()
            .map(
                |(id, opportunity, business, amount_rial, paid_on, reference, by, at)| {
                    json!({ "id": id, "opportunity": opportunity, "business": business,
                        "amount_rial": amount_rial, "paid_on": paid_on,
                        "reference": reference, "verified_by": by, "verified_at": at })
                },
            )
            .collect();
        Ok(json!({ "payments": payments }))
    }
}
