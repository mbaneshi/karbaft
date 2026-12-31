use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::{Clock, FixedClock};
use karb_core::command::CommandError;
use karb_core::ctx::Ctx;
use karb_core::ids::UuidV7;
use karb_core::wallet::{
    self, HoldId, WalletCtx, WalletError, capture, hold, release, release_expired, topup,
};
use karb_core::{db, eventlog};
use std::sync::Arc;

struct T {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    T { _dir: dir, pool }
}

fn actor(kind: ActorKind, perms: &[&str]) -> Actor {
    Actor {
        sub: "a".into(),
        username: "a".into(),
        perms: perms.iter().map(|p| p.to_string()).collect(),
        kind,
    }
}

fn system() -> Ctx {
    Ctx::system(Actor::system())
}

fn agent() -> Ctx {
    Ctx::system(actor(ActorKind::Agent, &["*:*"]))
}

async fn balances(pool: &sqlx::SqlitePool) -> (i64, i64) {
    sqlx::query_as("SELECT balance_rial, held_rial FROM wallet WHERE id = 1")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn free_mode_never_blocks_and_charges_zero() {
    let t = setup().await;
    let ctx = agent();
    let w = WalletCtx::new(&t.pool, &ctx);
    let h = hold(&w, "ai", "r1", 1_000_000).await.unwrap();
    capture(&w, h, 999_999, "token", 1500.0, "avalai")
        .await
        .unwrap();
    let s = wallet::status(&t.pool).await.unwrap();
    assert_eq!(s.mode, "free");
    assert_eq!(s.balance_rial, 0);
    assert_eq!(s.totals[0].capability, "ai");
    assert_eq!(s.totals[0].spent_rial, 0);
    assert_eq!(s.totals[0].quantity, 1500.0);
    assert_eq!(s.totals[0].uses, 1);
}

#[tokio::test]
async fn topup_creates_the_wallet_and_is_idempotent_on_reference() {
    let t = setup().await;
    let ctx = system();
    let w = WalletCtx::new(&t.pool, &ctx);
    topup(&w, 100_000, "pay-1").await.unwrap();
    topup(&w, 100_000, "pay-1").await.unwrap();
    assert_eq!(balances(&t.pool).await, (100_000, 0));
    assert!(topup(&w, 5, "pay-1").await.is_err());
    topup(&w, 50_000, "pay-2").await.unwrap();
    assert_eq!(balances(&t.pool).await, (150_000, 0));
    assert!(topup(&w, 0, "pay-3").await.is_err());
    assert!(topup(&w, -1, "pay-3").await.is_err());
    assert_eq!(wallet::status(&t.pool).await.unwrap().mode, "prepaid");
}

#[tokio::test]
async fn hold_fails_with_insufficient_funds_and_reports_amounts() {
    let t = setup().await;
    let ctx = system();
    let w = WalletCtx::new(&t.pool, &ctx);
    topup(&w, 1000, "p").await.unwrap();
    hold(&w, "ai", "a", 700).await.unwrap();
    match hold(&w, "ai", "b", 400).await {
        Err(WalletError::InsufficientFunds {
            needed_rial,
            available_rial,
        }) => assert_eq!((needed_rial, available_rial), (400, 300)),
        other => panic!("{other:?}"),
    }
    assert_eq!(balances(&t.pool).await, (1000, 700));
}

#[tokio::test]
async fn hold_is_idempotent_on_reference() {
    let t = setup().await;
    let ctx = system();
    let w = WalletCtx::new(&t.pool, &ctx);
    topup(&w, 1000, "p").await.unwrap();
    let a = hold(&w, "ai", "same", 400).await.unwrap();
    let b = hold(&w, "ai", "same", 400).await.unwrap();
    assert_eq!(a, b);
    assert_eq!(balances(&t.pool).await, (1000, 400));
}

#[tokio::test]
async fn capture_takes_at_most_the_hold_and_excess_is_an_adjust() {
    let t = setup().await;
    let ctx = system();
    let w = WalletCtx::new(&t.pool, &ctx);
    topup(&w, 1000, "p").await.unwrap();
    let h = hold(&w, "ai", "h1", 300).await.unwrap();
    capture(&w, h, 200, "token", 10.0, "avalai").await.unwrap();
    assert_eq!(balances(&t.pool).await, (800, 0));
    // retry: no double charge
    capture(&w, h, 200, "token", 10.0, "avalai").await.unwrap();
    assert_eq!(balances(&t.pool).await, (800, 0));

    let h = hold(&w, "ai", "h2", 100).await.unwrap();
    capture(&w, h, 250, "token", 10.0, "avalai").await.unwrap();
    assert_eq!(balances(&t.pool).await, (550, 0));
    let entries = wallet::ledger(&t.pool, None, 10).await.unwrap();
    let cap = entries
        .iter()
        .find(|e| e.kind == "capture" && e.hold_id == Some(h.0))
        .unwrap();
    assert_eq!(cap.amount_rial, 100, "capture ≤ hold");
    let adj = entries.iter().find(|e| e.kind == "adjust").unwrap();
    assert_eq!(adj.amount_rial, 150);
    assert!(adj.note.as_deref().unwrap().contains("150"));

    // excess beyond the balance is noted, never charged into the negative
    let h = hold(&w, "ai", "h3", 500).await.unwrap();
    capture(&w, h, 10_000, "token", 1.0, "avalai")
        .await
        .unwrap();
    assert_eq!(balances(&t.pool).await, (0, 0));
}

#[tokio::test]
async fn release_returns_the_hold_and_a_released_hold_cannot_be_captured() {
    let t = setup().await;
    let ctx = system();
    let w = WalletCtx::new(&t.pool, &ctx);
    topup(&w, 1000, "p").await.unwrap();
    let h = hold(&w, "ai", "x", 600).await.unwrap();
    release(&w, h).await.unwrap();
    release(&w, h).await.unwrap();
    assert_eq!(balances(&t.pool).await, (1000, 0));
    assert!(capture(&w, h, 1, "token", 1.0, "p").await.is_err());
    assert!(release(&w, HoldId(9999)).await.is_err());
}

#[tokio::test]
async fn concurrent_holds_cannot_overspend() {
    let t = setup().await;
    let ctx = system();
    topup(&WalletCtx::new(&t.pool, &ctx), 1000, "p")
        .await
        .unwrap();
    let mut tasks = Vec::new();
    for i in 0..25 {
        let pool = t.pool.clone();
        tasks.push(tokio::spawn(async move {
            let ctx = agent();
            hold(&WalletCtx::new(&pool, &ctx), "ai", &format!("c{i}"), 100).await
        }));
    }
    let mut ok = 0;
    let mut short = 0;
    for task in tasks {
        match task.await.unwrap() {
            Ok(_) => ok += 1,
            Err(WalletError::InsufficientFunds { .. }) => short += 1,
            Err(e) => panic!("{e:?}"),
        }
    }
    assert_eq!((ok, short), (10, 15));
    assert_eq!(balances(&t.pool).await, (1000, 1000));
}

/// A deterministic random walk over every operation: the balance and the
/// available amount never go negative, and the wallet always equals the
/// ledger.
#[tokio::test]
async fn balance_never_negative_over_a_random_walk() {
    let t = setup().await;
    let ctx = system();
    let w = WalletCtx::new(&t.pool, &ctx);
    let mut seed: u64 = 0x5eed;
    let mut next = |n: u64| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) % n
    };
    let mut open: Vec<HoldId> = Vec::new();
    for step in 0..300 {
        match next(4) {
            0 => {
                topup(&w, next(500) as i64 + 1, &format!("t{step}"))
                    .await
                    .unwrap();
            }
            1 => match hold(&w, "ai", &format!("h{step}"), next(400) as i64).await {
                Ok(h) => open.push(h),
                Err(WalletError::InsufficientFunds { .. }) => {}
                Err(e) => panic!("{e:?}"),
            },
            2 if !open.is_empty() => {
                let h = open.remove(next(open.len() as u64) as usize);
                capture(&w, h, next(600) as i64, "token", 1.0, "p")
                    .await
                    .unwrap();
            }
            _ if !open.is_empty() => {
                let h = open.remove(next(open.len() as u64) as usize);
                release(&w, h).await.unwrap();
            }
            _ => {}
        }
        if let Ok((b, h)) = sqlx::query_as::<_, (i64, i64)>(
            "SELECT balance_rial, held_rial FROM wallet WHERE id = 1",
        )
        .fetch_one(&t.pool)
        .await
        {
            assert!(b >= 0 && h >= 0 && h <= b, "step {step}: {b} {h}");
            let (credits, debits): (i64, i64) = sqlx::query_as(
                "SELECT COALESCE(SUM(CASE WHEN kind = 'topup' THEN amount_rial END), 0),
                        COALESCE(SUM(CASE WHEN kind IN ('capture', 'adjust') THEN amount_rial END), 0)
                 FROM ledger_entry",
            )
            .fetch_one(&t.pool)
            .await
            .unwrap();
            assert_eq!(b, credits - debits, "step {step}");
            let open_sum: i64 = sqlx::query_scalar(
                "SELECT COALESCE(SUM(amount_rial), 0) FROM wallet_hold WHERE state = 'open'",
            )
            .fetch_one(&t.pool)
            .await
            .unwrap();
            assert_eq!(h, open_sum, "step {step}");
        }
    }
    assert!(
        eventlog::verify(&t.pool)
            .await
            .unwrap()
            .first_bad_seq
            .is_none()
    );
}

