//! Plans and end-user purchases (#92) against the fake gateway: checkout,
//! verify-and-grant in one transaction, idempotent callbacks, mismatches,
//! receipts, refunds, expiry and the entitlement query.

use chrono::{DateTime, Duration, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::capability::{FakePayments, PaymentProvider};
use karb_core::clock::FixedClock;
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::ids::UuidV7;
use karb_core::payment::{FakeWallet, Payments, Purpose, Settlement};
use karb_core::policy::RolePolicy;
use karb_plans::{self as plans, PurchaseStatus, RefundPurchase, SavePlan, quota};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::Ordering;

struct T {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    gateway: Arc<FakePayments>,
    payments: Payments,
    commands: Commands,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let gateway = Arc::new(FakePayments::default());
    let payments = Payments::new(
        pool.clone(),
        Some(gateway.clone() as Arc<dyn PaymentProvider>),
        "https://site.example/pay/callback".parse().unwrap(),
    );
    assert!(payments.set_wallet(Arc::new(FakeWallet::new(pool.clone()))));
    assert!(payments.set_purchases(Arc::new(plans::PlanGrants)));
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(SavePlan::new(pool.clone()));
    commands.register(RefundPurchase::new(pool.clone()));
    T {
        _dir: dir,
        pool,
        gateway,
        payments,
        commands,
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

fn visitor_at(at: DateTime<Utc>) -> Ctx {
    ctx_at(Actor::visitor(vec![]), at)
}

fn system_at(at: DateTime<Utc>) -> Ctx {
    ctx_at(Actor::system(), at)
}

async fn save(t: &T, input: Value) -> Result<Value, CommandError> {
    t.commands
        .run(&ctx_at(owner(), t0()), "plans.save", input)
        .await
}

async fn pro(t: &T) -> Value {
    save(
        t,
        json!({"slug": "pro", "name": "حرفه‌ای", "price_rial": 1_500_000, "duration_days": 30,
               "quotas": {"storage_bytes": 10_000_000_000i64, "share_links": 50}}),
    )
    .await
    .unwrap()
}

async fn track_of(t: &T, purchase_id: &str) -> String {
    sqlx::query_scalar(
        "SELECT i.track_id FROM plan_purchase p JOIN payment_intent i ON i.id = p.intent_id
         WHERE p.id = ?",
    )
    .bind(purchase_id)
    .fetch_one(&t.pool)
    .await
    .unwrap()
}

async fn count(t: &T, sql: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
        .fetch_one(&t.pool)
        .await
        .unwrap()
}

/// Checkout + pay + callback at `at`; returns the purchase id.
async fn buy(t: &T, subject: &str, slug: &str, at: DateTime<Utc>) -> String {
    let start = plans::checkout(&t.payments, &t.pool, &visitor_at(at), subject, slug)
        .await
        .unwrap();
    let track = track_of(t, &start.purchase_id).await;
    t.gateway.pay(&track);
    assert_eq!(
        t.payments.settle(&system_at(at), &track).await.unwrap(),
        Settlement::Credited
    );
    start.purchase_id
}

#[tokio::test]
async fn purchase_verify_grants_once_with_a_receipt() {
    let t = setup().await;
    pro(&t).await;
    let start = plans::checkout(&t.payments, &t.pool, &visitor_at(t0()), "sub-1", "pro")
        .await
        .unwrap();
    assert!(start.redirect_url.starts_with("https://pay.invalid/start/"));
    let track = track_of(&t, &start.purchase_id).await;
    assert_eq!(
        t.payments.lookup(&track).await.unwrap().unwrap().purpose,
        Purpose::Purchase
    );
    let p = plans::purchase(&t.pool, &start.purchase_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(p.status, PurchaseStatus::Pending);
    assert_eq!(p.amount_rial, 1_500_000);
    assert!(
        plans::entitlements_for(&t.pool, "sub-1", t0())
            .await
            .unwrap()
            .is_empty()
    );

    t.gateway.pay(&track);
    let ctx = system_at(t0());
    assert_eq!(
        t.payments.settle(&ctx, &track).await.unwrap(),
        Settlement::Credited
    );
    // Replayed callbacks grant nothing more and never verify again.
    for _ in 0..3 {
        assert_eq!(
            t.payments.settle(&ctx, &track).await.unwrap(),
            Settlement::AlreadySettled
        );
    }
    assert_eq!(t.gateway.verifies.load(Ordering::SeqCst), 1);
    assert_eq!(count(&t, "SELECT COUNT(*) FROM entitlement").await, 1);

    let p = plans::purchase(&t.pool, &start.purchase_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(p.status, PurchaseStatus::Paid);
    assert_eq!(p.receipt_no, Some(1));
    assert_eq!(
        p.ref_number.as_deref(),
        Some(format!("ref-{track}").as_str())
    );
    assert_eq!(p.expires_at.as_deref(), Some("2027-01-06T10:00:00.000Z"));

    let e = plans::entitlements_for(&t.pool, "sub-1", t0())
        .await
        .unwrap();
    assert_eq!(e.items.len(), 1);
    assert_eq!(e.quota(quota::STORAGE_BYTES), Some(10_000_000_000));
    assert_eq!(e.quota(quota::SHARE_LINKS), Some(50));
    assert_eq!(e.quota(quota::MAX_FILE_BYTES), None);
    // Another subject holds nothing.
    assert!(
        plans::entitlements_for(&t.pool, "sub-2", t0())
            .await
            .unwrap()
            .is_empty()
    );
    // Paid purchase awaits the e-invoice adapter.
    assert_eq!(plans::einvoice_pending(&t.pool, 10).await.unwrap().len(), 1);
    // The wallet was not touched: end-user money is not wallet credit.
    assert_eq!(count(&t, "SELECT COUNT(*) FROM ledger_entry").await, 0);
    // The event log never carries the subject.
    let events: Vec<String> = sqlx::query_scalar(
        "SELECT COALESCE(after, '') FROM event_log WHERE entity_type IN
         ('plan_purchase', 'entitlement', 'payment_intent')",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert!(events.len() >= 4);
    assert!(events.iter().all(|e| !e.contains("sub-1")), "{events:?}");
}

#[tokio::test]
async fn concurrent_double_verify_grants_once() {
    let t = setup().await;
    pro(&t).await;
    let start = plans::checkout(&t.payments, &t.pool, &visitor_at(t0()), "sub-1", "pro")
        .await
        .unwrap();
    let track = track_of(&t, &start.purchase_id).await;
    t.gateway.pay(&track);
    let ctx = system_at(t0());
    let later = system_at(t0() + Duration::hours(1));
    let (a, b, c) = tokio::join!(
        t.payments.settle(&ctx, &track),
        t.payments.settle(&ctx, &track),
        t.payments.reconcile(&later, Duration::minutes(15)),
    );
    let got = [a.unwrap(), b.unwrap()];
    let reconciled = c.unwrap().credited;
    let credited = got.iter().filter(|s| **s == Settlement::Credited).count() as u32;
    assert_eq!(credited + reconciled, 1, "{got:?} reconciled={reconciled}");
    assert_eq!(count(&t, "SELECT COUNT(*) FROM entitlement").await, 1);
    assert_eq!(
        count(
            &t,
            "SELECT COUNT(*) FROM event_log WHERE event = 'entitlement.granted'"
        )
        .await,
        1
    );
}

#[tokio::test]
async fn amount_and_order_mismatches_grant_nothing() {
    let t = setup().await;
    pro(&t).await;
    let ctx = system_at(t0());
    let a = plans::checkout(&t.payments, &t.pool, &visitor_at(t0()), "sub-1", "pro")
        .await
        .unwrap();
    let ta = track_of(&t, &a.purchase_id).await;
    t.gateway.pay_amount(&ta, 10_000);
    assert_eq!(
        t.payments.settle(&ctx, &ta).await.unwrap(),
        Settlement::AmountMismatch
    );
    let b = plans::checkout(&t.payments, &t.pool, &visitor_at(t0()), "sub-1", "pro")
        .await
        .unwrap();
    let tb = track_of(&t, &b.purchase_id).await;
    t.gateway.pay(&tb);
    t.gateway.set_order(&tb, "purchase:someone-else");
    assert_eq!(
        t.payments.settle(&ctx, &tb).await.unwrap(),
        Settlement::OrderMismatch
    );
    assert_eq!(Settlement::OrderMismatch.status(), "mismatch");
    // And neither is settled later by a replay.
    t.gateway
        .set_order(&tb, &format!("purchase:{}", b.purchase_id));
    assert_eq!(
        t.payments.settle(&ctx, &tb).await.unwrap(),
        Settlement::AlreadySettled
    );
    for id in [&a.purchase_id, &b.purchase_id] {
        let p = plans::purchase(&t.pool, id).await.unwrap().unwrap();
        assert_eq!(p.status, PurchaseStatus::Failed);
        assert_eq!(p.receipt_no, None);
    }
    assert_eq!(count(&t, "SELECT COUNT(*) FROM entitlement").await, 0);
}

#[tokio::test]
async fn unpaid_purchases_fail_or_expire() {
    let t = setup().await;
    pro(&t).await;
    let a = plans::checkout(&t.payments, &t.pool, &visitor_at(t0()), "s", "pro")
        .await
        .unwrap();
    let ta = track_of(&t, &a.purchase_id).await;
    assert_eq!(
        t.payments.settle(&system_at(t0()), &ta).await.unwrap(),
        Settlement::NotPaid
    );
    let b = plans::checkout(&t.payments, &t.pool, &visitor_at(t0()), "s", "pro")
        .await
        .unwrap();
    let r = t
        .payments
        .reconcile(&system_at(t0() + Duration::hours(1)), Duration::minutes(15))
        .await
        .unwrap();
    assert_eq!(r.expired, 1);
    let status = |id: String| {
        let pool = t.pool.clone();
        async move { plans::purchase(&pool, &id).await.unwrap().unwrap().status }
    };
    assert_eq!(status(a.purchase_id).await, PurchaseStatus::Failed);
    assert_eq!(status(b.purchase_id).await, PurchaseStatus::Expired);
}

#[tokio::test]
async fn a_paid_payment_left_open_is_granted_by_reconcile() {
    let t = setup().await;
    pro(&t).await;
    let a = plans::checkout(&t.payments, &t.pool, &visitor_at(t0()), "s", "pro")
        .await
        .unwrap();
    t.gateway.pay(&track_of(&t, &a.purchase_id).await);
    let r = t
        .payments
        .reconcile(&system_at(t0() + Duration::hours(1)), Duration::minutes(15))
        .await
        .unwrap();
    assert_eq!(r.credited, 1);
    assert_eq!(
        plans::purchase(&t.pool, &a.purchase_id)
            .await
            .unwrap()
            .unwrap()
            .status,
        PurchaseStatus::Paid
    );
}

#[tokio::test]
async fn entitlements_expire_and_renewals_extend() {
    let t = setup().await;
    pro(&t).await;
    buy(&t, "s", "pro", t0()).await;
    // Renewed ten days in: the new one starts when the first ends.
    let second = buy(&t, "s", "pro", t0() + Duration::days(10)).await;
    let p = plans::purchase(&t.pool, &second).await.unwrap().unwrap();
    assert_eq!(p.starts_at.as_deref(), Some("2027-01-06T10:00:00.000Z"));
    assert_eq!(p.expires_at.as_deref(), Some("2027-02-05T10:00:00.000Z"));
    assert_eq!(p.receipt_no, Some(2));
    let at = |d: i64| t0() + Duration::days(d);
    let held = |d: i64| {
        let pool = t.pool.clone();
        async move {
            plans::entitlements_for(&pool, "s", at(d))
                .await
                .unwrap()
                .items
                .len()
        }
    };
    assert_eq!(held(0).await, 1);
    assert_eq!(held(29).await, 1);
    assert_eq!(held(31).await, 1);
    assert_eq!(held(59).await, 1);
    assert_eq!(held(61).await, 0);
}

#[tokio::test]
async fn refunds_are_recorded_once_and_revoke() {
    let t = setup().await;
    pro(&t).await;
    let id = buy(&t, "s", "pro", t0()).await;
    let owner_ctx = ctx_at(owner(), t0() + Duration::days(1));
    let refund = |amount: i64| {
        t.commands.run(
            &owner_ctx,
            "plans.refund",
            json!({"purchase_id": id, "amount_rial": amount, "note": "بازگشت از درگاه"}),
        )
    };
    match refund(2_000_000).await {
        Err(CommandError::Invalid(e)) => assert_eq!(e.codes["/amount_rial"], "maximum"),
        other => panic!("{other:?}"),
    }
    let out = refund(1_500_000).await.unwrap();
    assert_eq!(out["status"], "refunded");
    assert_eq!(out["refund_rial"], 1_500_000);
    match refund(1_000).await {
        Err(CommandError::Invalid(e)) => assert_eq!(e.codes[""], "refunded"),
        other => panic!("{other:?}"),
    }
    assert!(
        plans::entitlements_for(&t.pool, "s", t0() + Duration::days(2))
            .await
            .unwrap()
            .is_empty()
    );
    // A refunded purchase leaves the e-invoice queue.
    assert!(
        plans::einvoice_pending(&t.pool, 10)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn refund_needs_a_paid_purchase_and_never_an_agent() {
    let t = setup().await;
    pro(&t).await;
    let a = plans::checkout(&t.payments, &t.pool, &visitor_at(t0()), "s", "pro")
        .await
        .unwrap();
    let r = t
        .commands
        .run(
            &ctx_at(owner(), t0()),
            "plans.refund",
            json!({"purchase_id": a.purchase_id, "amount_rial": 10_000}),
        )
        .await;
    assert!(matches!(r, Err(CommandError::Invalid(ref e)) if e.codes[""] == "not_paid"));
    let agent = Actor::agent_for(&owner());
    for (name, input) in [
        (
            "plans.refund",
            json!({"purchase_id": a.purchase_id, "amount_rial": 10_000}),
        ),
        (
            "plans.save",
            json!({"slug": "x", "name": "x", "price_rial": 100_000, "duration_days": 1}),
        ),
    ] {
        let r = t
            .commands
            .run(&ctx_at(agent.clone(), t0()), name, input)
            .await;
        assert!(
            matches!(r, Err(CommandError::Forbidden { .. })),
            "{name}: {r:?}"
        );
    }
}

#[tokio::test]
async fn plan_validation_edit_and_archive() {
    let t = setup().await;
    let bad = save(
        &t,
        json!({"slug": "Pro!", "name": "", "price_rial": 15_005, "duration_days": 0,
               "quotas": {"Bad Key": 1, "storage_bytes": -1}}),
    )
    .await;
    match bad {
        Err(CommandError::Invalid(e)) => {
            for k in [
                "/slug",
                "/name",
                "/price_rial",
                "/duration_days",
                "/quotas/Bad Key",
            ] {
                assert!(e.codes.contains_key(k), "{k}: {e:?}");
            }
            assert_eq!(e.codes["/quotas/storage_bytes"], "minimum");
            assert_eq!(e.codes["/price_rial"], "multipleOf");
        }
        other => panic!("{other:?}"),
    }
    let plan = pro(&t).await;
    // Same slug again is refused.
    let dup = save(
        &t,
        json!({"slug": "pro", "name": "x", "price_rial": 100_000, "duration_days": 1}),
    )
    .await;
    assert!(matches!(dup, Err(CommandError::Invalid(ref e)) if e.codes["/slug"] == "taken"));

    // A purchase snapshots the plan: a later price edit does not change it.
    let bought = buy(&t, "s", "pro", t0()).await;
    let edit = json!({"id": plan["id"], "version": 1, "slug": "pro", "name": "حرفه‌ای",
                      "price_rial": 2_000_000, "duration_days": 30, "active": false,
                      "quotas": {"storage_bytes": 10_000_000_000i64, "share_links": 50}});
    let saved = save(&t, edit.clone()).await.unwrap();
    assert_eq!(saved["version"], 2);
    assert_eq!(saved["active"], false);
    // A stale version conflicts.
    assert!(matches!(
        save(&t, edit).await,
        Err(CommandError::EntityConflict { current: 2 })
    ));
    let p = plans::purchase(&t.pool, &bought).await.unwrap().unwrap();
    assert_eq!(p.amount_rial, 1_500_000);
    // Archived: not listed, not sold.
    assert!(plans::list_plans(&t.pool, false).await.unwrap().is_empty());
    assert_eq!(plans::list_plans(&t.pool, true).await.unwrap().len(), 1);
    let r = plans::checkout(&t.payments, &t.pool, &visitor_at(t0()), "s", "pro").await;
    assert!(matches!(r, Err(CommandError::NotFound(_))));
    let changed: String = sqlx::query_scalar(
        "SELECT changed FROM event_log WHERE event = 'plan.updated' ORDER BY seq DESC LIMIT 1",
    )
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(changed, r#"["active","price_rial"]"#);
}

#[tokio::test]
async fn checkout_without_a_gateway_or_subject_is_refused() {
    let t = setup().await;
    pro(&t).await;
    let r = plans::checkout(&t.payments, &t.pool, &visitor_at(t0()), "  ", "pro").await;
    assert!(matches!(r, Err(CommandError::Invalid(_))));
    let none = Payments::new(
        t.pool.clone(),
        None,
        "https://site.example/pay/callback".parse().unwrap(),
    );
    let r = plans::checkout(&none, &t.pool, &visitor_at(t0()), "s", "pro").await;
    assert!(matches!(r, Err(CommandError::CapabilityMissing(_))));
    assert_eq!(count(&t, "SELECT COUNT(*) FROM plan_purchase").await, 0);
    // A refused gateway request fails the purchase; nothing is left open.
    t.gateway.down.store(true, Ordering::SeqCst);
    let r = plans::checkout(&t.payments, &t.pool, &visitor_at(t0()), "s", "pro").await;
    assert!(matches!(r, Err(CommandError::PaymentUnavailable)));
    let all = plans::purchases(&t.pool, None, false, 10).await.unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].status, PurchaseStatus::Failed);
    assert!(
        plans::purchases(&t.pool, None, true, 10)
            .await
            .unwrap()
            .is_empty()
    );
}

/// Plans are priced in whole rials: on a site whose currency is not rial the
/// checkout is closed before the gateway is asked (ADR 0609, M3b).
#[tokio::test]
async fn a_checkout_is_closed_on_a_site_that_is_not_rial() {
    let t = setup().await;
    pro(&t).await;
    sqlx::query(r#"INSERT INTO settings ("group", value, version) VALUES ('currency', '{"code":"EUR"}', 1)"#)
        .execute(&t.pool)
        .await
        .unwrap();
    let r = plans::checkout(&t.payments, &t.pool, &visitor_at(t0()), "sub-1", "pro").await;
    let err = format!("{:?}", r.unwrap_err());
    assert!(err.contains("currency_closed"), "{err}");
    assert_eq!(count(&t, "SELECT COUNT(*) FROM plan_purchase").await, 0);
}

/// With nothing attached to grant it, a purchase is not begun, and one already
/// paid stays open until something is.
#[tokio::test]
async fn a_purchase_with_nothing_to_grant_it_is_not_begun_and_stays_open() {
    let t = setup().await;
    pro(&t).await;
    let start = plans::checkout(&t.payments, &t.pool, &visitor_at(t0()), "sub-1", "pro")
        .await
        .unwrap();
    let track = track_of(&t, &start.purchase_id).await;
    t.gateway.pay(&track);
    let without = Payments::new(
        t.pool.clone(),
        Some(t.gateway.clone() as Arc<dyn PaymentProvider>),
        "https://site.example/pay/callback".parse().unwrap(),
    );
    let r = plans::checkout(&without, &t.pool, &visitor_at(t0()), "sub-2", "pro").await;
    assert!(matches!(r, Err(CommandError::CapabilityMissing(_))));
    assert_eq!(count(&t, "SELECT COUNT(*) FROM plan_purchase").await, 1);
    let settled = without.settle(&system_at(t0()), &track).await.unwrap();
    assert_eq!(settled, Settlement::Pending);
    // Nor is the gateway asked to take the money.
    assert_eq!(t.gateway.verifies.load(Ordering::SeqCst), 0);
    let held = plans::entitlements_for(&t.pool, "sub-1", t0())
        .await
        .unwrap();
    assert!(held.is_empty());
    let later = t.payments.settle(&system_at(t0()), &track).await.unwrap();
    assert_eq!(later, Settlement::Credited);
    assert_eq!(t.gateway.verifies.load(Ordering::SeqCst), 1);
    let held = plans::entitlements_for(&t.pool, "sub-1", t0())
        .await
        .unwrap();
    assert_eq!(held.items.len(), 1);
}
