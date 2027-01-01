//! The reads.

use crate::{Entitlement, Entitlements, Plan, Purchase, PurchaseStatus, Quotas};
use chrono::{DateTime, Utc};
use karb_core::clock::to_db;
use sqlx::SqlitePool;

#[derive(sqlx::FromRow)]
pub(super) struct PlanRow {
    id: String,
    slug: String,
    name: String,
    description: String,
    price_rial: i64,
    duration_days: i64,
    quotas: String,
    active: i64,
    position: i64,
    pub(super) version: i64,
    created_at: String,
    updated_at: String,
}

impl From<PlanRow> for Plan {
    fn from(r: PlanRow) -> Plan {
        Plan {
            id: r.id,
            slug: r.slug,
            name: r.name,
            description: r.description,
            price_rial: r.price_rial,
            duration_days: r.duration_days,
            quotas: Quotas::parse(&r.quotas),
            active: r.active == 1,
            position: r.position,
            version: r.version,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

pub(super) const PLAN_COLUMNS: &str = "id, slug, name, description, price_rial, duration_days, quotas, \
                            active, position, version, created_at, updated_at";

/// The catalogue in display order; archived plans only when asked.
pub async fn list_plans(pool: &SqlitePool, include_archived: bool) -> anyhow::Result<Vec<Plan>> {
    let rows: Vec<PlanRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {PLAN_COLUMNS} FROM plan WHERE active = 1 OR ? ORDER BY position, created_at, id"
    )))
    .bind(include_archived)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Plan::from).collect())
}

/// An active plan by its slug (what the public page sells).
pub async fn active_plan(pool: &SqlitePool, slug: &str) -> anyhow::Result<Option<Plan>> {
    let row: Option<PlanRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {PLAN_COLUMNS} FROM plan WHERE slug = ? AND active = 1"
    )))
    .bind(slug)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Plan::from))
}

#[derive(sqlx::FromRow)]
struct PurchaseRow {
    id: String,
    at: String,
    subject_id: String,
    plan_id: String,
    plan_name: String,
    amount_rial: i64,
    duration_days: i64,
    quotas: String,
    intent_state: String,
    receipt_no: Option<i64>,
    paid_at: Option<String>,
    ref_number: Option<String>,
    refund_rial: Option<i64>,
    refunded_at: Option<String>,
    refund_note: Option<String>,
    einvoice_ref: Option<String>,
    starts_at: Option<String>,
    expires_at: Option<String>,
}

impl From<PurchaseRow> for Purchase {
    fn from(r: PurchaseRow) -> Purchase {
        let status = if r.refunded_at.is_some() {
            PurchaseStatus::Refunded
        } else if r.paid_at.is_some() {
            PurchaseStatus::Paid
        } else {
            match r.intent_state.as_str() {
                "failed" => PurchaseStatus::Failed,
                "expired" => PurchaseStatus::Expired,
                _ => PurchaseStatus::Pending,
            }
        };
        Purchase {
            id: r.id,
            at: r.at,
            subject_id: r.subject_id,
            plan_id: r.plan_id,
            plan_name: r.plan_name,
            amount_rial: r.amount_rial,
            duration_days: r.duration_days,
            quotas: Quotas::parse(&r.quotas),
            status,
            receipt_no: r.receipt_no,
            paid_at: r.paid_at,
            ref_number: r.ref_number,
            refund_rial: r.refund_rial,
            refunded_at: r.refunded_at,
            refund_note: r.refund_note,
            einvoice_ref: r.einvoice_ref,
            starts_at: r.starts_at,
            expires_at: r.expires_at,
        }
    }
}

const PURCHASE_SELECT: &str = "SELECT p.id, p.at, p.subject_id, p.plan_id, p.plan_name, \
     p.amount_rial, p.duration_days, p.quotas, i.state AS intent_state, p.receipt_no, \
     p.paid_at, p.ref_number, p.refund_rial, p.refunded_at, p.refund_note, p.einvoice_ref, \
     e.starts_at, e.expires_at \
     FROM plan_purchase p JOIN payment_intent i ON i.id = p.intent_id \
     LEFT JOIN entitlement e ON e.purchase_id = p.id";