/// A hold the database can't write is no bad row: the error keeps its kind, so
/// whoever goes through holds stops there. The log still has the cause.
#[tokio::test]
async fn the_databases_error_at_a_hold_is_no_rows() {
    let t = setup().await;
    let ctx = system();
    let w = WalletCtx::new(&t.pool, &ctx);
    topup(&w, 1000, "p").await.unwrap();
    hold(&w, "ai", "old", 400).await.unwrap();
    sqlx::query(
        "CREATE TRIGGER full BEFORE UPDATE ON wallet_hold
         BEGIN SELECT RAISE(ABORT, 'disk full'); END",
    )
    .execute(&t.pool)
    .await
    .unwrap();
    let later: Arc<dyn Clock> = Arc::new(FixedClock(
        chrono::Utc::now() + chrono::Duration::minutes(wallet::HOLD_MINUTES + 1),
    ));
    let e = release_expired(&t.pool, later).await.unwrap_err();
    let words = format!("{e:#}");
    assert!(
        words.contains("releasing expired hold 1: ") && words.contains("disk full"),
        "{words}"
    );
    assert_eq!(CommandError::Other(e).row_fault(), None);
    assert_eq!(balances(&t.pool).await, (1000, 400));
}

#[tokio::test]
async fn expired_holds_are_released() {
    let t = setup().await;
    let ctx = system();
    let w = WalletCtx::new(&t.pool, &ctx);
    topup(&w, 1000, "p").await.unwrap();
    hold(&w, "ai", "old", 400).await.unwrap();
    assert_eq!(
        release_expired(&t.pool, Arc::new(karb_core::clock::SystemClock))
            .await
            .unwrap(),
        0
    );
    let later: Arc<dyn Clock> = Arc::new(FixedClock(
        chrono::Utc::now() + chrono::Duration::minutes(wallet::HOLD_MINUTES + 1),
    ));
    assert_eq!(release_expired(&t.pool, later).await.unwrap(), 1);
    assert_eq!(balances(&t.pool).await, (1000, 0));
}

