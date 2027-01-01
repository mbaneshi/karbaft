//! C1: the site's prepaid wallet and metering ledger (issue #59).
//!
//! Every paid capability charges through four calls: [`hold`] an estimate
//! before the work, then [`capture`] the actual cost or [`release`] the hold.
//! [`topup`] adds credit (a verified payment or the CLI operator only).
//!
//! Each call follows the command spine: a policy check on the actor, then
//! one `BEGIN IMMEDIATE` transaction that writes the wallet, the
//! append-only `ledger_entry` and one event-log row (amounts only, never a
//! reference or personal data). The write lock taken by `BEGIN IMMEDIATE`
//! is what makes concurrent holds unable to overspend.
//!
//! The functions are deliberately not registered in the HTTP command
//! registry: `POST /v1/commands/wallet.topup` would let a site owner mint
//! their own credit.
//!
//! **Free mode:** while the site has no wallet row (none was ever topped
//! up), holds reserve nothing, captures charge 0 and nothing is blocked;
//! usage is still recorded (unit and quantity) in the ledger.
//!
//! Money is integer rials (K11).

use crate::ai_usage::AiUsage;
use crate::auth::ActorKind;
use crate::clock::{Clock, to_db};
use crate::command::{Autonomy, Command, CommandError};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::jobs::{self, Lane, Once};
use crate::policy::{Decision, Policy, RolePolicy};
use anyhow::anyhow;
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{SqliteConnection, SqlitePool};
use std::sync::Arc;

/// An open hold lives this long; then its run-once job releases it.
pub const HOLD_MINUTES: i64 = 15;

/// The command a hold's run-once job runs at its expiry.
pub const EXPIRE_COMMAND: &str = "wallet.hold.expire";
/// The permission that job holds.
const EXPIRE_PERMS: &[&str] = &["wallet:system"];
/// Run-once jobs of the wallet are the kernel's own.
const JOB_MODULE: &str = "kernel";

/// The run-once job key of hold `id`. By row id: a hold's `ref` is free text.
fn job_key(id: i64) -> String {
    format!("hold:{id}")
}

/// Schedules hold `id`'s expiry job on the caller's transaction.
async fn schedule_expiry(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    id: i64,
    at: chrono::DateTime<chrono::Utc>,
) -> anyhow::Result<()> {
    jobs::at(
        tx,
        ctx,
        JOB_MODULE,
        Once {
            key: &job_key(id),
            command: EXPIRE_COMMAND,
            input: &json!({ "id": id }),
            perms: EXPIRE_PERMS,
            at,
            lane: Lane::Default,
            attempts: 5,
        },
    )
    .await?;
    Ok(())
}

/// The largest single top-up or hold, so sums stay far from `i64::MAX`.
pub const MAX_AMOUNT_RIAL: i64 = 1_000_000_000_000_000;

/// The permission a human needs for [`topup`].
pub const TOPUP_PERMISSION: &str = "wallet:topup";

/// The permission a human needs for [`set_prices`].
pub const PRICES_PERMISSION: &str = "wallet:prices";

/// The capability name AI usage is charged under.
pub const AI_CAPABILITY: &str = "ai";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoldId(pub i64);

#[derive(Debug, thiserror::Error)]
pub enum WalletError {
    /// `balance − held < needed`. Problem code `wallet.insufficient_funds`.
    #[error("insufficient funds: needed {needed_rial} rial, available {available_rial} rial")]
    InsufficientFunds {
        needed_rial: i64,
        available_rial: i64,
    },
    /// Anything else; a policy refusal is an [`Forbidden`] inside (see
    /// [`WalletError::is_forbidden`]).
    #[error(transparent)]
    Other(anyhow::Error),
}

impl WalletError {
    /// True when the actor was refused by policy.
    pub fn is_forbidden(&self) -> bool {
        matches!(self, WalletError::Other(e) if e.downcast_ref::<Forbidden>().is_some())
    }
}

impl From<sqlx::Error> for WalletError {
    fn from(e: sqlx::Error) -> Self {
        WalletError::Other(e.into())
    }
}

impl From<anyhow::Error> for WalletError {
    fn from(e: anyhow::Error) -> Self {
        WalletError::Other(e)
    }
}

/// A policy refusal, carried inside [`WalletError::Other`].
#[derive(Debug, thiserror::Error)]
#[error("forbidden: {reason}")]
pub struct Forbidden {
    pub reason: String,
}

/// What a wallet call needs: the database and who acts, when and why.
#[derive(Clone, Copy)]
pub struct WalletCtx<'a> {
    pub pool: &'a SqlitePool,
    pub ctx: &'a Ctx,
}

