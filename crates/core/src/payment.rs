//! Payments through a gateway: a business's wallet top-up (C4) and an end
//! user's plan purchase (#92). Each intent has a `purpose`; the flow is the
//! same for both, only what a verified payment grants differs.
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
//! the intent's `ref`. A purchase is granted the same way:
//! The attached [`PurchaseSink`] runs inside the verifying transaction and is
//! idempotent on the intent.
//!
//! The gateway's answer must match the intent: the paid amount, and the
//! order id it reports (our `ref`), else nothing is credited or granted.

use crate::capability::{PaymentError, PaymentProvider, Verified};
use crate::clock::to_db;
use crate::command::{Autonomy, Command, CommandError, FieldErrors};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{SqliteConnection, SqlitePool};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

/// The smallest top-up: 1,000 toman.
pub const MIN_TOPUP_RIAL: i64 = 10_000;
/// The largest single top-up: 50,000,000 toman (the usual per-payment
/// ceiling of Iranian internet payment gateways).
pub const MAX_TOPUP_RIAL: i64 = 500_000_000;

/// What sort of failure `e` is, and none of its words.
fn kind_of(e: &anyhow::Error) -> &'static str {
    if let Some(e) = e.downcast_ref::<CommandError>() {
        return e.code();
    }
    let e = match e.downcast_ref::<crate::wallet::WalletError>() {
        Some(crate::wallet::WalletError::InsufficientFunds { .. }) => return "insufficient_funds",
        Some(w) if w.is_forbidden() => return "forbidden",
        Some(crate::wallet::WalletError::Other(e)) => e,
        None => e,
    };
    match e.is::<sqlx::Error>() {
        true => "database",
        false => "other",
    }
}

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
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        amount_rial: i64,
        reference: &str,
    ) -> anyhow::Result<()>;
}

/// What grants a verified purchase: the program that sells. A site with none
/// attached begins no purchase, and one left over stays open.
#[async_trait]
pub trait PurchaseSink: Send + Sync {
    /// Grants what intent `intent_id` paid for inside `tx`, the transaction
    /// that also marks the intent verified: both commit or neither does.
    async fn grant_tx(
        &self,
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        intent_id: &str,
        verified: &Verified,
    ) -> anyhow::Result<()>;

    /// The page of the site the payer of intent `intent_id` comes back to.
    async fn page(&self, pool: &SqlitePool, intent_id: &str) -> anyhow::Result<Option<String>>;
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
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        amount_rial: i64,
        reference: &str,
    ) -> anyhow::Result<()> {
        if self.down.load(Ordering::SeqCst) {
            anyhow::bail!("fake wallet is down");
        }
        sqlx::query(FAKE_WALLET_TABLE).execute(&mut *tx).await?;
        sqlx::query("INSERT OR IGNORE INTO fake_wallet_credit (ref, amount_rial) VALUES (?, ?)")
            .bind(reference)
            .bind(amount_rial)
            .execute(&mut *tx)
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
    purchases: Arc<OnceLock<Arc<dyn PurchaseSink>>>,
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
    /// The gateway's record names another order than the intent's `ref`
    /// (a payment of another site or order); the intent failed.
    OrderMismatch,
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
            Settlement::AmountMismatch | Settlement::OrderMismatch => "mismatch",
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
    at: String,
    amount_rial: i64,
    #[sqlx(rename = "ref")]
    reference: String,
    track_id: Option<String>,
    state: String,
    purpose: String,
}

const INTENT_COLUMNS: &str = "id, at, amount_rial, ref, track_id, state, purpose";

/// SQL, on a `payment_intent` row: the intent may still be settled. Open
/// intents, and intents closed `failed` only because the gateway said "not
/// paid" at the time (their latest event is `payment_intent.not_paid`): a
/// premature or forged callback must not stop a later real payment from
/// being granted (#158). Mismatches and other closes stay terminal. Used
/// inside each guarded UPDATE, so the check and the change are one step
/// under SQLite's write lock.
const SETTLEABLE: &str = "(payment_intent.state IN ('created', 'redirected')
    OR (payment_intent.state = 'failed'
        AND (SELECT e.event FROM event_log e
             WHERE e.entity_type = 'payment_intent' AND e.entity_id = payment_intent.id
             ORDER BY e.seq DESC LIMIT 1) = 'payment_intent.not_paid'))";

