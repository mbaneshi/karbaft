//! Plans a site sells to its own end users (#92): the catalogue, checkout
//! through a payment intent, the entitlement a verified payment grants,
//! receipts, refunds recorded by hand, and the query other capabilities
//! call ([`entitlements_for`]).
//!
//! **Subjects.** An end user is an opaque `subject_id` (issued by end-user
//! sign-in, #91). Nothing here owns a user table or a foreign key to one.
//!
//! **One transaction.** Checkout writes the purchase, its payment intent
//! and their events together. When the gateway confirms the payment,
//! [`karb_core::payment::Payments`] marks the intent verified and calls
//! [`grant_tx`] in the same transaction: the purchase gets its receipt
//! number and the subject its entitlement, or nothing happens. Replayed
//! callbacks and double verifies grant once: the intent leaves its open
//! state at most once, and the grant is idempotent on the purchase.
//!
//! **Expiry** needs no background job: an entitlement is active while
//! `starts_at <= now < expires_at` and it is not revoked. Buying a plan the
//! subject still holds extends it: the new entitlement starts when the
//! latest one of that plan ends.
//!
//! **Refunds** move money outside the engine (the gateway's panel or a card
//! transfer); the owner records them here, which revokes the entitlement.
//!
//! **E-invoice (Moodian).** Every paid purchase logs `plan_purchase.paid`
//! with its receipt number and amount, and keeps `einvoice_ref` empty until
//! a national e-invoice adapter files it: [`einvoice_pending`] is the queue
//! that adapter will read. No adapter exists yet.
//!
//! **Money** is integer rials (K11); prices are whole toman (a multiple of
//! 10 rials) and shown as toman.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use karb_core::capability::Verified;
use karb_core::command::{Autonomy, Command, CommandError, FieldErrors};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_core::payment::{NewIntent, Payments, PurchaseSink, Purpose};
use karb_core::{clock::to_db, sdk::Read};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{SqliteConnection, SqlitePool};
use std::collections::BTreeMap;

/// The cheapest plan: 1,000 toman.
pub const MIN_PRICE_RIAL: i64 = karb_core::payment::MIN_TOPUP_RIAL;
/// The dearest plan: one gateway payment's usual ceiling.
pub const MAX_PRICE_RIAL: i64 = karb_core::payment::MAX_TOPUP_RIAL;
/// The longest plan: about ten years.
pub const MAX_DURATION_DAYS: i64 = 3660;
/// At most this many quota keys per plan.
pub const MAX_QUOTAS: usize = 16;

/// Well-known quota keys. Any snake_case key is allowed; these are the ones
/// the engine's own capabilities read.
pub mod quota {
    /// Total bytes a subject may keep in file storage (#90).
    pub const STORAGE_BYTES: &str = "storage_bytes";
    /// The largest single file, in bytes (#90).
    pub const MAX_FILE_BYTES: &str = "max_file_bytes";
    /// Share links a subject may keep open at once (#90).
    pub const SHARE_LINKS: &str = "share_links";
}

/// A plan's limits: snake_case keys to non-negative integers (bytes,
/// counts). A key that is absent means the plan grants nothing of it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct Quotas(pub BTreeMap<String, i64>);

impl Quotas {
    pub fn get(&self, key: &str) -> Option<i64> {
        self.0.get(key).copied()
    }

    fn validate(&self, e: &mut FieldErrors) {
        if self.0.len() > MAX_QUOTAS {
            e.insert(
                "/quotas".into(),
                "maxProperties".into(),
                format!("at most {MAX_QUOTAS} quotas"),
            );
        }
        for (k, v) in &self.0 {
            if !key_ok(k) {
                e.insert(
                    format!("/quotas/{k}"),
                    "pattern".into(),
                    "a quota name is snake_case, at most 40 characters".into(),
                );
            } else if *v < 0 {
                e.insert(
                    format!("/quotas/{k}"),
                    "minimum".into(),
                    "a quota is 0 or more".into(),
                );
            }
        }
    }