impl<'a> WalletCtx<'a> {
    pub fn new(pool: &'a SqlitePool, ctx: &'a Ctx) -> WalletCtx<'a> {
        WalletCtx { pool, ctx }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Op {
    Hold,
    Capture,
    Release,
    Topup,
    SetPrices,
}

/// The wallet's policy. Visitors may do nothing. Top-ups are for the
/// System actor or a Human holding `wallet:topup`; an agent may never top
/// up or adjust. Hold, capture and release meter work any other actor runs.
fn authorize(ctx: &Ctx, op: Op) -> Result<(), WalletError> {
    let deny = |reason: &str| {
        Err(WalletError::Other(anyhow::Error::new(Forbidden {
            reason: reason.to_owned(),
        })))
    };
    match (ctx.actor.kind, op) {
        (ActorKind::Visitor, _) => deny("visitors may not use the wallet"),
        (ActorKind::Agent, Op::Topup) => deny("agents may not top up the wallet"),
        (ActorKind::Agent, Op::SetPrices) => deny("agents may not set prices"),
        (ActorKind::System, Op::Topup | Op::SetPrices) => Ok(()),
        (ActorKind::Human, Op::Topup | Op::SetPrices) => {
            let perm = if op == Op::Topup {
                TOPUP_PERMISSION
            } else {
                PRICES_PERMISSION
            };
            match RolePolicy.check(&ctx.actor, perm) {
                Decision::Allow => Ok(()),
                Decision::Deny { reason } => deny(&reason),
            }
        }
        (_, Op::Hold | Op::Capture | Op::Release) => Ok(()),
    }
}

fn amount_ok(name: &str, v: i64) -> Result<(), WalletError> {
    if (0..=MAX_AMOUNT_RIAL).contains(&v) {
        Ok(())
    } else {
        Err(anyhow!("{name} must be between 0 and {MAX_AMOUNT_RIAL} rial, got {v}").into())
    }
}

struct LedgerRow<'a> {
    kind: &'a str,
    amount_rial: i64,
    capability: Option<&'a str>,
    provider: Option<&'a str>,
    unit: Option<&'a str>,
    quantity: Option<f64>,
    reference: Option<&'a str>,
    hold_id: Option<i64>,
    note: Option<String>,
}

async fn append_ledger(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    now: &str,
    r: LedgerRow<'_>,
) -> Result<(), WalletError> {
    sqlx::query(
        "INSERT INTO ledger_entry (at, kind, amount_rial, capability, provider, unit, quantity,
                                   ref, hold_id, actor, note)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(now)
    .bind(r.kind)
    .bind(r.amount_rial)
    .bind(r.capability)
    .bind(r.provider)
    .bind(r.unit)
    .bind(r.quantity)
    .bind(r.reference)
    .bind(r.hold_id)
    .bind(&ctx.actor.sub)
    .bind(r.note)
    .execute(&mut *tx)
    .await?;
    Ok(())
}

async fn log(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    command: &str,
    entity_id: &str,
    after: serde_json::Value,
) -> Result<(), WalletError> {
    eventlog::append(
        tx,
        ctx,
        Some(command),
        NewEvent {
            entity_type: "wallet",
            entity_id,
            event: command,
            before: None,
            after: Some(after),
            changed: None,
        },
    )
    .await?;
    Ok(())
}

async fn balances(tx: &mut SqliteConnection) -> Result<Option<(i64, i64)>, WalletError> {
    Ok(
        sqlx::query_as("SELECT balance_rial, held_rial FROM wallet WHERE id = 1")
            .fetch_optional(&mut *tx)
            .await?,
    )
}

/// Reserves `est_rial` for work on `capability`. The same `reference`
/// always returns the same hold, whatever its state. Fails with
/// `InsufficientFunds` when `balance − held < est_rial`. In free mode the
/// hold reserves nothing and never fails for funds.
pub async fn hold(
    w: &WalletCtx<'_>,
    capability: &str,
    reference: &str,
    est_rial: i64,
) -> Result<HoldId, WalletError> {
    authorize(w.ctx, Op::Hold)?;
    amount_ok("est_rial", est_rial)?;
    if capability.trim().is_empty() || reference.trim().is_empty() {
        return Err(anyhow!("capability and reference must not be empty").into());
    }
    let now_t = w.ctx.clock.now();
    let now = to_db(now_t);
    let expires_t = now_t + chrono::Duration::minutes(HOLD_MINUTES);
    let expires = to_db(expires_t);
    let mut tx = crate::db::begin_write_in(w.pool).await?;
    let existing: Option<i64> = sqlx::query_scalar("SELECT id FROM wallet_hold WHERE ref = ?")
        .bind(reference)
        .fetch_optional(&mut *tx)
        .await?;
    if let Some(id) = existing {
        return Ok(HoldId(id));
    }
    let (free, amount) = match balances(&mut tx).await? {
        None => (true, 0),
        Some((balance, held)) => {
            let available = balance - held;
            if available < est_rial {
                return Err(WalletError::InsufficientFunds {
                    needed_rial: est_rial,
                    available_rial: available,
                });
            }
            sqlx::query(
                "UPDATE wallet SET held_rial = held_rial + ?, version = version + 1 WHERE id = 1",
            )
            .bind(est_rial)
            .execute(&mut *tx)
            .await?;
            (false, est_rial)
        }
    };
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO wallet_hold (at, amount_rial, capability, ref, state, expires_at, free)
         VALUES (?, ?, ?, ?, 'open', ?, ?) RETURNING id",
    )
    .bind(&now)
    .bind(amount)
    .bind(capability)
    .bind(reference)
    .bind(&expires)
    .bind(free)
    .fetch_one(&mut *tx)
    .await?;
    schedule_expiry(&mut tx, w.ctx, id, expires_t).await?;
    append_ledger(
        &mut tx,
        w.ctx,
        &now,
        LedgerRow {
            kind: "hold",
            amount_rial: amount,
            capability: Some(capability),
            provider: None,
            unit: None,
            quantity: None,
            reference: Some(reference),
            hold_id: Some(id),
            note: free.then(|| "free mode".to_owned()),
        },
    )
    .await?;
    log(
        &mut tx,
        w.ctx,
        "wallet.hold",
        &id.to_string(),
        json!({"amount_rial": amount, "capability": capability, "free": free}),
    )
    .await?;
    tx.commit().await?;
    Ok(HoldId(id))
}

struct HoldRow {
    amount: i64,
    state: String,
    free: bool,
    capability: String,
    reference: String,
}

