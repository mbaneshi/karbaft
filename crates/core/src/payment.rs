//! Wallet top-up through a payment gateway (C4).
//!
//! An owner asks to top up: a `payment_intent` row is written, the gateway
//! opens a payment and the owner is redirected to it. The gateway sends the
//! payer back to the callback, which verifies server-side (never trusting
//! the callback's own status), checks the amount against the intent, credits
//! the wallet and marks the intent `verified`. A reconcile pass settles or
//! expires intents left open (the payer closed the tab, the callback never
//! came, the gateway was down).
//!
//! The intent's move to `verified` and the wallet credit share one
//! transaction. Double credit is impossible by two guards: the intent leaves
//! an open state (`created`, `redirected`) at most once, by a conditional
//! update under SQLite's write lock, and the wallet credit is idempotent on
//! the intent's `ref`.

use crate::capability::{PaymentError, PaymentProvider};
use crate::clock::to_db;
use crate::command::{Autonomy, Command, CommandError, FieldErrors};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{Sqlite, SqlitePool, Transaction};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

/// The smallest top-up: 1,000 toman.
pub const MIN_TOPUP_RIAL: i64 = 10_000;
/// The largest single top-up: 50,000,000 toman (the usual per-payment
/// ceiling of Iranian internet payment gateways).
pub const MAX_TOPUP_RIAL: i64 = 500_000_000;

/// Where verified payments are credited. The wallet (C1) implements it with
/// `wallet::topup_tx`; until then tests use [`FakeWallet`] and a site has no
/// wallet, so top-up is refused.
#[async_trait]
pub trait WalletSink: Send + Sync {
    /// Credits `amount_rial` inside `tx`, the transaction that also marks the
    /// payment intent verified: both commit or neither does. Must be
    /// idempotent on `reference`: a second call with the same reference
    /// credits nothing and succeeds.
    async fn topup_tx(
        &self,
        tx: &mut Transaction<'_, Sqlite>,
        ctx: &Ctx,
        amount_rial: i64,
        reference: &str,
    ) -> anyhow::Result<()>;
}

/// Test double: credits rows of its own table in the caller's transaction,
/// so a rollback undoes the credit; idempotent on the reference.
pub struct FakeWallet {
    pool: SqlitePool,
    /// When set, every credit fails.
    pub down: AtomicBool,
}

const FAKE_WALLET_TABLE: &str = "CREATE TABLE IF NOT EXISTS fake_wallet_credit
    (ref TEXT PRIMARY KEY, amount_rial INTEGER NOT NULL)";

impl FakeWallet {
    pub fn new(pool: SqlitePool) -> FakeWallet {
        FakeWallet {
            pool,
            down: AtomicBool::new(false),
        }
    }

    /// The committed balance.
    pub async fn balance(&self) -> i64 {
        sqlx::query(FAKE_WALLET_TABLE)
            .execute(&self.pool)
            .await
            .expect("fake wallet table");
        sqlx::query_scalar("SELECT COALESCE(SUM(amount_rial), 0) FROM fake_wallet_credit")
            .fetch_one(&self.pool)
            .await
            .expect("fake wallet balance")
    }

    /// How many distinct credits were committed.
    pub async fn credits(&self) -> i64 {
        sqlx::query(FAKE_WALLET_TABLE)
            .execute(&self.pool)
            .await
            .expect("fake wallet table");
        sqlx::query_scalar("SELECT COUNT(*) FROM fake_wallet_credit")
            .fetch_one(&self.pool)
            .await
            .expect("fake wallet credits")
    }
}

#[async_trait]
impl WalletSink for FakeWallet {
    async fn topup_tx(
        &self,
        tx: &mut Transaction<'_, Sqlite>,
        _ctx: &Ctx,
        amount_rial: i64,
        reference: &str,
    ) -> anyhow::Result<()> {
        if self.down.load(Ordering::SeqCst) {
            anyhow::bail!("fake wallet is down");
        }
        sqlx::query(FAKE_WALLET_TABLE).execute(&mut **tx).await?;
        sqlx::query("INSERT OR IGNORE INTO fake_wallet_credit (ref, amount_rial) VALUES (?, ?)")
            .bind(reference)
            .bind(amount_rial)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }
}

/// The payments service: the gateway, the wallet and the intent table.
/// Cheap to clone; the wallet can be attached after construction (once).
#[derive(Clone)]
pub struct Payments {
    pool: SqlitePool,
    provider: Option<Arc<dyn PaymentProvider>>,
    wallet: Arc<OnceLock<Arc<dyn WalletSink>>>,
    callback_url: url::Url,
}