#[tokio::test]
async fn policy_denies_agent_and_visitor_topup_and_unpermitted_humans() {
    let t = setup().await;
    let a = agent();
    let e = topup(&WalletCtx::new(&t.pool, &a), 1000, "x")
        .await
        .unwrap_err();
    assert!(e.is_forbidden(), "{e:?}");
    let v = Ctx::system(Actor::visitor(vec!["*:*".into()]));
    assert!(
        hold(&WalletCtx::new(&t.pool, &v), "ai", "v", 0)
            .await
            .unwrap_err()
            .is_forbidden()
    );
    let reader = Ctx::system(actor(ActorKind::Human, &["settings:read"]));
    assert!(
        topup(&WalletCtx::new(&t.pool, &reader), 1000, "x")
            .await
            .unwrap_err()
            .is_forbidden()
    );
    let operator = Ctx::system(actor(ActorKind::Human, &["wallet:topup"]));
    topup(&WalletCtx::new(&t.pool, &operator), 1000, "x")
        .await
        .unwrap();
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ledger_entry WHERE kind = 'topup'")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(n, 1);
}

#[tokio::test]
async fn ledger_is_append_only_and_events_carry_no_reference() {
    let t = setup().await;
    let ctx = Ctx {
        ids: Arc::new(UuidV7),
        ..system()
    };
    let w = WalletCtx::new(&t.pool, &ctx);
    topup(&w, 1000, "secret-ref-123").await.unwrap();
    assert!(
        sqlx::query("UPDATE ledger_entry SET amount_rial = 1")
            .execute(&t.pool)
            .await
            .is_err()
    );
    assert!(
        sqlx::query("DELETE FROM ledger_entry")
            .execute(&t.pool)
            .await
            .is_err()
    );
    let after: String =
        sqlx::query_scalar("SELECT after FROM event_log WHERE event = 'wallet.topup'")
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert!(
        after.contains("1000") && !after.contains("secret-ref"),
        "{after}"
    );
}

