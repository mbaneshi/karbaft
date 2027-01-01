//! Where money moves: checkout, the grant a verified payment makes, the refund.

use super::db;
use super::read::{active_plan, purchase, purchase_for_intent};
use crate::{CheckoutStart, Purchase};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use karb_core::capability::Verified;
use karb_core::clock::to_db;
use karb_core::command::{Autonomy, Command, CommandError, FieldErrors};
use karb_core::ctx::Ctx;
use karb_core::db::begin_write_in;
use karb_core::eventlog::{self, NewEvent};
use karb_core::module_db::Read;
use karb_core::payment::{NewIntent, Payments, PurchaseSink, Purpose};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;
use sqlx::{SqliteConnection, SqlitePool};

/// An end user starts buying the active plan `slug`: the purchase, its
/// payment intent and their events commit together, then the gateway is
/// asked for a payment. `ctx`'s actor is the public caller (a visitor);
/// the subject is never written to the event log.
///
/// Why here: the purchase and its payment intent commit as one, which no door
/// of `Tx` reaches (F, 1 January 2027).
pub async fn checkout(
    payments: &Payments,
    pool: &SqlitePool,
    ctx: &Ctx,
    subject_id: &str,
    slug: &str,
) -> Result<CheckoutStart, CommandError> {
    Read::begin(pool).await?.site().await?.ensure_rial()?;
    let subject_id = subject_id.trim();
    if subject_id.is_empty() || subject_id.len() > 200 {
        return Err(CommandError::Invalid(FieldErrors::root(
            "subject",
            "a purchase needs a signed-in subject".into(),
        )));
    }
    let plan = active_plan(pool, slug)
        .await?
        .ok_or_else(|| CommandError::NotFound(format!("plan {slug}")))?;
    payments.provider_id()?;
    payments.can_grant()?;
    let id = ctx.ids.new_id();
    let intent_id = ctx.ids.new_id();
    let reference = format!("purchase:{id}");
    let at = to_db(ctx.clock.now());
    let mut tx = begin_write_in(pool).await.map_err(db)?;
    payments
        .open_tx(
            &mut tx,
            ctx,
            None,
            NewIntent {
                id: &intent_id,
                purpose: Purpose::Purchase,
                amount_rial: plan.price_rial,
                reference: &reference,
            },
        )
        .await?;
    sqlx::query(
        "INSERT INTO plan_purchase (id, at, subject_id, plan_id, plan_name, amount_rial,
                                    duration_days, quotas, intent_id)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&at)
    .bind(subject_id)
    .bind(&plan.id)
    .bind(&plan.name)
    .bind(plan.price_rial)
    .bind(plan.duration_days)
    .bind(plan.quotas.to_db())
    .bind(&intent_id)
    .execute(&mut *tx)
    .await
    .map_err(db)?;
    eventlog::append(
        &mut tx,
        ctx,
        None,
        NewEvent {
            entity_type: "plan_purchase",
            entity_id: &id,
            event: "plan_purchase.created",
            before: None,
            after: Some(json!({
                "plan_id": plan.id,
                "amount_rial": plan.price_rial,
                "intent_id": intent_id,
            })),
            changed: None,
        },
    )
    .await?;
    tx.commit().await.map_err(db)?;
    let start = payments
        .start(ctx, &intent_id, plan.price_rial, &reference)
        .await?;
    Ok(CheckoutStart {
        purchase_id: id,
        redirect_url: start.redirect_url,
    })
}

#[derive(sqlx::FromRow)]
struct Unpaid {
    id: String,
    subject_id: String,
    plan_id: String,
    amount_rial: i64,
    duration_days: i64,
    quotas: String,
    paid_at: Option<String>,
}

/// The plans a site sells, as what [`Payments`] grants a purchase with.
pub struct PlanGrants;

#[async_trait]
impl PurchaseSink for PlanGrants {
    async fn grant_tx(
        &self,
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        intent_id: &str,
        verified: &Verified,
    ) -> anyhow::Result<()> {
        grant_tx(tx, ctx, intent_id, verified).await
    }