async fn load_hold(tx: &mut SqliteConnection, id: HoldId) -> Result<HoldRow, WalletError> {
    let row: Option<(i64, String, bool, String, String)> = sqlx::query_as(
        "SELECT amount_rial, state, free, capability, ref FROM wallet_hold WHERE id = ?",
    )
    .bind(id.0)
    .fetch_optional(&mut *tx)
    .await?;
    let (amount, state, free, capability, reference) =
        row.ok_or_else(|| anyhow!("no wallet hold {}", id.0))?;
    Ok(HoldRow {
        amount,
        state,
        free,
        capability,
        reference,
    })
}

/// Settles an open hold at `actual_rial`. At most the held amount is
/// captured; any excess is charged as a separate `adjust` entry with a note,
/// only up to what is available (the balance never goes negative; the rest
/// is noted as uncollected). Capturing an already captured hold is a no-op,
/// so a retry never charges twice; a released hold cannot be captured.
pub async fn capture(
    w: &WalletCtx<'_>,
    hold: HoldId,
    actual_rial: i64,
    unit: &str,
    quantity: f64,
    provider: &str,
) -> Result<(), WalletError> {
    authorize(w.ctx, Op::Capture)?;
    amount_ok("actual_rial", actual_rial)?;
    let quantity = if quantity.is_finite() { quantity } else { 0.0 };
    let now = to_db(w.ctx.clock.now());
    let mut tx = crate::db::begin_write_in(w.pool).await?;
    let h = load_hold(&mut tx, hold).await?;
    match h.state.as_str() {
        "captured" => return Ok(()),
        "released" => return Err(anyhow!("wallet hold {} was already released", hold.0).into()),
        _ => {}
    }
    sqlx::query("UPDATE wallet_hold SET state = 'captured', settled_at = ? WHERE id = ?")
        .bind(&now)
        .bind(hold.0)
        .execute(&mut *tx)
        .await?;
    jobs::cancel_key(&mut tx, w.ctx, JOB_MODULE, &job_key(hold.0)).await?;
    let (charged, adjusted, excess) = if h.free {
        (0, 0, 0)
    } else {
        let charged = actual_rial.min(h.amount);
        sqlx::query(
            "UPDATE wallet SET balance_rial = balance_rial - ?, held_rial = held_rial - ?,
                               version = version + 1 WHERE id = 1",
        )
        .bind(charged)
        .bind(h.amount)
        .execute(&mut *tx)
        .await?;
        let excess = actual_rial - charged;
        let mut adjusted = 0;
        if excess > 0 {
            let (balance, held) = balances(&mut tx)
                .await?
                .ok_or_else(|| anyhow!("wallet vanished"))?;
            adjusted = excess.min(balance - held).max(0);
            if adjusted > 0 {
                sqlx::query(
                    "UPDATE wallet SET balance_rial = balance_rial - ?, version = version + 1
                     WHERE id = 1",
                )
                .bind(adjusted)
                .execute(&mut *tx)
                .await?;
            }
        }
        (charged, adjusted, excess)
    };
    append_ledger(
        &mut tx,
        w.ctx,
        &now,
        LedgerRow {
            kind: "capture",
            amount_rial: charged,
            capability: Some(&h.capability),
            provider: Some(provider),
            unit: Some(unit),
            quantity: Some(quantity),
            reference: Some(&h.reference),
            hold_id: Some(hold.0),
            note: h.free.then(|| "free mode".to_owned()),
        },
    )
    .await?;
    if excess > 0 {
        append_ledger(
            &mut tx,
            w.ctx,
            &now,
            LedgerRow {
                kind: "adjust",
                amount_rial: adjusted,
                capability: Some(&h.capability),
                provider: Some(provider),
                unit: None,
                quantity: None,
                reference: Some(&h.reference),
                hold_id: Some(hold.0),
                note: Some(format!(
                    "actual cost exceeded the hold by {excess} rial; charged {adjusted}, \
                     uncollected {}",
                    excess - adjusted
                )),
            },
        )
        .await?;
    }
    log(
        &mut tx,
        w.ctx,
        "wallet.capture",
        &hold.0.to_string(),
        json!({"held_rial": h.amount, "actual_rial": actual_rial, "charged_rial": charged,
               "adjusted_rial": adjusted, "capability": h.capability, "free": h.free}),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// What the wallet actually debited for `hold`: its `capture` plus any
/// `adjust` ledger rows. 0 in free mode and for a hold never captured.
pub async fn charged_for_hold(pool: &SqlitePool, hold: HoldId) -> Result<i64, WalletError> {
    Ok(sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount_rial), 0) FROM ledger_entry
         WHERE hold_id = ? AND kind IN ('capture', 'adjust')",
    )
    .bind(hold.0)
    .fetch_one(pool)
    .await?)
}

/// What was captured from `since` on.
pub async fn captured_since(
    pool: &SqlitePool,
    since: chrono::DateTime<chrono::Utc>,
) -> Result<i64, WalletError> {
    Ok(sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount_rial), 0) FROM ledger_entry
         WHERE kind = 'capture' AND at >= ?",
    )
    .bind(to_db(since))
    .fetch_one(pool)
    .await?)
}

