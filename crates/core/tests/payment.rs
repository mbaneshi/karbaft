//! Wallet top-up through a payment gateway (C4), against the fake gateway
//! and a fake wallet.

use chrono::{DateTime, Duration, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::capability::{FakePayments, PaymentProvider};
use karb_core::clock::FixedClock;
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::ids::UuidV7;
use karb_core::payment::{FakeWallet, Payments, Settlement, TopupRequest};
use karb_core::policy::RolePolicy;
use serde_json::json;
use std::sync::Arc;
use std::sync::atomic::Ordering;

struct T {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    gateway: Arc<FakePayments>,
    wallet: Arc<FakeWallet>,
    payments: Payments,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let gateway = Arc::new(FakePayments::default());
    let wallet = Arc::new(FakeWallet::new(pool.clone()));
    let payments = Payments::new(
        pool.clone(),
        Some(gateway.clone() as Arc<dyn PaymentProvider>),
        "https://site.example/pay/callback".parse().unwrap(),
    );
    assert!(payments.set_wallet(wallet.clone()));
    T {
        _dir: dir,
        pool,
        gateway,
        wallet,
        payments,
    }
}

fn t0() -> DateTime<Utc> {
    "2026-12-07T10:00:00Z".parse().unwrap()
}

fn owner() -> Actor {
    Actor {
        sub: "u1".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    }
}

fn ctx_at(actor: Actor, at: DateTime<Utc>) -> Ctx {
    Ctx {
        lang: None,
        actor,
        clock: Arc::new(FixedClock(at)),
        ids: Arc::new(UuidV7),
        cause: None,
    }
}

fn system_at(at: DateTime<Utc>) -> Ctx {
    ctx_at(Actor::system(), at)
}

async fn state_of(pool: &sqlx::SqlitePool, track: &str) -> String {
    sqlx::query_scalar("SELECT state FROM payment_intent WHERE track_id = ?")
        .bind(track)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn full_flow_request_pay_callback_credits_once() {
    let t = setup().await;
    let start = t
        .payments
        .request(&ctx_at(owner(), t0()), 250_000)
        .await
        .unwrap();
    assert!(start.redirect_url.contains(&start.track_id));
    assert_eq!(state_of(&t.pool, &start.track_id).await, "redirected");

    t.gateway.pay(&start.track_id);
    let s = t
        .payments
        .settle(&system_at(t0()), &start.track_id)
        .await
        .unwrap();
    assert_eq!(s, Settlement::Credited);
    assert_eq!(t.wallet.balance().await, 250_000);
    assert_eq!(state_of(&t.pool, &start.track_id).await, "verified");
    let (rn, mask): (Option<String>, Option<String>) =
        sqlx::query_as("SELECT ref_number, card_mask FROM payment_intent WHERE track_id = ?")
            .bind(&start.track_id)
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert!(rn.is_some() && mask.is_some());

    // The card mask never reaches the event log.
    let logged: Vec<String> = sqlx::query_scalar(
        "SELECT COALESCE(after, '') FROM event_log WHERE entity_type = 'payment_intent'",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert!(logged.iter().all(|a| !a.contains("****")), "{logged:?}");
    assert!(
        karb_core::eventlog::verify(&t.pool)
            .await
            .unwrap()
            .first_bad_seq
            .is_none()
    );
}

#[tokio::test]
async fn replayed_callback_credits_once() {
    let t = setup().await;
    let start = t
        .payments
        .request(&ctx_at(owner(), t0()), 100_000)
        .await
        .unwrap();
    t.gateway.pay(&start.track_id);
    let ctx = system_at(t0());
    assert_eq!(
        t.payments.settle(&ctx, &start.track_id).await.unwrap(),
        Settlement::Credited
    );
    for _ in 0..3 {
        assert_eq!(
            t.payments.settle(&ctx, &start.track_id).await.unwrap(),
            Settlement::AlreadySettled
        );
    }
    assert_eq!(t.wallet.balance().await, 100_000);
    assert_eq!(t.wallet.credits().await, 1);
    // A settled intent is never verified again with the gateway.
    assert_eq!(t.gateway.verifies.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn concurrent_callbacks_credit_once() {
    let t = setup().await;
    let start = t
        .payments
        .request(&ctx_at(owner(), t0()), 100_000)
        .await
        .unwrap();
    t.gateway.pay(&start.track_id);
    let ctx = system_at(t0());
    let (a, b) = tokio::join!(
        t.payments.settle(&ctx, &start.track_id),
        t.payments.settle(&ctx, &start.track_id)
    );
    let mut got = [a.unwrap(), b.unwrap()];
    got.sort_by_key(|s| *s as u8);
    assert!(got.contains(&Settlement::Credited));
    assert_eq!(t.wallet.balance().await, 100_000);
    assert_eq!(t.wallet.credits().await, 1);
}

#[tokio::test]
async fn amount_mismatch_is_rejected() {
    let t = setup().await;
    let start = t
        .payments
        .request(&ctx_at(owner(), t0()), 100_000)
        .await
        .unwrap();
    t.gateway.pay_amount(&start.track_id, 10_000);
    let s = t
        .payments
        .settle(&system_at(t0()), &start.track_id)
        .await
        .unwrap();
    assert_eq!(s, Settlement::AmountMismatch);
    assert_eq!(t.wallet.balance().await, 0);
    assert_eq!(state_of(&t.pool, &start.track_id).await, "failed");
}

#[tokio::test]
async fn failed_verify_leaves_balance_unchanged() {
    let t = setup().await;
    let start = t
        .payments
        .request(&ctx_at(owner(), t0()), 100_000)
        .await
        .unwrap();
    // Not paid: the gateway refuses verify.
    let s = t
        .payments
        .settle(&system_at(t0()), &start.track_id)
        .await
        .unwrap();
    assert_eq!(s, Settlement::NotPaid);
    assert_eq!(t.wallet.balance().await, 0);
    assert_eq!(state_of(&t.pool, &start.track_id).await, "failed");

    // Gateway down: nothing credited, the intent stays open for reconcile.
    let other = t
        .payments
        .request(&ctx_at(owner(), t0()), 100_000)
        .await
        .unwrap();
    t.gateway.pay(&other.track_id);
    t.gateway.down.store(true, Ordering::SeqCst);
    let s = t
        .payments
        .settle(&system_at(t0()), &other.track_id)
        .await
        .unwrap();
    assert_eq!(s, Settlement::Pending);
    assert_eq!(t.wallet.balance().await, 0);
    assert_eq!(state_of(&t.pool, &other.track_id).await, "redirected");
}

#[tokio::test]
async fn wallet_failure_keeps_intent_open_and_a_retry_credits_once() {
    let t = setup().await;
    let start = t
        .payments
        .request(&ctx_at(owner(), t0()), 100_000)
        .await
        .unwrap();
    t.gateway.pay(&start.track_id);
    t.wallet.down.store(true, Ordering::SeqCst);
    let ctx = system_at(t0());
    assert_eq!(
        t.payments.settle(&ctx, &start.track_id).await.unwrap(),
        Settlement::Pending
    );
    assert_eq!(state_of(&t.pool, &start.track_id).await, "redirected");
    t.wallet.down.store(false, Ordering::SeqCst);
    // The gateway already verified it; verifying again is idempotent.
    assert_eq!(
        t.payments.settle(&ctx, &start.track_id).await.unwrap(),
        Settlement::Credited
    );
    assert_eq!(t.wallet.balance().await, 100_000);
}

#[tokio::test]
async fn unknown_track_is_reported() {
    let t = setup().await;
    let s = t.payments.settle(&system_at(t0()), "999999").await.unwrap();
    assert_eq!(s, Settlement::Unknown);
}

#[tokio::test]
async fn reconcile_expires_stale_and_settles_paid_intents() {
    let t = setup().await;
    let owner_ctx = ctx_at(owner(), t0());
    let unpaid = t.payments.request(&owner_ctx, 100_000).await.unwrap();
    let paid = t.payments.request(&owner_ctx, 200_000).await.unwrap();
    t.gateway.pay(&paid.track_id);
    let fresh = t
        .payments
        .request(&ctx_at(owner(), t0() + Duration::minutes(10)), 300_000)
        .await
        .unwrap();

    let later = system_at(t0() + Duration::minutes(16));
    let r = t
        .payments
        .reconcile(&later, Duration::minutes(15))
        .await
        .unwrap();
    assert_eq!((r.credited, r.expired, r.failed, r.retry), (1, 1, 0, 0));
    assert_eq!(state_of(&t.pool, &unpaid.track_id).await, "expired");
    assert_eq!(state_of(&t.pool, &paid.track_id).await, "verified");
    assert_eq!(state_of(&t.pool, &fresh.track_id).await, "redirected");
    assert_eq!(t.wallet.balance().await, 200_000);

    // A late callback for an expired intent changes nothing.
    t.gateway.pay(&unpaid.track_id);
    assert_eq!(
        t.payments.settle(&later, &unpaid.track_id).await.unwrap(),
        Settlement::AlreadySettled
    );
    assert_eq!(t.wallet.balance().await, 200_000);

    // A second pass finds nothing stale.
    let r = t
        .payments
        .reconcile(&later, Duration::minutes(15))
        .await
        .unwrap();
    assert_eq!((r.credited, r.expired), (0, 0));
}

#[tokio::test]
async fn reconcile_leaves_intents_open_while_gateway_is_down() {
    let t = setup().await;
    let a = t
        .payments
        .request(&ctx_at(owner(), t0()), 100_000)
        .await
        .unwrap();
    t.gateway.down.store(true, Ordering::SeqCst);
    let later = system_at(t0() + Duration::minutes(16));
    let r = t
        .payments
        .reconcile(&later, Duration::minutes(15))
        .await
        .unwrap();
    assert_eq!(r.retry, 1);
    assert_eq!(state_of(&t.pool, &a.track_id).await, "redirected");
}

#[tokio::test]
async fn request_enforces_bounds_and_capabilities() {
    let t = setup().await;
    let ctx = ctx_at(owner(), t0());
    for bad in [0, -5, 9_999, 500_000_001] {
        assert!(
            matches!(
                t.payments.request(&ctx, bad).await,
                Err(CommandError::Invalid(_))
            ),
            "{bad}"
        );
    }
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM payment_intent")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);

    let no_wallet = Payments::new(
        t.pool.clone(),
        Some(t.gateway.clone() as Arc<dyn PaymentProvider>),
        "https://site.example/pay/callback".parse().unwrap(),
    );
    assert!(matches!(
        no_wallet.request(&ctx, 100_000).await,
        Err(CommandError::CapabilityMissing(c)) if c == "wallet"
    ));
    let no_gateway = Payments::new(
        t.pool.clone(),
        None,
        "https://site.example/pay/callback".parse().unwrap(),
    );
    assert!(matches!(
        no_gateway.request(&ctx, 100_000).await,
        Err(CommandError::CapabilityMissing(c)) if c == "payments"
    ));
}

#[tokio::test]
async fn gateway_down_on_request_fails_the_intent() {
    let t = setup().await;
    t.gateway.down.store(true, Ordering::SeqCst);
    let r = t.payments.request(&ctx_at(owner(), t0()), 100_000).await;
    assert!(matches!(r, Err(CommandError::PaymentUnavailable)));
    let state: String = sqlx::query_scalar("SELECT state FROM payment_intent")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(state, "failed");
}

#[tokio::test]
async fn agent_actor_is_denied_topup() {
    let t = setup().await;
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(TopupRequest::new(t.payments.clone()));
    let agent = Actor::agent_for(&owner());
    let r = commands
        .run(
            &ctx_at(agent.clone(), t0()),
            "wallet.topup_request",
            json!({"amount_rial": 100_000}),
        )
        .await;
    assert!(matches!(r, Err(CommandError::Forbidden { .. })), "{r:?}");
    assert!(commands.list_for(&agent).as_array().unwrap().is_empty());

    // A visitor is refused too; the owner gets a redirect.
    let visitor = Actor::visitor(vec!["*:*".into()]);
    assert!(matches!(
        commands
            .run(
                &ctx_at(visitor, t0()),
                "wallet.topup_request",
                json!({"amount_rial": 100_000})
            )
            .await,
        Err(CommandError::Forbidden { .. })
    ));
    let out = commands
        .run(
            &ctx_at(owner(), t0()),
            "wallet.topup_request",
            json!({"amount_rial": 100_000}),
        )
        .await
        .unwrap();
    assert!(
        out["redirect_url"]
            .as_str()
            .unwrap()
            .starts_with("https://")
    );
    assert_eq!(t.wallet.balance().await, 0);
}

/// Credits through the fake, then fails: the whole settlement must roll back.
struct CreditsThenFails(FakeWallet);

#[async_trait::async_trait]
impl karb_core::payment::WalletSink for CreditsThenFails {
    async fn topup_tx(
        &self,
        tx: &mut sqlx::SqliteConnection,
        ctx: &Ctx,
        amount_rial: i64,
        reference: &str,
    ) -> anyhow::Result<()> {
        self.0.topup_tx(tx, ctx, amount_rial, reference).await?;
        anyhow::bail!("failed after crediting")
    }
}

#[tokio::test]
async fn credit_and_intent_commit_together_or_not_at_all() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let gateway = Arc::new(FakePayments::default());
    let payments = Payments::new(
        pool.clone(),
        Some(gateway.clone() as Arc<dyn PaymentProvider>),
        "https://site.example/pay/callback".parse().unwrap(),
    );
    let probe = FakeWallet::new(pool.clone());
    assert!(payments.set_wallet(Arc::new(CreditsThenFails(FakeWallet::new(pool.clone())))));
    let start = payments
        .request(&ctx_at(owner(), t0()), 100_000)
        .await
        .unwrap();
    gateway.pay(&start.track_id);
    assert_eq!(
        payments
            .settle(&system_at(t0()), &start.track_id)
            .await
            .unwrap(),
        Settlement::Pending
    );
    assert_eq!(probe.balance().await, 0);
    assert_eq!(state_of(&pool, &start.track_id).await, "redirected");
}

// ------------------------------------------- #158: premature callbacks

async fn last_event(pool: &sqlx::SqlitePool, track: &str) -> String {
    sqlx::query_scalar(
        "SELECT e.event FROM event_log e JOIN payment_intent i ON i.id = e.entity_id
         WHERE e.entity_type = 'payment_intent' AND i.track_id = ?
         ORDER BY e.seq DESC LIMIT 1",
    )
    .bind(track)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn premature_callback_then_real_payment_credits_exactly_once() {
    let t = setup().await;
    let start = t
        .payments
        .request(&ctx_at(owner(), t0()), 100_000)
        .await
        .unwrap();
    let ctx = system_at(t0());
    // A callback before payment (forged, or the payer's early click):
    // the gateway says not paid, the intent closes as failed.
    assert_eq!(
        t.payments.settle(&ctx, &start.track_id).await.unwrap(),
        Settlement::NotPaid
    );
    assert_eq!(state_of(&t.pool, &start.track_id).await, "failed");
    // Asked again while still unpaid: still not paid, nothing new logged.
    assert_eq!(
        t.payments.settle(&ctx, &start.track_id).await.unwrap(),
        Settlement::NotPaid
    );
    assert_eq!(
        last_event(&t.pool, &start.track_id).await,
        "payment_intent.not_paid"
    );
    // The payer then really pays: the next callback credits it.
    t.gateway.pay(&start.track_id);
    assert_eq!(
        t.payments.settle(&ctx, &start.track_id).await.unwrap(),
        Settlement::Credited
    );
    assert_eq!(state_of(&t.pool, &start.track_id).await, "verified");
    assert_eq!(t.wallet.balance().await, 100_000);
    // Replays, and a reconcile pass, change nothing.
    for _ in 0..3 {
        assert_eq!(
            t.payments.settle(&ctx, &start.track_id).await.unwrap(),
            Settlement::AlreadySettled
        );
    }
    let r = t
        .payments
        .reconcile(
            &system_at(t0() + Duration::minutes(30)),
            Duration::minutes(15),
        )
        .await
        .unwrap();
    assert_eq!(r, Default::default());
    assert_eq!(t.wallet.balance().await, 100_000);
    assert!(
        karb_core::eventlog::verify(&t.pool)
            .await
            .unwrap()
            .first_bad_seq
            .is_none()
    );
}

#[tokio::test]
async fn a_mismatch_stays_terminal() {
    let t = setup().await;
    let start = t
        .payments
        .request(&ctx_at(owner(), t0()), 100_000)
        .await
        .unwrap();
    t.gateway.pay_amount(&start.track_id, 10_000);
    let ctx = system_at(t0());
    assert_eq!(
        t.payments.settle(&ctx, &start.track_id).await.unwrap(),
        Settlement::AmountMismatch
    );
    // Even if the gateway later reports the right amount, nothing is granted.
    t.gateway.pay(&start.track_id);
    assert_eq!(
        t.payments.settle(&ctx, &start.track_id).await.unwrap(),
        Settlement::AlreadySettled
    );
    let r = t
        .payments
        .reconcile(
            &system_at(t0() + Duration::minutes(30)),
            Duration::minutes(15),
        )
        .await
        .unwrap();
    assert_eq!(r, Default::default());
    assert_eq!(t.wallet.balance().await, 0);
    assert_eq!(state_of(&t.pool, &start.track_id).await, "failed");
}

#[tokio::test]
async fn duplicate_callbacks_after_a_reopen_credit_once() {
    let t = setup().await;
    let start = t
        .payments
        .request(&ctx_at(owner(), t0()), 100_000)
        .await
        .unwrap();
    let ctx = system_at(t0());
    assert_eq!(
        t.payments.settle(&ctx, &start.track_id).await.unwrap(),
        Settlement::NotPaid
    );
    t.gateway.pay(&start.track_id);
    let (a, b, c) = tokio::join!(
        t.payments.settle(&ctx, &start.track_id),
        t.payments.settle(&ctx, &start.track_id),
        t.payments.settle(&ctx, &start.track_id),
    );
    let outcomes = [a.unwrap(), b.unwrap(), c.unwrap()];
    assert_eq!(
        outcomes
            .iter()
            .filter(|s| **s == Settlement::Credited)
            .count(),
        1,
        "{outcomes:?}"
    );
    assert_eq!(t.wallet.balance().await, 100_000);
}

#[tokio::test]
async fn reconcile_picks_up_a_not_paid_intent_that_became_paid() {
    let t = setup().await;
    let owner_ctx = ctx_at(owner(), t0());
    let paid_later = t.payments.request(&owner_ctx, 100_000).await.unwrap();
    let cancelled = t.payments.request(&owner_ctx, 200_000).await.unwrap();
    let waiting = t.payments.request(&owner_ctx, 300_000).await.unwrap();
    let ctx = system_at(t0());
    for s in [&paid_later, &cancelled, &waiting] {
        assert_eq!(
            t.payments.settle(&ctx, &s.track_id).await.unwrap(),
            Settlement::NotPaid
        );
    }
    t.gateway.pay(&paid_later.track_id);
    t.gateway.cancel(&cancelled.track_id);

    // Not before the stale cutoff.
    let early = t
        .payments
        .reconcile(
            &system_at(t0() + Duration::minutes(5)),
            Duration::minutes(15),
        )
        .await
        .unwrap();
    assert_eq!(early, Default::default());

    let later = system_at(t0() + Duration::minutes(16));
    let r = t
        .payments
        .reconcile(&later, Duration::minutes(15))
        .await
        .unwrap();
    assert_eq!(r.credited, 1, "{r:?}");
    assert_eq!(state_of(&t.pool, &paid_later.track_id).await, "verified");
    assert_eq!(t.wallet.balance().await, 100_000);
    // Cancelled on the gateway: closed for good, never asked again.
    assert_eq!(
        last_event(&t.pool, &cancelled.track_id).await,
        "payment_intent.not_paid_final"
    );
    t.gateway.pay(&cancelled.track_id);
    assert_eq!(
        t.payments
            .settle(&later, &cancelled.track_id)
            .await
            .unwrap(),
        Settlement::AlreadySettled
    );
    // Still waiting on the gateway: left reopenable for the next pass.
    assert_eq!(
        last_event(&t.pool, &waiting.track_id).await,
        "payment_intent.not_paid"
    );
    // After the re-check window, it is closed for good.
    let r = t
        .payments
        .reconcile(
            &system_at(t0() + Duration::hours(25)),
            Duration::minutes(15),
        )
        .await
        .unwrap();
    assert_eq!(r.credited, 0);
    assert_eq!(
        last_event(&t.pool, &waiting.track_id).await,
        "payment_intent.not_paid_final"
    );
    assert_eq!(t.wallet.balance().await, 100_000);
}

/// The wallet counts whole rials: on a site whose currency is not rial a
/// top-up is closed before any gateway is asked (ADR 0609, M3b).
#[tokio::test]
async fn a_topup_is_closed_on_a_site_that_is_not_rial() {
    let t = setup().await;
    sqlx::query(r#"INSERT INTO settings ("group", value, version) VALUES ('currency', '{"code":"EUR"}', 1)"#)
        .execute(&t.pool)
        .await
        .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(TopupRequest::new(t.payments.clone()));
    let r = commands
        .run(
            &ctx_at(owner(), t0()),
            "wallet.topup_request",
            json!({"amount_rial": 100_000}),
        )
        .await;
    let err = format!("{:?}", r.unwrap_err());
    assert!(err.contains("currency_closed"), "{err}");
    assert_eq!(t.wallet.balance().await, 0);
}

/// A charge paid with no wallet attached: the money is not taken.
#[tokio::test]
async fn a_topup_with_no_wallet_is_not_verified_at_the_gateway() {
    let t = setup().await;
    let ctx = ctx_at(owner(), t0());
    let start = t.payments.request(&ctx, 500_000).await.unwrap();
    t.gateway.pay(&start.track_id);
    let without = Payments::new(
        t.pool.clone(),
        Some(t.gateway.clone() as Arc<dyn PaymentProvider>),
        "https://site.example/pay/callback".parse().unwrap(),
    );
    let settled = without
        .settle(&system_at(t0()), &start.track_id)
        .await
        .unwrap();
    assert_eq!(settled, Settlement::Pending);
    assert_eq!(t.gateway.verifies.load(Ordering::SeqCst), 0);
}