#[tokio::test]
async fn topup_tx_commits_and_rolls_back_with_the_callers_transaction() {
    let t = setup().await;
    let ctx = system();
    // rolled back: no credit, no ledger row, no event
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    wallet::topup_tx(&mut tx, &ctx, 5000, "pay-x")
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    assert_eq!(wallet::status(&t.pool).await.unwrap().mode, "free");
    let events: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE event = 'wallet.topup'")
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(events, 0);
    // committed, then idempotent inside a second transaction
    for _ in 0..2 {
        let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
        wallet::topup_tx(&mut tx, &ctx, 5000, "pay-x")
            .await
            .unwrap();
        tx.commit().await.unwrap();
    }
    assert_eq!(balances(&t.pool).await, (5000, 0));
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    assert!(
        wallet::topup_tx(&mut tx, &agent(), 1, "pay-y")
            .await
            .unwrap_err()
            .is_forbidden()
    );
}

#[tokio::test]
async fn prices_come_from_config_then_operator_then_defaults() {
    let t = setup().await;
    let (p, src) = wallet::prices(&t.pool, None).await.unwrap();
    assert_eq!(
        (p, src),
        (wallet::PriceList::default(), wallet::PriceSource::Default)
    );
    let stored = wallet::PriceList {
        min_charge_rial: 900,
        ..wallet::PriceList::default()
    };
    let ctx = system();
    wallet::set_prices(&WalletCtx::new(&t.pool, &ctx), &stored)
        .await
        .unwrap();
    let (p, src) = wallet::prices(&t.pool, None).await.unwrap();
    assert_eq!(
        (p.min_charge_rial, src),
        (900, wallet::PriceSource::Operator)
    );
    let from_config = wallet::PriceList {
        min_charge_rial: 1,
        ..wallet::PriceList::default()
    };
    let (p, src) = wallet::prices(&t.pool, Some(&from_config)).await.unwrap();
    assert_eq!((p.min_charge_rial, src), (1, wallet::PriceSource::Config));
}

#[tokio::test]
async fn only_the_operator_or_system_may_set_prices() {
    let t = setup().await;
    let prices = wallet::PriceList::default();
    for ctx in [
        agent(),
        Ctx::system(Actor::visitor(vec!["*:*".into()])),
        Ctx::system(actor(ActorKind::Human, &["settings:*", "wallet:topup"])),
    ] {
        let e = wallet::set_prices(&WalletCtx::new(&t.pool, &ctx), &prices)
            .await
            .unwrap_err();
        assert!(e.is_forbidden(), "{e:?}");
    }
    let op = Ctx::system(actor(ActorKind::Human, &["wallet:prices"]));
    wallet::set_prices(&WalletCtx::new(&t.pool, &op), &prices)
        .await
        .unwrap();
    let bad = wallet::PriceList {
        ai_markup_percent: -1,
        ..wallet::PriceList::default()
    };
    assert!(
        wallet::set_prices(&WalletCtx::new(&t.pool, &op), &bad)
            .await
            .is_err()
    );
}