/// Returns an open hold's amount to the available balance. Releasing a
/// hold that is already settled is a no-op.
pub async fn release(w: &WalletCtx<'_>, hold: HoldId) -> Result<(), WalletError> {
    authorize(w.ctx, Op::Release)?;
    let now = to_db(w.ctx.clock.now());
    let mut tx = crate::db::begin_write_in(w.pool).await?;
    let h = load_hold(&mut tx, hold).await?;
    if h.state != "open" {
        return Ok(());
    }
    sqlx::query("UPDATE wallet_hold SET state = 'released', settled_at = ? WHERE id = ?")
        .bind(&now)
        .bind(hold.0)
        .execute(&mut *tx)
        .await?;
    // Released by its own job, the job is running and this finds nothing.
    jobs::cancel_key(&mut tx, w.ctx, JOB_MODULE, &job_key(hold.0)).await?;
    if !h.free {
        sqlx::query(
            "UPDATE wallet SET held_rial = held_rial - ?, version = version + 1 WHERE id = 1",
        )
        .bind(h.amount)
        .execute(&mut *tx)
        .await?;
    }
    append_ledger(
        &mut tx,
        w.ctx,
        &now,
        LedgerRow {
            kind: "release",
            amount_rial: h.amount,
            capability: Some(&h.capability),
            provider: None,
            unit: None,
            quantity: None,
            reference: Some(&h.reference),
            hold_id: Some(hold.0),
            note: None,
        },
    )
    .await?;
    log(
        &mut tx,
        w.ctx,
        "wallet.release",
        &hold.0.to_string(),
        json!({"amount_rial": h.amount, "capability": h.capability}),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Adds `amount_rial` of credit, creating the wallet (leaving free mode) on
/// the first top-up. Idempotent on `reference`: the same reference with the
/// same amount is a no-op; with a different amount it is an error.
pub async fn topup(
    w: &WalletCtx<'_>,
    amount_rial: i64,
    reference: &str,
) -> Result<(), WalletError> {
    let mut tx = crate::db::begin_write_in(w.pool).await?;
    topup_tx(&mut tx, w.ctx, amount_rial, reference).await?;
    tx.commit().await?;
    Ok(())
}

/// [`topup`] inside the caller's transaction, so a verified payment and its
/// credit commit or roll back together (lane L3). Same policy, idempotency
/// and event-log row. Begin the transaction with `BEGIN IMMEDIATE`: a
/// deferred one that has only read could fail to upgrade to a write.
pub async fn topup_tx(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    amount_rial: i64,
    reference: &str,
) -> Result<(), WalletError> {
    authorize(ctx, Op::Topup)?;
    amount_ok("amount_rial", amount_rial)?;
    if amount_rial == 0 {
        return Err(anyhow!("a top-up must be more than 0 rial").into());
    }
    if reference.trim().is_empty() {
        return Err(anyhow!("a top-up needs a reference").into());
    }
    let now = to_db(ctx.clock.now());
    let seen: Option<i64> =
        sqlx::query_scalar("SELECT amount_rial FROM ledger_entry WHERE kind = 'topup' AND ref = ?")
            .bind(reference)
            .fetch_optional(&mut *tx)
            .await?;
    match seen {
        Some(a) if a == amount_rial => return Ok(()),
        Some(a) => {
            return Err(anyhow!(
                "reference already used for a top-up of {a} rial, not {amount_rial}"
            )
            .into());
        }
        None => {}
    }
    sqlx::query(
        "INSERT INTO wallet (id, balance_rial, held_rial, version, created_at)
         VALUES (1, 0, 0, 0, ?) ON CONFLICT (id) DO NOTHING",
    )
    .bind(&now)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE wallet SET balance_rial = balance_rial + ?, version = version + 1 WHERE id = 1",
    )
    .bind(amount_rial)
    .execute(&mut *tx)
    .await?;
    append_ledger(
        tx,
        ctx,
        &now,
        LedgerRow {
            kind: "topup",
            amount_rial,
            capability: None,
            provider: None,
            unit: None,
            quantity: None,
            reference: Some(reference),
            hold_id: None,
            note: None,
        },
    )
    .await?;
    log(
        tx,
        ctx,
        "wallet.topup",
        "1",
        json!({"amount_rial": amount_rial}),
    )
    .await?;
    Ok(())
}

/// Takes a fixed `amount_rial` at once, on the caller's transaction, as one
/// `capture` entry; returns its id. Unlike a metered capture it never runs
/// free: without a wallet holding the amount it fails.
pub(crate) async fn spend_tx(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    amount_rial: i64,
    capability: &str,
    unit: &str,
) -> Result<i64, WalletError> {
    authorize(ctx, Op::Capture)?;
    amount_ok("amount_rial", amount_rial)?;
    let (balance, held) = balances(tx).await?.unwrap_or((0, 0));
    let available = balance - held;
    let paid = sqlx::query(
        "UPDATE wallet SET balance_rial = balance_rial - ?1, version = version + 1
         WHERE id = 1 AND balance_rial - held_rial >= ?1",
    )
    .bind(amount_rial)
    .execute(&mut *tx)
    .await?;
    if paid.rows_affected() == 0 {
        return Err(WalletError::InsufficientFunds {
            needed_rial: amount_rial,
            available_rial: available,
        });
    }
    append_ledger(
        tx,
        ctx,
        &to_db(ctx.clock.now()),
        LedgerRow {
            kind: "capture",
            amount_rial,
            capability: Some(capability),
            provider: None,
            unit: Some(unit),
            quantity: Some(1.0),
            reference: None,
            hold_id: None,
            note: None,
        },
    )
    .await?;
    let entry: i64 = sqlx::query_scalar("SELECT last_insert_rowid()")
        .fetch_one(&mut *tx)
        .await?;
    log(
        tx,
        ctx,
        "wallet.capture",
        "1",
        json!({"charged_rial": amount_rial, "capability": capability}),
    )
    .await?;
    Ok(entry)
}

/// Releases every open hold past its expiry, as the System actor; returns
/// how many. Run once at the server's start, for holds taken before each
/// hold had its own job (#702); [`ExpireHold`] does it per hold since.
pub async fn release_expired(pool: &SqlitePool, clock: Arc<dyn Clock>) -> anyhow::Result<usize> {
    let ctx = Ctx {
        lang: None,
        actor: crate::auth::Actor::system(),
        clock,
        ids: Arc::new(crate::ids::UuidV7),
        cause: Some("wallet.hold_expired".to_owned()),
    };
    release_expired_as(pool, &ctx).await
}

/// [`release_expired`] as `ctx`'s actor, with its cause.
async fn release_expired_as(pool: &SqlitePool, ctx: &Ctx) -> anyhow::Result<usize> {
    let now = to_db(ctx.clock.now());
    let ids: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM wallet_hold WHERE state = 'open' AND expires_at <= ? ORDER BY id",
    )
    .bind(&now)
    .fetch_all(pool)
    .await?;
    let w = WalletCtx::new(pool, ctx);
    for id in &ids {
        release(&w, HoldId(*id))
            .await
            .map_err(|e| anyhow!("releasing expired hold {id}: {e}"))?;
    }
    Ok(ids.len())
}

