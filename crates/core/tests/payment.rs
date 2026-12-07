//! Wallet top-up through a payment gateway (C4), against the fake gateway
//! and a fake wallet.

use chrono::{DateTime, Duration, Utc};
use ground_core::auth::{Actor, ActorKind};
use ground_core::capability::{FakePayments, PaymentProvider};
use ground_core::clock::FixedClock;
use ground_core::command::{CommandError, Commands};
use ground_core::ctx::Ctx;
use ground_core::db;
use ground_core::ids::UuidV7;
use ground_core::payment::{FakeWallet, Payments, Settlement, TopupRequest};
use ground_core::policy::RolePolicy;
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
        ground_core::eventlog::verify(&t.pool)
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
impl ground_core::payment::WalletSink for CreditsThenFails {
    async fn topup_tx(
        &self,
        tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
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