/// The clock `minutes` from now, as the system.
fn system_in(minutes: i64) -> Ctx {
    let mut ctx = system();
    ctx.clock = Arc::new(FixedClock(
        chrono::Utc::now() + chrono::Duration::minutes(minutes),
    ));
    ctx
}

async fn state_of(pool: &sqlx::SqlitePool, h: HoldId) -> String {
    sqlx::query_scalar("SELECT state FROM wallet_hold WHERE id = ?")
        .bind(h.0)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// What happens today, a finding and not a wish: `capture` does not read
/// `expires_at`, so a hold past its time is still charged as long as no job
/// or sweep has released it.
#[tokio::test]
async fn a_lapsed_hold_is_still_captured_before_its_release_runs() {
    let t = setup().await;
    let ctx = system();
    topup(&WalletCtx::new(&t.pool, &ctx), 1000, "p")
        .await
        .unwrap();
    let h = hold(&WalletCtx::new(&t.pool, &ctx), "ai", "late", 400)
        .await
        .unwrap();
    let late = system_in(wallet::HOLD_MINUTES + 1);
    capture(&WalletCtx::new(&t.pool, &late), h, 400, "token", 1.0, "p")
        .await
        .unwrap();
    assert_eq!(balances(&t.pool).await, (600, 0));
    assert_eq!(state_of(&t.pool, h).await, "captured");
}

/// What happens today, a finding and not a wish: releasing a captured hold
/// answers `Ok`, changes nothing and gives no money back.
#[tokio::test]
async fn releasing_a_captured_hold_gives_nothing_back() {
    let t = setup().await;
    let ctx = system();
    let w = WalletCtx::new(&t.pool, &ctx);
    topup(&w, 1000, "p").await.unwrap();
    let h = hold(&w, "ai", "kept", 400).await.unwrap();
    capture(&w, h, 300, "token", 1.0, "p").await.unwrap();
    release(&w, h).await.unwrap();
    assert_eq!(balances(&t.pool).await, (700, 0));
    assert_eq!(state_of(&t.pool, h).await, "captured");
    let released = wallet::ledger(&t.pool, None, 10)
        .await
        .unwrap()
        .into_iter()
        .filter(|e| e.kind == "release")
        .count();
    assert_eq!(released, 0);
}

/// What happens today, a finding and not a wish: a program stopped between
/// hold and capture leaves the money held after the restart, past its time
/// too, until a release runs; the late capture is then refused.
#[tokio::test]
async fn a_stop_between_hold_and_capture_leaves_the_money_held() {
    let mut t = setup().await;
    let ctx = system();
    topup(&WalletCtx::new(&t.pool, &ctx), 1000, "p")
        .await
        .unwrap();
    let h = hold(&WalletCtx::new(&t.pool, &ctx), "ai", "cut", 700)
        .await
        .unwrap();
    t.pool.close().await;
    t.pool = db::open(t._dir.path()).await.unwrap();

    let late = system_in(wallet::HOLD_MINUTES + 1);
    let w = WalletCtx::new(&t.pool, &late);
    assert_eq!(balances(&t.pool).await, (1000, 700));
    assert!(matches!(
        hold(&w, "ai", "next", 400).await,
        Err(WalletError::InsufficientFunds { .. })
    ));
    let clock = late.clock.clone();
    assert_eq!(release_expired(&t.pool, clock).await.unwrap(), 1);
    assert_eq!(balances(&t.pool).await, (1000, 0));
    assert!(capture(&w, h, 700, "token", 1.0, "p").await.is_err());
}