/// Schedules the expiry job of every open hold that has none pending or
/// running (holds taken before #702), on one transaction; returns how many
/// were written. Run at the server's start after [`release_expired`]; a
/// second run writes nothing.
pub async fn schedule_open_holds(pool: &SqlitePool, ctx: &Ctx) -> anyhow::Result<usize> {
    let mut tx = crate::db::begin_write_in(pool).await?;
    let open: Vec<(i64, String)> = sqlx::query_as(
        "SELECT h.id, h.expires_at FROM wallet_hold h
         WHERE h.state = 'open' AND NOT EXISTS (
           SELECT 1 FROM job_once j WHERE j.module = ? AND j.key = 'hold:' || h.id
             AND j.status IN ('pending', 'running'))
         ORDER BY h.id",
    )
    .bind(JOB_MODULE)
    .fetch_all(&mut *tx)
    .await?;
    for (id, expires) in &open {
        let at = chrono::DateTime::parse_from_rfc3339(expires)?.with_timezone(&chrono::Utc);
        schedule_expiry(&mut tx, ctx, *id, at).await?;
    }
    tx.commit().await?;
    Ok(open.len())
}

/// `wallet.hold.expire`: releases hold `id` if it is still open and past its
/// expiry, and does nothing otherwise, so running it twice is safe. Run by
/// the hold's own run-once job.
pub struct ExpireHold {
    pool: SqlitePool,
}

impl ExpireHold {
    pub fn new(pool: SqlitePool) -> ExpireHold {
        ExpireHold { pool }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExpireHoldInput {
    pub id: i64,
}

#[async_trait]
impl Command for ExpireHold {
    const NAME: &'static str = "wallet.hold.expire";
    const CALLERS: &'static [crate::command::Caller] = crate::command::Caller::JOBS;
    const DESCRIPTION: &'static str = "Release a wallet hold whose time has run out.";
    const PERMISSION: &'static str = "wallet:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ExpireHoldInput;
    type Output = serde_json::Value;

    async fn execute(
        &self,
        ctx: &Ctx,
        input: ExpireHoldInput,
    ) -> Result<serde_json::Value, CommandError> {
        let due: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM wallet_hold WHERE id = ? AND state = 'open' AND expires_at <= ?",
        )
        .bind(input.id)
        .bind(to_db(ctx.clock.now()))
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| CommandError::Other(e.into()))?;
        if due.is_none() {
            return Ok(json!({ "released": 0 }));
        }
        release(&WalletCtx::new(&self.pool, ctx), HoldId(input.id))
            .await
            .map_err(|e| CommandError::Other(anyhow!("releasing hold {}: {e}", input.id)))?;
        Ok(json!({ "released": 1 }))
    }
}

/// `wallet.hold.sweep`: releases every open hold past its expiry and returns
/// how many. The hourly safety net behind each hold's own job, for a hold
/// whose job used up its attempts.
pub struct SweepHolds {
    pool: SqlitePool,
}