/// What `request` gives the owner's browser.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TopupStart {
    pub intent_id: String,
    pub track_id: String,
    pub redirect_url: String,
}

/// How one callback (or reconcile step) ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Settlement {
    /// Verified now and credited.
    Credited,
    /// Settled earlier (verified, failed or expired): nothing done.
    AlreadySettled,
    /// The gateway says the payment was not made; the intent failed.
    NotPaid,
    /// Paid, but not the intent's amount; the intent failed, nothing credited.
    AmountMismatch,
    /// The gateway or the wallet could not be reached; the intent stays
    /// open for the reconcile pass.
    Pending,
    /// No intent has this track id.
    Unknown,
}

impl Settlement {
    /// The `topup` status shown on the dashboard after the callback.
    pub fn status(self) -> &'static str {
        match self {
            Settlement::Credited | Settlement::AlreadySettled => "ok",
            Settlement::NotPaid => "failed",
            Settlement::AmountMismatch => "mismatch",
            Settlement::Pending => "pending",
            Settlement::Unknown => "unknown",
        }
    }
}

/// What one reconcile pass did.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Reconciled {
    pub credited: u32,
    pub failed: u32,
    pub expired: u32,
    /// Left open: the gateway or wallet could not be reached.
    pub retry: u32,
}

#[derive(sqlx::FromRow)]
struct Intent {
    id: String,
    amount_rial: i64,
    #[sqlx(rename = "ref")]
    reference: String,
    track_id: Option<String>,
    state: String,
}

/// The gateway and the wallet, both present.
type Parts<'a> = (&'a Arc<dyn PaymentProvider>, &'a Arc<dyn WalletSink>);

fn db(e: sqlx::Error) -> CommandError {
    CommandError::Other(e.into())
}

impl Payments {
    pub fn new(
        pool: SqlitePool,
        provider: Option<Arc<dyn PaymentProvider>>,
        callback_url: url::Url,
    ) -> Payments {
        Payments {
            pool,
            provider,
            wallet: Arc::new(OnceLock::new()),
            callback_url,
        }
    }

    /// Attaches the wallet; false if one was already attached.
    pub fn set_wallet(&self, wallet: Arc<dyn WalletSink>) -> bool {
        self.wallet.set(wallet).is_ok()
    }

    pub fn has_provider(&self) -> bool {
        self.provider.is_some()
    }

    /// True when both a gateway and a wallet are present.
    pub fn enabled(&self) -> bool {
        self.provider.is_some() && self.wallet.get().is_some()
    }

    pub fn callback_url(&self) -> &url::Url {
        &self.callback_url
    }