    async fn page(&self, pool: &SqlitePool, intent_id: &str) -> anyhow::Result<Option<String>> {
        let bought = purchase_for_intent(pool, intent_id).await?;
        Ok(bought.map(|p| format!("/plans/receipt/{p}")))
    }
}

/// Grants the purchase paid by intent `intent_id`, inside the transaction
/// that marks the intent verified (begun `BEGIN IMMEDIATE`): receipt
/// number, paid time, the entitlement and two events. Idempotent: a
/// purchase already paid grants nothing more.
///
/// Why here: it runs inside the kernel's transaction that marks the payment
/// verified.
pub async fn grant_tx(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    intent_id: &str,
    verified: &Verified,
) -> anyhow::Result<()> {
    let row: Option<Unpaid> = sqlx::query_as(
        "SELECT id, subject_id, plan_id, amount_rial, duration_days, quotas, paid_at
         FROM plan_purchase WHERE intent_id = ?",
    )
    .bind(intent_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(Unpaid {
        id,
        subject_id,
        plan_id,
        amount_rial,
        duration_days,
        quotas,
        paid_at,
    }) = row
    else {
        anyhow::bail!("no purchase for payment intent {intent_id}");
    };
    if paid_at.is_some() {
        return Ok(());
    }
    let now = ctx.clock.now();
    let now_db = to_db(now);
    // Buying a plan still held extends it: start where the latest one ends.
    let latest: Option<String> = sqlx::query_scalar(
        "SELECT MAX(expires_at) FROM entitlement
         WHERE subject_id = ? AND plan_id = ? AND revoked_at IS NULL AND expires_at > ?",
    )
    .bind(&subject_id)
    .bind(&plan_id)
    .bind(&now_db)
    .fetch_one(&mut *tx)
    .await?;
    let starts = match latest.as_deref().map(DateTime::parse_from_rfc3339) {
        Some(Ok(t)) => t.with_timezone(&Utc).max(now),
        _ => now,
    };
    let expires = starts + chrono::Duration::days(duration_days);
    let receipt_no: i64 =
        sqlx::query_scalar("SELECT COALESCE(MAX(receipt_no), 0) + 1 FROM plan_purchase")
            .fetch_one(&mut *tx)
            .await?;
    sqlx::query(
        "UPDATE plan_purchase SET paid_at = ?, ref_number = ?, receipt_no = ?
         WHERE id = ? AND paid_at IS NULL",
    )
    .bind(&now_db)
    .bind(&verified.ref_number)
    .bind(receipt_no)
    .bind(&id)
    .execute(&mut *tx)
    .await?;
    let ent_id = ctx.ids.new_id();
    sqlx::query(
        "INSERT INTO entitlement (id, subject_id, plan_id, purchase_id, quotas, starts_at,
                                  expires_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&ent_id)
    .bind(&subject_id)
    .bind(&plan_id)
    .bind(&id)
    .bind(&quotas)
    .bind(to_db(starts))
    .bind(to_db(expires))
    .execute(&mut *tx)
    .await?;
    // The Moodian adapter's trigger: amount and receipt number, no subject.
    eventlog::append(
        tx,
        ctx,
        None,
        NewEvent {
            entity_type: "plan_purchase",
            entity_id: &id,
            event: "plan_purchase.paid",
            before: None,
            after: Some(json!({
                "receipt_no": receipt_no,
                "amount_rial": amount_rial,
                "plan_id": plan_id,
            })),
            changed: Some(vec!["paid_at".into(), "receipt_no".into()]),
        },
    )
    .await?;
    eventlog::append(
        tx,
        ctx,
        None,
        NewEvent {
            entity_type: "entitlement",
            entity_id: &ent_id,
            event: "entitlement.granted",
            before: None,
            after: Some(json!({
                "plan_id": plan_id,
                "purchase_id": id,
                "starts_at": to_db(starts),
                "expires_at": to_db(expires),
            })),
            changed: None,
        },
    )
    .await?;
    Ok(())
}

/// `plans.refund`: records a refund the owner made outside the engine and
/// revokes the purchase's entitlement. Once per purchase; never by an agent.
pub struct RefundPurchase {
    pool: SqlitePool,
}

impl RefundPurchase {
    pub fn new(pool: SqlitePool) -> RefundPurchase {
        RefundPurchase { pool }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RefundInput {
    pub purchase_id: String,
    /// Whole rials returned; at most what was paid.
    pub amount_rial: i64,
    /// How the money went back (e.g. the gateway's refund number).
    #[serde(default)]
    pub note: String,
}

#[async_trait]
impl Command for RefundPurchase {
    const NAME: &'static str = "plans.refund";
    const DESCRIPTION: &'static str =
        "Record a refund made by hand for a paid purchase and revoke what it granted.";
    const PERMISSION: &'static str = "plans:refund";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = RefundInput;
    type Output = Purchase;

    /// Why here: the refund and the end of what it granted are one transaction,
    /// on the plans' own tables.
    async fn execute(&self, ctx: &Ctx, input: RefundInput) -> Result<Purchase, CommandError> {
        if input.note.chars().count() > 300 {
            let mut e = FieldErrors::default();
            e.insert(
                "/note".into(),
                "maxLength".into(),
                "at most 300 characters".into(),
            );
            return Err(CommandError::Invalid(e));
        }
        let now = to_db(ctx.clock.now());
        let mut tx = begin_write_in(&self.pool).await.map_err(db)?;
        let row: Option<(i64, Option<String>, Option<String>)> = sqlx::query_as(
            "SELECT amount_rial, paid_at, refunded_at FROM plan_purchase WHERE id = ?",
        )
        .bind(&input.purchase_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db)?;
        let (paid, paid_at, refunded_at) = row.ok_or(CommandError::EntityNotFound)?;
        let refuse =
            |code: &str, msg: &str| Err(CommandError::Invalid(FieldErrors::root(code, msg.into())));
        if paid_at.is_none() {
            return refuse("not_paid", "only a paid purchase can be refunded");
        }
        if refunded_at.is_some() {
            return refuse("refunded", "this purchase was already refunded");
        }
        if input.amount_rial <= 0 || input.amount_rial > paid {
            let mut e = FieldErrors::default();
            e.insert(
                "/amount_rial".into(),
                "maximum".into(),
                format!("1 to {paid} rial"),
            );
            return Err(CommandError::Invalid(e));
        }
        let note = input.note.trim();
        sqlx::query(
            "UPDATE plan_purchase SET refund_rial = ?, refunded_at = ?, refund_note = ?,
                 refunded_by = ?
             WHERE id = ? AND refunded_at IS NULL",
        )
        .bind(input.amount_rial)
        .bind(&now)
        .bind((!note.is_empty()).then_some(note))
        .bind(&ctx.actor.sub)
        .bind(&input.purchase_id)
        .execute(&mut *tx)
        .await
        .map_err(db)?;
        sqlx::query(
            "UPDATE entitlement SET revoked_at = ? WHERE purchase_id = ? AND revoked_at IS NULL",
        )
        .bind(&now)
        .bind(&input.purchase_id)
        .execute(&mut *tx)
        .await
        .map_err(db)?;
        eventlog::append(
            &mut tx,
            ctx,
            Some(Self::NAME),
            NewEvent {
                entity_type: "plan_purchase",
                entity_id: &input.purchase_id,
                event: "plan_purchase.refunded",
                before: None,
                after: Some(json!({ "refund_rial": input.amount_rial, "revoked": true })),
                changed: Some(vec!["refund_rial".into(), "refunded_at".into()]),
            },
        )
        .await?;
        tx.commit().await.map_err(db)?;
        purchase(&self.pool, &input.purchase_id)
            .await?
            .ok_or(CommandError::EntityNotFound)
    }
}