pub async fn purchase(pool: &SqlitePool, id: &str) -> anyhow::Result<Option<Purchase>> {
    let row: Option<PurchaseRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{PURCHASE_SELECT} WHERE p.id = ?"
    )))
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Purchase::from))
}

/// The purchase a payment intent pays for, if it is a purchase intent.
pub async fn purchase_for_intent(
    pool: &SqlitePool,
    intent_id: &str,
) -> anyhow::Result<Option<String>> {
    Ok(
        sqlx::query_scalar("SELECT id FROM plan_purchase WHERE intent_id = ?")
            .bind(intent_id)
            .fetch_optional(pool)
            .await?,
    )
}

/// Purchases newest first, `limit` at most, before the cursor `(at, id)`.
/// `paid_only` leaves out pending, failed and expired checkouts.
pub async fn purchases(
    pool: &SqlitePool,
    before: Option<(&str, &str)>,
    paid_only: bool,
    limit: i64,
) -> anyhow::Result<Vec<Purchase>> {
    let (at, id) = before.unwrap_or(("9999", ""));
    let rows: Vec<PurchaseRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{PURCHASE_SELECT} WHERE (p.at < ? OR (p.at = ? AND p.id < ?))
         AND (p.paid_at IS NOT NULL OR NOT ?)
         ORDER BY p.at DESC, p.id DESC LIMIT ?"
    )))
    .bind(at)
    .bind(at)
    .bind(id)
    .bind(paid_only)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Purchase::from).collect())
}

/// A subject's purchases, newest first (their receipts).
pub async fn purchases_for(pool: &SqlitePool, subject_id: &str) -> anyhow::Result<Vec<Purchase>> {
    let rows: Vec<PurchaseRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{PURCHASE_SELECT} WHERE p.subject_id = ? ORDER BY p.at DESC, p.id DESC LIMIT 200"
    )))
    .bind(subject_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Purchase::from).collect())
}

/// Paid purchases not yet filed as e-invoices, oldest first: the queue a
/// national e-invoice (Moodian) adapter will read. A purchase refunded
/// before it was filed is left out (nothing was finally sold); one refunded
/// after filing needs a corrective invoice, which is the adapter's job.
pub async fn einvoice_pending(pool: &SqlitePool, limit: i64) -> anyhow::Result<Vec<Purchase>> {
    let rows: Vec<PurchaseRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{PURCHASE_SELECT} WHERE p.paid_at IS NOT NULL AND p.einvoice_ref IS NULL
         AND p.refunded_at IS NULL ORDER BY p.receipt_no LIMIT ?"
    )))
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Purchase::from).collect())
}

/// The entitlement query other capabilities call: what `subject_id` holds
/// at `now` (started, not expired, not revoked), soonest expiry first.
pub async fn entitlements_for(
    pool: &SqlitePool,
    subject_id: &str,
    now: DateTime<Utc>,
) -> anyhow::Result<Entitlements> {
    let now = to_db(now);
    let rows: Vec<(String, String, String, String, String, String)> = sqlx::query_as(
        "SELECT id, plan_id, purchase_id, quotas, starts_at, expires_at FROM entitlement
         WHERE subject_id = ? AND revoked_at IS NULL AND starts_at <= ? AND expires_at > ?
         ORDER BY expires_at, id",
    )
    .bind(subject_id)
    .bind(&now)
    .bind(&now)
    .fetch_all(pool)
    .await?;
    Ok(Entitlements {
        items: rows
            .into_iter()
            .map(
                |(id, plan_id, purchase_id, quotas, starts_at, expires_at)| Entitlement {
                    id,
                    plan_id,
                    purchase_id,
                    quotas: Quotas::parse(&quotas),
                    starts_at,
                    expires_at,
                },
            )
            .collect(),
    })
}