/// The event that ends a reopenable `not_paid` intent for good (the gateway
/// reports it cancelled or failed, or it is too old to re-check).
const NOT_PAID_FINAL: &str = "payment_intent.not_paid_final";

/// How long a `not_paid` intent is re-checked by the reconcile pass.
const REOPEN_HOURS: i64 = 24;

/// What a payment intent is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    /// A business's wallet top-up (C4): credits the wallet.
    Topup,
    /// An end user's plan purchase (#92): grants an entitlement.
    Purchase,
}

impl Purpose {
    pub fn as_str(self) -> &'static str {
        match self {
            Purpose::Topup => "topup",
            Purpose::Purchase => "purchase",
        }
    }

    pub fn parse(s: &str) -> Option<Purpose> {
        match s {
            "topup" => Some(Purpose::Topup),
            "purchase" => Some(Purpose::Purchase),
            _ => None,
        }
    }
}

/// An intent to open with [`Payments::open_tx`].
#[derive(Debug, Clone, Copy)]
pub struct NewIntent<'a> {
    pub id: &'a str,
    pub purpose: Purpose,
    pub amount_rial: i64,
    /// Our idempotent order id, handed to the gateway.
    pub reference: &'a str,
}

/// An intent found by its track id, for routing the payer after a callback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntentRef {
    pub id: String,
    pub purpose: Purpose,
}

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
            purchases: Arc::new(OnceLock::new()),
            callback_url,
        }
    }

    /// Attaches the wallet; false if one was already attached.
    pub fn set_wallet(&self, wallet: Arc<dyn WalletSink>) -> bool {
        self.wallet.set(wallet).is_ok()
    }

    /// Attaches what grants a purchase; false if one was already attached.
    pub fn set_purchases(&self, sink: Arc<dyn PurchaseSink>) -> bool {
        self.purchases.set(sink).is_ok()
    }

    /// Where the payer of purchase intent `intent_id` is sent back to.
    pub async fn purchase_page(&self, intent_id: &str) -> anyhow::Result<Option<String>> {
        match self.purchases.get() {
            Some(p) => p.page(&self.pool, intent_id).await,
            None => Ok(None),
        }
    }

    /// `CapabilityMissing` while nothing would grant a purchase.
    pub fn can_grant(&self) -> Result<(), CommandError> {
        match self.purchases.get() {
            Some(_) => Ok(()),
            None => Err(CommandError::CapabilityMissing("purchases".into())),
        }
    }

    pub fn has_provider(&self) -> bool {
        self.provider.is_some()
    }

    /// True when both a gateway and a wallet are present (wallet top-up).
    pub fn enabled(&self) -> bool {
        self.provider.is_some() && self.wallet.get().is_some()
    }

    pub fn callback_url(&self) -> &url::Url {
        &self.callback_url
    }

    fn provider(&self) -> Result<&Arc<dyn PaymentProvider>, CommandError> {
        self.provider
            .as_ref()
            .ok_or_else(|| CommandError::CapabilityMissing("payments".into()))
    }

    fn wallet(&self) -> Result<&Arc<dyn WalletSink>, CommandError> {
        self.wallet
            .get()
            .ok_or_else(|| CommandError::CapabilityMissing("wallet".into()))
    }

    /// The provider new intents are bound to; `CapabilityMissing` without one.
    pub fn provider_id(&self) -> Result<&'static str, CommandError> {
        Ok(self.provider()?.id())
    }

    /// Writes the open intent `id` inside the caller's transaction (begun
    /// with `BEGIN IMMEDIATE`) and logs `payment_intent.created`. The gateway is
    /// asked only after the caller commits, through [`Payments::start`].
    pub async fn open_tx(
        &self,
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        command: Option<&str>,
        intent: NewIntent<'_>,
    ) -> Result<(), CommandError> {
        let NewIntent {
            id,
            purpose,
            amount_rial,
            reference,
        } = intent;
        let provider = self.provider()?;
        let at = to_db(ctx.clock.now());
        sqlx::query(
            "INSERT INTO payment_intent (id, at, amount_rial, ref, provider, state, purpose)
             VALUES (?, ?, ?, ?, ?, 'created', ?)",
        )
        .bind(id)
        .bind(&at)
        .bind(amount_rial)
        .bind(reference)
        .bind(provider.id())
        .bind(purpose.as_str())
        .execute(&mut *tx)
        .await
        .map_err(db)?;
        eventlog::append(
            tx,
            ctx,
            command,
            NewEvent {
                entity_type: "payment_intent",
                entity_id: id,
                event: "payment_intent.created",
                before: None,
                after: Some(json!({
                    "amount_rial": amount_rial,
                    "provider": provider.id(),
                    "purpose": purpose.as_str(),
                    "state": "created",
                })),
                changed: None,
            },
        )
        .await?;
        Ok(())
    }

    /// Asks the gateway to open the committed intent `id` and returns where
    /// to send the payer; a refusal fails the intent (audited).
    pub async fn start(
        &self,
        ctx: &Ctx,
        id: &str,
        amount_rial: i64,
        reference: &str,
    ) -> Result<TopupStart, CommandError> {
        let provider = self.provider()?;
        match provider
            .request(amount_rial, &self.callback_url, reference)
            .await
        {
            Ok(start) => {
                sqlx::query(
                    "UPDATE payment_intent SET track_id = ?, state = 'redirected'
                     WHERE id = ? AND state = 'created'",
                )
                .bind(&start.track_id)
                .bind(id)
                .execute(&self.pool)
                .await
                .map_err(db)?;
                Ok(TopupStart {
                    intent_id: id.to_owned(),
                    track_id: start.track_id,
                    redirect_url: start.redirect_url.to_string(),
                })
            }
            Err(_) => {
                self.close(ctx, id, "failed", "payment_intent.request_failed", None)
                    .await?;
                Err(CommandError::PaymentUnavailable)
            }
        }
    }

    /// The intent behind a gateway track id, if any.
    pub async fn lookup(&self, track_id: &str) -> Result<Option<IntentRef>, CommandError> {
        let provider = self.provider()?;
        let row: Option<(String, String)> = sqlx::query_as(
            "SELECT id, purpose FROM payment_intent WHERE provider = ? AND track_id = ?",
        )
        .bind(provider.id())
        .bind(track_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(db)?;
        Ok(row.and_then(|(id, p)| Purpose::parse(&p).map(|purpose| IntentRef { id, purpose })))
    }

    /// Opens a top-up of `amount_rial`: writes the intent, asks the gateway
    /// for a payment and returns where to send the payer.
    pub async fn request(&self, ctx: &Ctx, amount_rial: i64) -> Result<TopupStart, CommandError> {
        crate::settings::ensure_rial_site(&self.pool).await?;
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
        self.provider()?;
        self.wallet()?;
        let id = ctx.ids.new_id();
        let reference = format!("topup:{id}");
        let mut tx = crate::db::begin_write_in(&self.pool).await.map_err(db)?;
        self.open_tx(
            &mut tx,
            ctx,
            Some(TopupRequest::NAME),
            NewIntent {
                id: &id,
                purpose: Purpose::Topup,
                amount_rial,
                reference: &reference,
            },
        )
        .await?;
        tx.commit().await.map_err(db)?;
        self.start(ctx, &id, amount_rial, &reference).await
    }

    /// Settles the intent behind a gateway callback. The callback's own
    /// fields are never trusted: the gateway is asked (`verify`).
    pub async fn settle(&self, ctx: &Ctx, track_id: &str) -> Result<Settlement, CommandError> {
        let provider = self.provider()?;
        let intent: Option<Intent> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT {INTENT_COLUMNS} FROM payment_intent WHERE provider = ? AND track_id = ?"
        )))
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
        let provider = self.provider()?;
        let reopened = intent.state == "failed";
        if !(matches!(intent.state.as_str(), "created" | "redirected")
            || (reopened && self.settleable(&intent.id).await?))
        {
            return Ok(Settlement::AlreadySettled);
        }
        let Some(track_id) = intent.track_id.as_deref() else {
            return Ok(Settlement::Pending);
        };
        let purpose = Purpose::parse(&intent.purpose).ok_or_else(|| {
            CommandError::Other(anyhow::anyhow!("unknown intent purpose {}", intent.purpose))
        })?;
        // Asked before the gateway: `verify` takes the money for good, so with
        // nothing to grant it the intent stays open and unsettled.
        let (wallet, purchases) = match purpose {
            Purpose::Topup => (self.wallet.get(), None),
            Purpose::Purchase => (None, self.purchases.get()),
        };
        if wallet.is_none() && purchases.is_none() {
            return Ok(Settlement::Pending);
        }
        let verified = match provider.verify(track_id).await {
            Ok(v) => v,
            // Still not paid: a reopened intent stays as it is (no new event).
            Err(PaymentError::NotPaid | PaymentError::UnknownTrack) if reopened => {
                return Ok(Settlement::NotPaid);
            }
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
        if let Some(order) = verified.order_id.as_deref()
            && order != intent.reference
        {
            // The gateway's record is for another order: never grant on it.
            let closed = self
                .close(
                    ctx,
                    &intent.id,
                    "failed",
                    "payment_intent.order_mismatch",
                    None,
                )
                .await?;
            return Ok(if closed {
                Settlement::OrderMismatch
            } else {
                Settlement::AlreadySettled
            });
        }
        // One transaction: the guarded state change, the wallet credit (or
        // the purchase's grant) and
        // the event commit together or not at all. The guard is taken first,
        // under SQLite's write lock, so a racing callback finds the intent
        // settled and credits nothing.
        let now = to_db(ctx.clock.now());
        let mut tx = crate::db::begin_write_in(&self.pool).await.map_err(db)?;
        let done = sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE payment_intent
             SET state = 'verified', verified_at = ?, ref_number = ?, card_mask = ?
             WHERE id = ? AND {SETTLEABLE}"
        )))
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
        let granted = match (wallet, purchases) {
            (Some(w), _) => {
                w.topup_tx(&mut tx, ctx, intent.amount_rial, &intent.reference)
                    .await
            }
            (None, Some(p)) => p.grant_tx(&mut tx, ctx, &intent.id, &verified).await,
            (None, None) => unreachable!("an intent with nothing attached returned above"),
        };
        if let Err(e) = granted {
            // The money is taken and nothing is granted yet: say so.
            // The kind only: an error's text may hold the amount.
            let kind = kind_of(&e);
            tracing::warn!(intent = %intent.id, kind, "a paid intent was not granted");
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
                    "purpose": purpose.as_str(),
                })),
                changed: Some(vec!["state".into()]),
            },
        )
        .await?;
        tx.commit().await.map_err(db)?;
        Ok(Settlement::Credited)
    }

    /// Whether the intent may still be settled (see [`SETTLEABLE`]).
    async fn settleable(&self, id: &str) -> Result<bool, CommandError> {
        let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT COUNT(*) FROM payment_intent WHERE id = ? AND {SETTLEABLE}"
        )))
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(db)?;
        Ok(n > 0)
    }

    /// Moves a settleable intent (open, or reopenable `not_paid`) to
    /// `state`; false if it no longer was.
    async fn close(
        &self,
        ctx: &Ctx,
        id: &str,
        state: &str,
        event: &str,
        extra: Option<serde_json::Value>,
    ) -> Result<bool, CommandError> {
        let mut tx = crate::db::begin_write_in(&self.pool).await.map_err(db)?;
        let done = sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE payment_intent SET state = ? WHERE id = ? AND {SETTLEABLE}"
        )))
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
        let provider = self.provider()?;
        let cutoff = to_db(ctx.clock.now() - stale_after);
        let stale: Vec<Intent> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT {INTENT_COLUMNS} FROM payment_intent
             WHERE state IN ('created', 'redirected') AND at < ? AND provider = ?
             ORDER BY at LIMIT 100"
        )))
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
                    Settlement::NotPaid
                    | Settlement::AmountMismatch
                    | Settlement::OrderMismatch => r.failed += 1,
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
        self.recheck_not_paid(ctx, &cutoff, &mut r).await?;
        Ok(r)
    }

    /// Intents closed `not_paid` (#158) between `REOPEN_HOURS` ago and
    /// `cutoff` are asked about once more: paid since → settled (granted at
    /// most once); still waiting → left for the next pass; cancelled, failed,
    /// unknown or older than the window → [`NOT_PAID_FINAL`], never asked again.
    async fn recheck_not_paid(
        &self,
        ctx: &Ctx,
        cutoff: &str,
        r: &mut Reconciled,
    ) -> Result<(), CommandError> {
        let provider = self.provider()?;
        let oldest = to_db(ctx.clock.now() - chrono::Duration::hours(REOPEN_HOURS));
        let reopen: Vec<Intent> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT {INTENT_COLUMNS} FROM payment_intent
             WHERE state = 'failed' AND at < ? AND provider = ? AND {SETTLEABLE}
             ORDER BY at LIMIT 100"
        )))
        .bind(cutoff)
        .bind(provider.id())
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;
        for intent in reopen {
            let answer = match intent.track_id.as_deref() {
                _ if intent.at < oldest => None,
                None => None,
                Some(t) => match provider.inquire(t).await {
                    Ok(a) => Some(a),
                    Err(PaymentError::UnknownTrack) => None,
                    Err(_) => {
                        r.retry += 1;
                        continue;
                    }
                },
            };
            match answer {
                Some(crate::capability::Inquiry::Paid(_))
                | Some(crate::capability::Inquiry::Verified(_)) => {
                    match self.settle_intent(ctx, &intent).await? {
                        Settlement::Credited => r.credited += 1,
                        Settlement::AmountMismatch | Settlement::OrderMismatch => r.failed += 1,
                        Settlement::Pending => r.retry += 1,
                        Settlement::NotPaid | Settlement::AlreadySettled | Settlement::Unknown => {}
                    }
                }
                Some(crate::capability::Inquiry::Pending) => {}
                Some(crate::capability::Inquiry::Failed(_)) | None => {
                    self.close(ctx, &intent.id, "failed", NOT_PAID_FINAL, None)
                        .await?;
                }
            }
        }
        Ok(())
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