    fn parts(&self) -> Result<Parts<'_>, CommandError> {
        let p = self
            .provider
            .as_ref()
            .ok_or_else(|| CommandError::CapabilityMissing("payments".into()))?;
        let w = self
            .wallet
            .get()
            .ok_or_else(|| CommandError::CapabilityMissing("wallet".into()))?;
        Ok((p, w))
    }

    /// Opens a top-up of `amount_rial`: writes the intent, asks the gateway
    /// for a payment and returns where to send the payer.
    pub async fn request(&self, ctx: &Ctx, amount_rial: i64) -> Result<TopupStart, CommandError> {
        if amount_rial < MIN_TOPUP_RIAL {
            return Err(amount_error(
                "minimum",
                format!("must be at least {MIN_TOPUP_RIAL} rial"),
            ));
        }
        if amount_rial > MAX_TOPUP_RIAL {
            return Err(amount_error(
                "maximum",
                format!("must be at most {MAX_TOPUP_RIAL} rial"),
            ));
        }
        let (provider, _) = self.parts()?;
        let id = ctx.ids.new_id();
        let reference = format!("topup:{id}");
        let at = to_db(ctx.clock.now());
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await.map_err(db)?;
        sqlx::query(
            "INSERT INTO payment_intent (id, at, amount_rial, ref, provider, state)
             VALUES (?, ?, ?, ?, ?, 'created')",
        )
        .bind(&id)
        .bind(&at)
        .bind(amount_rial)
        .bind(&reference)
        .bind(provider.id())
        .execute(&mut *tx)
        .await
        .map_err(db)?;
        eventlog::append(
            &mut tx,
            ctx,
            Some(TopupRequest::NAME),
            NewEvent {
                entity_type: "payment_intent",
                entity_id: &id,
                event: "payment_intent.created",
                before: None,
                after: Some(json!({
                    "amount_rial": amount_rial,
                    "provider": provider.id(),
                    "state": "created",
                })),
                changed: None,
            },
        )
        .await?;
        tx.commit().await.map_err(db)?;

        match provider
            .request(amount_rial, &self.callback_url, &reference)
            .await
        {
            Ok(start) => {
                sqlx::query(
                    "UPDATE payment_intent SET track_id = ?, state = 'redirected'
                     WHERE id = ? AND state = 'created'",
                )
                .bind(&start.track_id)
                .bind(&id)
                .execute(&self.pool)
                .await
                .map_err(db)?;
                Ok(TopupStart {
                    intent_id: id,
                    track_id: start.track_id,
                    redirect_url: start.redirect_url.to_string(),
                })
            }
            Err(_) => {
                self.close(ctx, &id, "failed", "payment_intent.request_failed", None)
                    .await?;
                Err(CommandError::PaymentUnavailable)
            }
        }
    }

    /// Settles the intent behind a gateway callback. The callback's own
    /// fields are never trusted: the gateway is asked (`verify`).
    pub async fn settle(&self, ctx: &Ctx, track_id: &str) -> Result<Settlement, CommandError> {
        let (provider, _) = self.parts()?;
        let intent: Option<Intent> = sqlx::query_as(
            "SELECT id, amount_rial, ref, track_id, state FROM payment_intent
             WHERE provider = ? AND track_id = ?",
        )
        .bind(provider.id())
        .bind(track_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(db)?;
        let Some(intent) = intent else {
            return Ok(Settlement::Unknown);
        };
        self.settle_intent(ctx, &intent).await
    }

    async fn settle_intent(&self, ctx: &Ctx, intent: &Intent) -> Result<Settlement, CommandError> {
        let (provider, wallet) = self.parts()?;
        if !matches!(intent.state.as_str(), "created" | "redirected") {
            return Ok(Settlement::AlreadySettled);
        }
        let Some(track_id) = intent.track_id.as_deref() else {
            return Ok(Settlement::Pending);
        };
        let verified = match provider.verify(track_id).await {
            Ok(v) => v,
            Err(PaymentError::NotPaid | PaymentError::UnknownTrack) => {
                let closed = self
                    .close(ctx, &intent.id, "failed", "payment_intent.not_paid", None)
                    .await?;
                return Ok(if closed {
                    Settlement::NotPaid
                } else {
                    Settlement::AlreadySettled
                });
            }
            // Unreachable gateway or refused credentials: leave it open for
            // the reconcile pass.
            Err(_) => return Ok(Settlement::Pending),
        };
        if verified.amount_rial != intent.amount_rial {
            // Paid, but not what was asked: never credit a different amount.
            let closed = self
                .close(
                    ctx,
                    &intent.id,
                    "failed",
                    "payment_intent.amount_mismatch",
                    Some(json!({ "paid_rial": verified.amount_rial })),
                )
                .await?;
            return Ok(if closed {
                Settlement::AmountMismatch
            } else {
                Settlement::AlreadySettled
            });
        }
        // One transaction: the guarded state change, the wallet credit and
        // the event commit together or not at all. The guard is taken first,
        // under SQLite's write lock, so a racing callback finds the intent
        // settled and credits nothing.
        let now = to_db(ctx.clock.now());
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await.map_err(db)?;
        let done = sqlx::query(
            "UPDATE payment_intent
             SET state = 'verified', verified_at = ?, ref_number = ?, card_mask = ?
             WHERE id = ? AND state IN ('created', 'redirected')",
        )
        .bind(&now)
        .bind(&verified.ref_number)
        .bind(&verified.card_mask)
        .bind(&intent.id)
        .execute(&mut *tx)
        .await
        .map_err(db)?
        .rows_affected();
        if done == 0 {
            return Ok(Settlement::AlreadySettled);
        }
        if wallet
            .topup_tx(&mut tx, ctx, intent.amount_rial, &intent.reference)
            .await
            .is_err()
        {
            // Dropping `tx` rolls the state change back: the intent stays
            // open for the reconcile pass (verify again is idempotent).
            return Ok(Settlement::Pending);
        }
        // Amounts only: the card mask stays out of the log.
        eventlog::append(
            &mut tx,
            ctx,
            None,
            NewEvent {
                entity_type: "payment_intent",
                entity_id: &intent.id,
                event: "payment_intent.verified",
                before: Some(json!({ "state": intent.state })),
                after: Some(json!({
                    "state": "verified",
                    "amount_rial": intent.amount_rial,
                    "provider": provider.id(),
                })),
                changed: Some(vec!["state".into()]),
            },
        )
        .await?;
        tx.commit().await.map_err(db)?;
        Ok(Settlement::Credited)
    }

    /// Moves an open intent to `state`; false if it was no longer open.
    async fn close(
        &self,
        ctx: &Ctx,
        id: &str,
        state: &str,
        event: &str,
        extra: Option<serde_json::Value>,
    ) -> Result<bool, CommandError> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await.map_err(db)?;
        let done = sqlx::query(
            "UPDATE payment_intent SET state = ?
             WHERE id = ? AND state IN ('created', 'redirected')",
        )
        .bind(state)
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(db)?
        .rows_affected();
        if done == 0 {
            return Ok(false);
        }
        let mut after = json!({ "state": state });
        if let Some(serde_json::Value::Object(m)) = extra {
            after.as_object_mut().expect("object").extend(m);
        }
        eventlog::append(
            &mut tx,
            ctx,
            None,
            NewEvent {
                entity_type: "payment_intent",
                entity_id: id,
                event,
                before: None,
                after: Some(after),
                changed: Some(vec!["state".into()]),
            },
        )
        .await?;
        tx.commit().await.map_err(db)?;
        Ok(true)
    }

    /// Settles or expires intents still open after `stale_after`: the
    /// gateway is asked; a paid one is verified and credited, an unpaid one
    /// expires, an unreachable gateway leaves it for the next pass.
    pub async fn reconcile(
        &self,
        ctx: &Ctx,
        stale_after: chrono::Duration,
    ) -> Result<Reconciled, CommandError> {
        let (provider, _) = self.parts()?;
        let cutoff = to_db(ctx.clock.now() - stale_after);
        let stale: Vec<Intent> = sqlx::query_as(
            "SELECT id, amount_rial, ref, track_id, state FROM payment_intent
             WHERE state IN ('created', 'redirected') AND at < ? AND provider = ?
             ORDER BY at LIMIT 100",
        )
        .bind(&cutoff)
        .bind(provider.id())
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;
        let mut r = Reconciled::default();
        for intent in stale {
            let paid = match intent.track_id.as_deref() {
                // The gateway never answered the request: nothing was opened.
                None => false,
                Some(t) => match provider.inquire(t).await {
                    Ok(crate::capability::Inquiry::Paid(_))
                    | Ok(crate::capability::Inquiry::Verified(_)) => true,
                    Ok(_) | Err(PaymentError::UnknownTrack) => false,
                    Err(_) => {
                        r.retry += 1;
                        continue;
                    }
                },
            };
            if paid {
                match self.settle_intent(ctx, &intent).await? {
                    Settlement::Credited => r.credited += 1,
                    Settlement::NotPaid | Settlement::AmountMismatch => r.failed += 1,
                    Settlement::Pending => r.retry += 1,
                    Settlement::AlreadySettled | Settlement::Unknown => {}
                }
            } else if self
                .close(ctx, &intent.id, "expired", "payment_intent.expired", None)
                .await?
            {
                r.expired += 1;
            }
        }
        Ok(r)
    }
}

fn amount_error(code: &str, message: String) -> CommandError {
    let mut e = FieldErrors::default();
    e.insert("/amount_rial".into(), code.into(), message);
    CommandError::Invalid(e)
}

/// `wallet.topup_request`: an owner opens a wallet top-up. Agents may never
/// run it (only a person or the system moves money into a wallet).
pub struct TopupRequest {
    payments: Payments,
}

impl TopupRequest {
    pub fn new(payments: Payments) -> TopupRequest {
        TopupRequest { payments }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TopupInput {
    /// Whole rials.
    pub amount_rial: i64,
}

#[async_trait]
impl Command for TopupRequest {
    const NAME: &'static str = "wallet.topup_request";
    const DESCRIPTION: &'static str =
        "Open a wallet top-up payment and return the gateway page to send the payer to.";
    const PERMISSION: &'static str = "wallet:topup";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = TopupInput;
    type Output = TopupStart;

    async fn execute(&self, ctx: &Ctx, input: TopupInput) -> Result<TopupStart, CommandError> {
        self.payments.request(ctx, input.amount_rial).await
    }
}