    fn parse(s: &str) -> Quotas {
        serde_json::from_str(s).unwrap_or_default()
    }

    fn to_db(&self) -> String {
        serde_json::to_string(self).expect("quotas serialize")
    }
}

fn key_ok(k: &str) -> bool {
    let b = k.as_bytes();
    !b.is_empty()
        && b.len() <= 40
        && b[0].is_ascii_lowercase()
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_')
}

fn slug_ok(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b.len() <= 40
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Plan {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub price_rial: i64,
    pub duration_days: i64,
    pub quotas: Quotas,
    pub active: bool,
    pub position: i64,
    pub version: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(sqlx::FromRow)]
struct PlanRow {
    id: String,
    slug: String,
    name: String,
    description: String,
    price_rial: i64,
    duration_days: i64,
    quotas: String,
    active: i64,
    position: i64,
    version: i64,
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

const PLAN_COLUMNS: &str = "id, slug, name, description, price_rial, duration_days, quotas, \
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

/// A purchase's state, derived from its payment and refund.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PurchaseStatus {
    /// Waiting for the payer or the gateway.
    Pending,
    Paid,
    /// The payment failed, was cancelled, or did not match.
    Failed,
    /// Nobody paid in time.
    Expired,
    Refunded,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Purchase {
    pub id: String,
    pub at: String,
    pub subject_id: String,
    pub plan_id: String,
    pub plan_name: String,
    pub amount_rial: i64,
    pub duration_days: i64,
    pub quotas: Quotas,
    pub status: PurchaseStatus,
    pub receipt_no: Option<i64>,
    pub paid_at: Option<String>,
    pub ref_number: Option<String>,
    pub refund_rial: Option<i64>,
    pub refunded_at: Option<String>,
    pub refund_note: Option<String>,
    pub einvoice_ref: Option<String>,
    /// The entitlement's window, once paid.
    pub starts_at: Option<String>,
    pub expires_at: Option<String>,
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

/// One active entitlement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entitlement {
    pub id: String,
    pub plan_id: String,
    pub purchase_id: String,
    pub quotas: Quotas,
    pub starts_at: String,
    pub expires_at: String,
}

/// What a subject holds right now.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Entitlements {
    pub items: Vec<Entitlement>,
}

impl Entitlements {
    /// The largest grant of `key` among the active entitlements (plans are
    /// tiers, not top-ups: two plans give the bigger limit, not the sum).
    /// `None` when no active entitlement grants it.
    pub fn quota(&self, key: &str) -> Option<i64> {
        self.items.iter().filter_map(|e| e.quotas.get(key)).max()
    }

    /// Whether any active entitlement comes from `plan_id`.
    pub fn has_plan(&self, plan_id: &str) -> bool {
        self.items.iter().any(|e| e.plan_id == plan_id)
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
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

fn db(e: sqlx::Error) -> CommandError {
    CommandError::Other(e.into())
}

/// What checkout gives the payer's browser.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CheckoutStart {
    pub purchase_id: String,
    pub redirect_url: String,
}

/// An end user starts buying the active plan `slug`: the purchase, its
/// payment intent and their events commit together, then the gateway is
/// asked for a payment. `ctx`'s actor is the public caller (a visitor);
/// the subject is never written to the event log.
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
    let mut tx = karb_core::db::begin_write_in(pool).await.map_err(db)?;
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

// ------------------------------------------------------------- commands

/// `plans.save`: create a plan (no `id`) or edit one (`id` and `version`).
/// Edits never change what was already bought. Agents may not run it:
/// prices are money.
pub struct SavePlan {
    pool: SqlitePool,
}

impl SavePlan {
    pub fn new(pool: SqlitePool) -> SavePlan {
        SavePlan { pool }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SavePlanInput {
    /// Absent to create a plan.
    #[serde(default)]
    pub id: Option<String>,
    /// The version read, when editing.
    #[serde(default)]
    pub version: Option<i64>,
    /// URL name: lowercase latin letters, digits and dashes.
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// Whole rials, a multiple of 10 (whole toman).
    pub price_rial: i64,
    pub duration_days: i64,
    #[serde(default)]
    pub quotas: Quotas,
    /// False archives the plan: it is no longer sold.
    #[serde(default = "yes")]
    pub active: bool,
    #[serde(default)]
    pub position: i64,
}

fn yes() -> bool {
    true
}

impl SavePlanInput {
    fn validate(&self) -> Result<(), CommandError> {
        let mut e = FieldErrors::default();
        if !slug_ok(&self.slug) {
            e.insert(
                "/slug".into(),
                "pattern".into(),
                "lowercase latin letters, digits and dashes, at most 40".into(),
            );
        }
        let name = self.name.trim().chars().count();
        if name == 0 || name > 80 {
            e.insert(
                "/name".into(),
                "maxLength".into(),
                "1 to 80 characters".into(),
            );
        }
        if self.description.chars().count() > 500 {
            e.insert(
                "/description".into(),
                "maxLength".into(),
                "at most 500 characters".into(),
            );
        }
        if self.price_rial < MIN_PRICE_RIAL {
            e.insert(
                "/price_rial".into(),
                "minimum".into(),
                format!("at least {MIN_PRICE_RIAL} rial"),
            );
        } else if self.price_rial > MAX_PRICE_RIAL {
            e.insert(
                "/price_rial".into(),
                "maximum".into(),
                format!("at most {MAX_PRICE_RIAL} rial"),
            );
        } else if self.price_rial % 10 != 0 {
            e.insert(
                "/price_rial".into(),
                "multipleOf".into(),
                "whole toman (a multiple of 10 rial)".into(),
            );
        }
        if !(1..=MAX_DURATION_DAYS).contains(&self.duration_days) {
            e.insert(
                "/duration_days".into(),
                "maximum".into(),
                format!("1 to {MAX_DURATION_DAYS} days"),
            );
        }
        self.quotas.validate(&mut e);
        if e.messages.is_empty() {
            Ok(())
        } else {
            Err(CommandError::Invalid(e))
        }
    }
}

fn plan_payload(p: &SavePlanInput) -> serde_json::Value {
    json!({
        "slug": p.slug,
        "name": p.name.trim(),
        "price_rial": p.price_rial,
        "duration_days": p.duration_days,
        "quotas": p.quotas,
        "active": p.active,
        "position": p.position,
    })
}

#[async_trait]
impl Command for SavePlan {
    const NAME: &'static str = "plans.save";
    const DESCRIPTION: &'static str =
        "Create or edit a plan end users can buy (price, duration, quotas).";
    const PERMISSION: &'static str = "plans:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SavePlanInput;
    type Output = Plan;

    async fn execute(&self, ctx: &Ctx, input: SavePlanInput) -> Result<Plan, CommandError> {
        input.validate()?;
        let now = to_db(ctx.clock.now());
        let mut tx = karb_core::db::begin_write_in(&self.pool)
            .await
            .map_err(db)?;
        let taken: Option<String> =
            sqlx::query_scalar("SELECT id FROM plan WHERE slug = ? AND id IS NOT ?")
                .bind(&input.slug)
                .bind(&input.id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(db)?;
        if taken.is_some() {
            let mut e = FieldErrors::default();
            e.insert(
                "/slug".into(),
                "taken".into(),
                "another plan has this slug".into(),
            );
            return Err(CommandError::Invalid(e));
        }
        let quotas = input.quotas.to_db();
        let (id, event, before) = match &input.id {
            None => {
                let id = ctx.ids.new_id();
                sqlx::query(
                    "INSERT INTO plan (id, slug, name, description, price_rial, duration_days,
                                       quotas, active, position, version, created_at, updated_at)
                     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 1, ?, ?)",
                )
                .bind(&id)
                .bind(&input.slug)
                .bind(input.name.trim())
                .bind(input.description.trim())
                .bind(input.price_rial)
                .bind(input.duration_days)
                .bind(&quotas)
                .bind(input.active)
                .bind(input.position)
                .bind(&now)
                .bind(&now)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
                (id, "plan.created", None)
            }
            Some(id) => {
                let current: Option<PlanRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
                    "SELECT {PLAN_COLUMNS} FROM plan WHERE id = ?"
                )))
                .bind(id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(db)?;
                let current = current.ok_or(CommandError::EntityNotFound)?;
                if input.version != Some(current.version) {
                    return Err(CommandError::EntityConflict {
                        current: current.version,
                    });
                }
                sqlx::query(
                    "UPDATE plan SET slug = ?, name = ?, description = ?, price_rial = ?,
                         duration_days = ?, quotas = ?, active = ?, position = ?,
                         version = version + 1, updated_at = ?
                     WHERE id = ? AND version = ?",
                )
                .bind(&input.slug)
                .bind(input.name.trim())
                .bind(input.description.trim())
                .bind(input.price_rial)
                .bind(input.duration_days)
                .bind(&quotas)
                .bind(input.active)
                .bind(input.position)
                .bind(&now)
                .bind(id)
                .bind(current.version)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
                let before = Plan::from(current);
                (
                    id.clone(),
                    "plan.updated",
                    Some(json!({
                        "slug": before.slug,
                        "name": before.name,
                        "price_rial": before.price_rial,
                        "duration_days": before.duration_days,
                        "quotas": before.quotas,
                        "active": before.active,
                        "position": before.position,
                    })),
                )
            }
        };
        let after = plan_payload(&input);
        let changed = before.as_ref().map(|b| {
            after
                .as_object()
                .expect("object")
                .iter()
                .filter(|(k, v)| b.get(k.as_str()) != Some(v))
                .map(|(k, _)| k.clone())
                .collect()
        });
        eventlog::append(
            &mut tx,
            ctx,
            Some(Self::NAME),
            NewEvent {
                entity_type: "plan",
                entity_id: &id,
                event,
                before,
                after: Some(after),
                changed,
            },
        )
        .await?;
        let saved: PlanRow = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT {PLAN_COLUMNS} FROM plan WHERE id = ?"
        )))
        .bind(&id)
        .fetch_one(&mut *tx)
        .await
        .map_err(db)?;
        tx.commit().await.map_err(db)?;
        Ok(saved.into())
    }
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
        let mut tx = karb_core::db::begin_write_in(&self.pool)
            .await
            .map_err(db)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quota_keys_and_slugs() {
        assert!(key_ok("storage_bytes"));
        assert!(!key_ok("Storage"));
        assert!(!key_ok("1x"));
        assert!(!key_ok(""));
        assert!(slug_ok("pro-1"));
        assert!(!slug_ok("-pro"));
        assert!(!slug_ok("پرو"));
    }

    #[test]
    fn quota_takes_the_largest_grant() {
        let q = |v: i64| Quotas([(quota::STORAGE_BYTES.to_owned(), v)].into());
        let e = |id: &str, v| Entitlement {
            id: id.into(),
            plan_id: id.into(),
            purchase_id: id.into(),
            quotas: q(v),
            starts_at: String::new(),
            expires_at: String::new(),
        };
        let set = Entitlements {
            items: vec![e("a", 10), e("b", 30)],
        };
        assert_eq!(set.quota(quota::STORAGE_BYTES), Some(30));
        assert_eq!(set.quota(quota::SHARE_LINKS), None);
        assert!(set.has_plan("a"));
        assert_eq!(Entitlements::default().quota(quota::STORAGE_BYTES), None);
    }

    #[test]
    fn quotas_serialize_as_a_plain_object() {
        let q = Quotas([("storage_bytes".to_owned(), 5)].into());
        assert_eq!(serde_json::to_string(&q).unwrap(), r#"{"storage_bytes":5}"#);
    }
}