/// `payment.reconcile`: one pass of [`Payments::reconcile`] over intents
/// open longer than `stale_after`. Run by the kernel's `payment.reconcile`
/// job; does nothing without a gateway. Returns its counts.
pub struct Reconcile {
    payments: Payments,
    stale_after: chrono::Duration,
}

impl Reconcile {
    pub fn new(payments: Payments, stale_after: chrono::Duration) -> Reconcile {
        Reconcile {
            payments,
            stale_after,
        }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReconcileInput {}

#[async_trait]
impl Command for Reconcile {
    const NAME: &'static str = "payment.reconcile";
    const CALLERS: &'static [crate::command::Caller] = crate::command::Caller::JOBS;
    const DESCRIPTION: &'static str =
        "Ask the gateway about payments left open and settle or expire them.";
    const PERMISSION: &'static str = "payment:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ReconcileInput;
    type Output = serde_json::Value;

    async fn execute(
        &self,
        ctx: &Ctx,
        _input: ReconcileInput,
    ) -> Result<serde_json::Value, CommandError> {
        // Purchases need only the gateway; top-ups without a wallet stay open.
        if !self.payments.has_provider() {
            return Ok(json!({}));
        }
        let r = self.payments.reconcile(ctx, self.stale_after).await?;
        Ok(
            json!({ "credited": r.credited, "failed": r.failed, "expired": r.expired,
                   "retry": r.retry }),
        )
    }
}