impl SweepHolds {
    pub fn new(pool: SqlitePool) -> SweepHolds {
        SweepHolds { pool }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SweepHoldsInput {}

#[async_trait]
impl Command for SweepHolds {
    const NAME: &'static str = "wallet.hold.sweep";
    const CALLERS: &'static [crate::command::Caller] = crate::command::Caller::JOBS;
    const DESCRIPTION: &'static str = "Release every wallet hold whose time has run out.";
    const PERMISSION: &'static str = "wallet:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SweepHoldsInput;
    type Output = serde_json::Value;

    async fn execute(
        &self,
        ctx: &Ctx,
        _input: SweepHoldsInput,
    ) -> Result<serde_json::Value, CommandError> {
        let released = release_expired_as(&self.pool, ctx).await?;
        Ok(json!({ "released": released }))
    }
}

// ---- reading -------------------------------------------------------------

#[derive(JsonSchema, Debug, Clone, PartialEq, Serialize)]
pub struct HoldView {
    #[schemars(extend("x-label" = "شماره"))]
    pub id: i64,
    #[schemars(extend("x-label" = "زمان"))]
    pub at: String,
    #[schemars(extend("x-label" = "مبلغ (ریال)"))]
    pub amount_rial: i64,
    #[schemars(extend("x-label" = "خدمت"))]
    pub capability: String,
    #[schemars(extend("x-label" = "تا"))]
    pub expires_at: String,
}

#[derive(JsonSchema, Debug, Clone, PartialEq, Serialize)]
pub struct CapabilityTotal {
    #[schemars(extend("x-label" = "خدمت"))]
    pub capability: String,
    /// Captured plus adjusted rials.
    #[schemars(extend("x-label" = "هزینه (ریال)"))]
    pub spent_rial: i64,
    /// Sum of captured quantities (e.g. tokens).
    #[schemars(extend("x-label" = "مقدار"))]
    pub quantity: f64,
    #[schemars(extend("x-label" = "دفعات"))]
    pub uses: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WalletStatus {
    /// `free` (no wallet row) or `prepaid`.
    pub mode: &'static str,
    pub balance_rial: i64,
    pub held_rial: i64,
    pub available_rial: i64,
    pub holds: Vec<HoldView>,
    pub totals: Vec<CapabilityTotal>,
}

pub async fn status(pool: &SqlitePool) -> anyhow::Result<WalletStatus> {
    let row: Option<(i64, i64)> =
        sqlx::query_as("SELECT balance_rial, held_rial FROM wallet WHERE id = 1")
            .fetch_optional(pool)
            .await?;
    let holds: Vec<(i64, String, i64, String, String)> = sqlx::query_as(
        "SELECT id, at, amount_rial, capability, expires_at FROM wallet_hold
         WHERE state = 'open' ORDER BY id DESC LIMIT 100",
    )
    .fetch_all(pool)
    .await?;
    let totals: Vec<(String, i64, f64, i64)> = sqlx::query_as(
        "SELECT capability,
                COALESCE(SUM(amount_rial), 0),
                COALESCE(SUM(CASE WHEN kind = 'capture' THEN quantity ELSE 0 END), 0.0),
                COALESCE(SUM(CASE WHEN kind = 'capture' THEN 1 ELSE 0 END), 0)
         FROM ledger_entry WHERE kind IN ('capture', 'adjust') AND capability IS NOT NULL
         GROUP BY capability ORDER BY capability",
    )
    .fetch_all(pool)
    .await?;
    let (balance, held) = row.unwrap_or((0, 0));
    Ok(WalletStatus {
        mode: if row.is_some() { "prepaid" } else { "free" },
        balance_rial: balance,
        held_rial: held,
        available_rial: balance - held,
        holds: holds
            .into_iter()
            .map(|(id, at, amount_rial, capability, expires_at)| HoldView {
                id,
                at,
                amount_rial,
                capability,
                expires_at,
            })
            .collect(),
        totals: totals
            .into_iter()
            .map(|(capability, spent_rial, quantity, uses)| CapabilityTotal {
                capability,
                spent_rial,
                quantity,
                uses,
            })
            .collect(),
    })
}

#[derive(JsonSchema, Debug, Clone, PartialEq, Serialize, sqlx::FromRow)]
pub struct LedgerEntry {
    #[schemars(extend("x-label" = "شماره"))]
    pub id: i64,
    #[schemars(extend("x-label" = "زمان"))]
    pub at: String,
    #[schemars(extend("x-label" = "نوع"))]
    pub kind: String,
    #[schemars(extend("x-label" = "مبلغ (ریال)"))]
    pub amount_rial: i64,
    #[schemars(extend("x-label" = "خدمت"))]
    pub capability: Option<String>,
    #[schemars(extend("x-label" = "فراهم‌کننده"))]
    pub provider: Option<String>,
    #[schemars(extend("x-label" = "واحد"))]
    pub unit: Option<String>,
    #[schemars(extend("x-label" = "مقدار"))]
    pub quantity: Option<f64>,
    #[schemars(extend("x-label" = "مرجع"))]
    #[sqlx(rename = "ref")]
    #[serde(rename = "ref")]
    pub reference: Option<String>,
    #[schemars(extend("x-label" = "شمارهٔ رزرو"))]
    pub hold_id: Option<i64>,
    #[schemars(extend("x-label" = "انجام‌دهنده"))]
    pub actor: String,
    #[schemars(extend("x-label" = "یادداشت"))]
    pub note: Option<String>,
}

/// Newest first; `before` is an entry id to page from; `limit` is 1..=200.
pub async fn ledger(
    pool: &SqlitePool,
    before: Option<i64>,
    limit: i64,
) -> anyhow::Result<Vec<LedgerEntry>> {
    Ok(sqlx::query_as(
        "SELECT id, at, kind, amount_rial, capability, provider, unit, quantity, ref, hold_id,
                actor, note
         FROM ledger_entry WHERE id < ? ORDER BY id DESC LIMIT ?",
    )
    .bind(before.unwrap_or(i64::MAX))
    .bind(limit.clamp(1, 200))
    .fetch_all(pool)
    .await?)
}

// ---- prices --------------------------------------------------------------

/// Rials per 1k tokens for models whose name starts with `model`
/// (`*` matches every model).
#[derive(JsonSchema, Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiModelPrice {
    #[schemars(extend("x-label" = "مدل"))]
    pub model: String,
    #[schemars(extend("x-label" = "هزار توکن ورودی (ریال)"))]
    pub prompt_per_1k_rial: i64,
    #[schemars(extend("x-label" = "هزار توکن خروجی (ریال)"))]
    pub completion_per_1k_rial: i64,
}

/// Rials per unit of a metered capability (per SMS, per GB-month, ...).
#[derive(JsonSchema, Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnitPrice {
    #[schemars(extend("x-label" = "خدمت"))]
    pub capability: String,
    #[schemars(extend("x-label" = "واحد"))]
    pub unit: String,
    #[schemars(extend("x-label" = "هر واحد (ریال)"))]
    pub rial_per_unit: i64,
}

/// The operator's price list. Prices are the operator's, not the business
/// owner's: they come from `[wallet.prices]` in the site config file or from
/// `karb wallet prices set`, never from /v1 or the dashboard (read-only
/// there). Missing keys take the defaults.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct PriceList {
    /// Reserved before each AI call.
    pub ai_hold_rial: i64,
    /// Charged for an AI call whose provider reports no usage.
    pub min_charge_rial: i64,
    /// Added to a provider-reported cost, in percent (0..=1000).
    pub ai_markup_percent: i64,
    /// Used when the provider reports tokens but no cost.
    pub ai_models: Vec<AiModelPrice>,
    pub units: Vec<UnitPrice>,
}

impl Default for PriceList {
    fn default() -> Self {
        PriceList {
            ai_hold_rial: 50_000,
            min_charge_rial: 0,
            ai_markup_percent: 0,
            ai_models: Vec::new(),
            units: Vec::new(),
        }
    }
}

fn ceil_div(n: i128, d: i128) -> i128 {
    (n + d - 1) / d
}

fn clamp_rial(v: i128) -> i64 {
    v.clamp(0, i128::from(MAX_AMOUNT_RIAL)) as i64
}

/// The periods a feature is sold for; a price list naming another is refused.
pub(crate) fn period_days(unit: &str) -> Option<i64> {
    match unit {
        "30d" => Some(30),
        "365d" => Some(365),
        _ => None,
    }
}

impl PriceList {
    /// Every amount within 0..=`MAX_AMOUNT_RIAL`, markup within 0..=1000,
    /// names non-empty.
    pub fn validate(&self) -> anyhow::Result<()> {
        let amount = |name: &str, v: i64| {
            anyhow::ensure!(
                (0..=MAX_AMOUNT_RIAL).contains(&v),
                "{name} must be between 0 and {MAX_AMOUNT_RIAL}, got {v}"
            );
            Ok(())
        };
        amount("ai_hold_rial", self.ai_hold_rial)?;
        amount("min_charge_rial", self.min_charge_rial)?;
        anyhow::ensure!(
            (0..=1000).contains(&self.ai_markup_percent),
            "ai_markup_percent must be between 0 and 1000"
        );
        for m in &self.ai_models {
            anyhow::ensure!(!m.model.trim().is_empty(), "ai_models: model is empty");
            amount("prompt_per_1k_rial", m.prompt_per_1k_rial)?;
            amount("completion_per_1k_rial", m.completion_per_1k_rial)?;
        }
        let mut features = std::collections::BTreeSet::new();
        for u in &self.units {
            anyhow::ensure!(
                !u.capability.trim().is_empty() && !u.unit.trim().is_empty(),
                "units: capability and unit must not be empty"
            );
            amount("rial_per_unit", u.rial_per_unit)?;
            anyhow::ensure!(
                !u.capability.starts_with("feature:") || period_days(&u.unit).is_some(),
                "units: {}: a feature is sold for a unit of 30d or 365d, not {:?}",
                u.capability,
                u.unit
            );
            anyhow::ensure!(
                !u.capability.starts_with("feature:") || features.insert(&u.capability),
                "units: {}: one period per feature",
                u.capability
            );
        }
        Ok(())
    }

    /// The rials one AI call costs. With a provider-reported cost: that
    /// cost plus the markup. Otherwise tokens at the best-matching model
    /// price (longest prefix, then `*`; none matching costs 0). With no
    /// usage reported at all: `min_charge_rial`.
    pub fn ai_charge(&self, usage: Option<&AiUsage>) -> i64 {
        let Some(u) = usage else {
            return self.min_charge_rial.max(0);
        };
        if let Some(cost) = u.cost_rial {
            let markup = i128::from(self.ai_markup_percent.clamp(0, 1000));
            return clamp_rial(ceil_div(i128::from(cost.max(0)) * (100 + markup), 100));
        }
        let price = self
            .ai_models
            .iter()
            .filter(|p| p.model != "*" && u.model.starts_with(&p.model))
            .max_by_key(|p| p.model.len())
            .or_else(|| self.ai_models.iter().find(|p| p.model == "*"));
        let Some(p) = price else { return 0 };
        let t = |tokens: i64, per_1k: i64| i128::from(tokens.max(0)) * i128::from(per_1k.max(0));
        clamp_rial(ceil_div(
            t(u.prompt_tokens, p.prompt_per_1k_rial)
                + t(u.completion_tokens, p.completion_per_1k_rial),
            1000,
        ))
    }

    /// Rials for `quantity` units of `capability`/`unit`; 0 when unpriced.
    pub fn unit_charge(&self, capability: &str, unit: &str, quantity: f64) -> i64 {
        let Some(p) = self
            .units
            .iter()
            .find(|p| p.capability == capability && p.unit == unit)
        else {
            return 0;
        };
        let v = (quantity.max(0.0) * p.rial_per_unit as f64).ceil();
        if v.is_finite() {
            v.clamp(0.0, MAX_AMOUNT_RIAL as f64) as i64
        } else {
            0
        }
    }
}

/// Where the effective prices came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PriceSource {
    /// `[wallet.prices]` in the site config file.
    Config,
    /// `karb wallet prices set`.
    Operator,
    Default,
}

/// The effective price list: the config file's `[wallet.prices]` when
/// present, else what the operator stored, else the defaults.
pub async fn prices(
    pool: &SqlitePool,
    from_config: Option<&PriceList>,
) -> anyhow::Result<(PriceList, PriceSource)> {
    if let Some(p) = from_config {
        return Ok((p.clone(), PriceSource::Config));
    }
    let stored: Option<String> =
        sqlx::query_scalar("SELECT value FROM wallet_price_list WHERE id = 1")
            .fetch_optional(pool)
            .await?;
    match stored {
        Some(v) => Ok((
            serde_json::from_str(&v).map_err(|e| anyhow!("stored price list corrupt: {e}"))?,
            PriceSource::Operator,
        )),
        None => Ok((PriceList::default(), PriceSource::Default)),
    }
}

/// Stores the operator's price list (`karb wallet prices set`). Only the
/// System actor or a Human holding `wallet:prices`; never reachable over
/// /v1. One transaction with an event-log row carrying the prices (not
/// personal data).
pub async fn set_prices(w: &WalletCtx<'_>, prices: &PriceList) -> Result<(), WalletError> {
    authorize(w.ctx, Op::SetPrices)?;
    prices.validate()?;
    let text = serde_json::to_string(prices).map_err(|e| anyhow!(e))?;
    let now = to_db(w.ctx.clock.now());
    let mut tx = crate::db::begin_write_in(w.pool).await?;
    let before: Option<String> =
        sqlx::query_scalar("SELECT value FROM wallet_price_list WHERE id = 1")
            .fetch_optional(&mut *tx)
            .await?;
    sqlx::query(
        "INSERT INTO wallet_price_list (id, value, version, updated_by, updated_at)
         VALUES (1, ?, 1, ?, ?)
         ON CONFLICT (id) DO UPDATE SET value = excluded.value, version = version + 1,
             updated_by = excluded.updated_by, updated_at = excluded.updated_at",
    )
    .bind(&text)
    .bind(&w.ctx.actor.sub)
    .bind(&now)
    .execute(&mut *tx)
    .await?;
    let before = before
        .map(|b| serde_json::from_str::<serde_json::Value>(&b))
        .transpose()
        .map_err(|e| anyhow!("stored price list corrupt: {e}"))?;
    eventlog::append(
        &mut tx,
        w.ctx,
        Some("wallet.prices.set"),
        NewEvent {
            entity_type: "wallet",
            entity_id: "price_list",
            event: "wallet.prices.set",
            before,
            after: Some(json!(prices)),
            changed: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usage(p: i64, c: i64, cost: Option<i64>, model: &str) -> AiUsage {
        AiUsage {
            prompt_tokens: p,
            completion_tokens: c,
            cost_rial: cost,
            model: model.into(),
            provider: "avalai".into(),
            ..Default::default()
        }
    }

    #[test]
    fn provider_cost_wins_and_gets_the_markup() {
        let prices = PriceList {
            ai_markup_percent: 20,
            ..PriceList::default()
        };
        assert_eq!(prices.ai_charge(Some(&usage(1, 1, Some(1000), "x"))), 1200);
        assert_eq!(prices.ai_charge(Some(&usage(1, 1, Some(1), "x"))), 2);
    }

    #[test]
    fn tokens_priced_by_longest_model_prefix_then_star() {
        let prices = PriceList {
            ai_models: vec![
                AiModelPrice {
                    model: "*".into(),
                    prompt_per_1k_rial: 1000,
                    completion_per_1k_rial: 1000,
                },
                AiModelPrice {
                    model: "gpt-4o".into(),
                    prompt_per_1k_rial: 5000,
                    completion_per_1k_rial: 20000,
                },
                AiModelPrice {
                    model: "gpt-4o-mini".into(),
                    prompt_per_1k_rial: 300,
                    completion_per_1k_rial: 1200,
                },
            ],
            ..PriceList::default()
        };
        assert_eq!(
            prices.ai_charge(Some(&usage(1000, 500, None, "gpt-4o-mini"))),
            900
        );
        assert_eq!(
            prices.ai_charge(Some(&usage(1000, 500, None, "gpt-4o-2024"))),
            15000
        );
        assert_eq!(prices.ai_charge(Some(&usage(1, 0, None, "llama"))), 1);
        assert_eq!(
            PriceList::default().ai_charge(Some(&usage(9, 9, None, "m"))),
            0
        );
    }

    #[test]
    fn no_usage_charges_the_minimum_not_the_hold() {
        assert_eq!(PriceList::default().ai_charge(None), 0);
        let prices = PriceList {
            min_charge_rial: 700,
            ..PriceList::default()
        };
        assert_eq!(prices.ai_charge(None), 700);
    }

    #[test]
    fn partial_price_list_takes_defaults_and_validates() {
        let p: PriceList = serde_json::from_str(r#"{"ai_markup_percent": 20}"#).unwrap();
        assert_eq!(p.ai_hold_rial, 50_000);
        assert!(p.validate().is_ok());
        let bad = PriceList {
            ai_markup_percent: 5000,
            ..PriceList::default()
        };
        assert!(bad.validate().is_err());
        assert!(serde_json::from_str::<PriceList>(r#"{"nope": 1}"#).is_err());
    }

    #[test]
    fn unit_prices() {
        let prices = PriceList {
            units: vec![UnitPrice {
                capability: "sms".into(),
                unit: "message".into(),
                rial_per_unit: 1500,
            }],
            ..PriceList::default()
        };
        assert_eq!(prices.unit_charge("sms", "message", 3.0), 4500);
        assert_eq!(prices.unit_charge("sms", "page", 3.0), 0);
    }
}
