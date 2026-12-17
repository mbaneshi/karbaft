use chrono::TimeZone as _;
use chrono::{DateTime, Utc};
use chrono_tz::Asia::Tehran;
use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::Clock;
use karb_core::command::CommandError;
use karb_core::ctx::Ctx;
use karb_core::ids::UuidV7;
use karb_engine::alert::{Alert, FakeAlertSink};
use karb_engine::budget::{BudgetDecision, BudgetGuard, BudgetScope};
use karb_engine::schema;
use karb_engine::{Budgets, NewRun, RunId, RunStore};
use serde_json::json;
use sqlx::sqlite::SqlitePoolOptions;
use std::sync::{Arc, Mutex};

struct ManualClock(Mutex<DateTime<Utc>>);

impl Clock for ManualClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

struct T {
    guard: BudgetGuard,
    runs: RunStore,
    pool: sqlx::SqlitePool,
    clock: Arc<ManualClock>,
    sink: Arc<FakeAlertSink>,
}

fn tehran(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
    Tehran
        .with_ymd_and_hms(y, mo, d, h, mi, 0)
        .unwrap()
        .with_timezone(&Utc)
}

fn big_role_cap() -> Budgets {
    Budgets {
        per_role_day_usd: 100.0,
        ..Budgets::default()
    }
}

async fn setup(start: DateTime<Utc>, budgets: Budgets) -> T {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    karb_core::db::MIGRATOR.run(&pool).await.unwrap();
    schema::setup(&pool).await.unwrap();
    let clock = Arc::new(ManualClock(Mutex::new(start)));
    let sink = Arc::new(FakeAlertSink::default());
    T {
        guard: BudgetGuard::new(pool.clone(), clock.clone(), budgets, sink.clone()),
        runs: RunStore::new(pool.clone(), clock.clone()),
        pool,
        clock,
        sink,
    }
}

fn ctx(t: &T, actor: Actor) -> Ctx {
    Ctx {
        lang: None,
        actor,
        clock: t.clock.clone(),
        ids: Arc::new(UuidV7),
        cause: None,
    }
}

fn human() -> Actor {
    Actor {
        sub: "u1".into(),
        username: "founder".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    }
}

async fn new_run(t: &T, budget: i64) -> RunId {
    let c = ctx(t, Actor::system());
    t.runs
        .create(
            &c,
            NewRun {
                role: "writer".into(),
                pack: "p".into(),
                config_hash: "h".into(),
                code_version: "v".into(),
                input: json!({}),
                max_turns: 30,
                budget_usd_micros: budget,
            },
        )
        .await
        .unwrap()
}

#[tokio::test]
async fn run_budget_denies_when_estimate_exceeds_remaining() {
    let t = setup(tehran(2026, 12, 13, 10, 0), Budgets::default()).await;
    let id = new_run(&t, 300_000).await;
    t.guard.record(&id, "writer", 250_000, None).await.unwrap();
    let row = t.runs.get(&id).await.unwrap().unwrap();
    assert_eq!(row.spent_usd_micros, 250_000);
    let deny = t.guard.preflight(&row, "writer", 60_000).await.unwrap();
    assert_eq!(
        deny,
        BudgetDecision::Deny {
            scope: BudgetScope::Run
        }
    );
    // Spending exactly up to the cap is allowed.
    let ok = t.guard.preflight(&row, "writer", 50_000).await.unwrap();
    assert_eq!(ok, BudgetDecision::Allow);
}

/// Two spenders on clones of one guard each hold the spend lock from
/// preflight across the (simulated) call to record: only one fits the run's
/// budget, however their steps interleave.
#[tokio::test]
async fn spend_lock_makes_preflight_and_record_exact_under_concurrency() {
    let t = setup(tehran(2026, 12, 13, 10, 0), Budgets::default()).await;
    let id = new_run(&t, 100_000).await;
    let spend = |guard: BudgetGuard, runs: RunStore, id: RunId| async move {
        let _held = guard.spend_lock().await;
        let row = runs.get(&id).await.unwrap().unwrap();
        if guard.preflight(&row, "writer", 60_000).await.unwrap() != BudgetDecision::Allow {
            return false;
        }
        tokio::task::yield_now().await; // the model call
        guard.record(&id, "writer", 60_000, None).await.unwrap();
        true
    };
    let a = tokio::spawn(spend(t.guard.clone(), t.runs.clone(), id.clone()));
    let b = tokio::spawn(spend(t.guard.clone(), t.runs.clone(), id.clone()));
    let allowed = [a.await.unwrap(), b.await.unwrap()];
    assert_eq!(allowed.iter().filter(|ok| **ok).count(), 1);
    let row = t.runs.get(&id).await.unwrap().unwrap();
    assert_eq!(row.spent_usd_micros, 60_000);
}

#[tokio::test]
async fn global_day_cap_6_usd_denies_next_call() {
    let b = big_role_cap();
    let t = setup(tehran(2026, 12, 13, 10, 0), b).await;
    let id = new_run(&t, 50_000_000).await;
    t.guard
        .record(&id, "writer", 5_900_000, Some(1_000))
        .await
        .unwrap();
    let row = t.runs.get(&id).await.unwrap().unwrap();
    assert_eq!(
        t.guard.preflight(&row, "writer", 100_000).await.unwrap(),
        BudgetDecision::Allow
    );
    assert_eq!(
        t.guard.preflight(&row, "writer", 100_001).await.unwrap(),
        BudgetDecision::Deny {
            scope: BudgetScope::GlobalDay
        }
    );
    let rial: Option<i64> = sqlx::query_scalar("SELECT rial FROM engine_spend")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(rial, Some(1_000));
}

#[tokio::test]
async fn day_budget_resets_at_tehran_midnight() {
    let b = big_role_cap();
    let t = setup(tehran(2026, 12, 13, 23, 59), b).await;
    let id = new_run(&t, 50_000_000).await;
    t.guard
        .record(&id, "writer", 5_900_000, None)
        .await
        .unwrap();
    let row = t.runs.get(&id).await.unwrap().unwrap();
    assert_eq!(
        t.guard.preflight(&row, "writer", 200_000).await.unwrap(),
        BudgetDecision::Deny {
            scope: BudgetScope::GlobalDay
        }
    );
    *t.clock.0.lock().unwrap() = tehran(2026, 12, 14, 0, 1);
    assert_eq!(
        t.guard.preflight(&row, "writer", 200_000).await.unwrap(),
        BudgetDecision::Allow
    );
}

#[tokio::test]
async fn alerts_fire_once_at_50_80_100() {
    let t = setup(tehran(2026, 12, 13, 10, 0), Budgets::default()).await;
    let id = new_run(&t, 50_000_000).await;
    // Global day cap is $6; role-day cap is $2. Use roles other than "writer"
    // spread out so only the global day window is the subject.
    for (role, usd) in [("a", 1_900_000), ("b", 1_100_000)] {
        t.guard.record(&id, role, usd, None).await.unwrap(); // 3.0 of 6.0 = 50 %
    }
    let global = |p: u8| Alert::Budget {
        scope: BudgetScope::GlobalDay,
        percent: p,
    };
    let only_global = |t: &T| {
        t.sink
            .sent()
            .into_iter()
            .filter(|a| {
                matches!(
                    a,
                    Alert::Budget {
                        scope: BudgetScope::GlobalDay,
                        ..
                    }
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(only_global(&t), vec![global(50)]);
    // Same level again: nothing new.
    t.guard.record(&id, "c", 100_000, None).await.unwrap();
    assert_eq!(only_global(&t), vec![global(50)]);
    // 3.1 -> 5.0 of 6.0 (83 %): crosses 80.
    t.guard.record(&id, "c", 1_900_000, None).await.unwrap();
    assert_eq!(only_global(&t), vec![global(50), global(80)]);
    // Jump past 100.
    t.guard.record(&id, "d", 1_500_000, None).await.unwrap();
    assert_eq!(only_global(&t), vec![global(50), global(80), global(100)]);
    t.guard.record(&id, "d", 100_000, None).await.unwrap();
    assert_eq!(only_global(&t).len(), 3);
}

#[tokio::test]
async fn alerts_jump_fires_every_crossed_threshold_in_order() {
    let t = setup(tehran(2026, 12, 13, 10, 0), Budgets::default()).await;
    let id = new_run(&t, 50_000_000).await;
    // 40 % of the $2 role-day cap, then 85 %.
    t.guard.record(&id, "writer", 800_000, None).await.unwrap();
    assert!(t.sink.sent().iter().all(|a| !matches!(
        a,
        Alert::Budget {
            scope: BudgetScope::RoleDay,
            ..
        }
    )));
    t.guard.record(&id, "writer", 900_000, None).await.unwrap();
    let role: Vec<Alert> = t
        .sink
        .sent()
        .into_iter()
        .filter(|a| {
            matches!(
                a,
                Alert::Budget {
                    scope: BudgetScope::RoleDay,
                    ..
                }
            )
        })
        .collect();
    assert_eq!(
        role,
        vec![
            Alert::Budget {
                scope: BudgetScope::RoleDay,
                percent: 50
            },
            Alert::Budget {
                scope: BudgetScope::RoleDay,
                percent: 80
            },
        ]
    );
}

#[tokio::test]
async fn raise_today_expires_next_day() {
    let b = big_role_cap();
    let t = setup(tehran(2026, 12, 13, 10, 0), b).await;
    let id = new_run(&t, 50_000_000).await;
    t.guard
        .record(&id, "writer", 5_900_000, None)
        .await
        .unwrap();
    let row = t.runs.get(&id).await.unwrap().unwrap();
    let est = 1_000_000;
    assert_eq!(
        t.guard.preflight(&row, "writer", est).await.unwrap(),
        BudgetDecision::Deny {
            scope: BudgetScope::GlobalDay
        }
    );
    let c = ctx(&t, human());
    t.guard.raise_today(&c, "global", 2_000_000).await.unwrap();
    assert_eq!(
        t.guard.preflight(&row, "writer", est).await.unwrap(),
        BudgetDecision::Allow
    );
    let ev: Vec<(String, String)> =
        sqlx::query_as("SELECT event, after FROM event_log WHERE entity_type = 'engine_budget'")
            .fetch_all(&t.pool)
            .await
            .unwrap();
    assert_eq!(ev.len(), 1);
    assert_eq!(ev[0].0, "engine_budget.raised");
    assert!(ev[0].1.contains("global") && ev[0].1.contains("2000000") && ev[0].1.contains("u1"));
    // Next Tehran day: the raise no longer counts and spend has reset.
    *t.clock.0.lock().unwrap() = tehran(2026, 12, 14, 0, 5);
    t.guard
        .record(&id, "writer", 6_000_000, None)
        .await
        .unwrap();
    assert_eq!(
        t.guard.preflight(&row, "writer", 1).await.unwrap(),
        BudgetDecision::Deny {
            scope: BudgetScope::GlobalDay
        }
    );
}

#[tokio::test]
async fn agent_cannot_raise_cap() {
    let t = setup(tehran(2026, 12, 13, 10, 0), Budgets::default()).await;
    let c = ctx(&t, Actor::agent_for(&human()));
    let err = t.guard.raise_today(&c, "global", 1_000_000).await;
    assert!(matches!(err, Err(CommandError::Forbidden { .. })));
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM engine_cap_raise")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

/// A sink that can refuse: `send` says whether anyone was told.
struct Refusing {
    deliver: std::sync::atomic::AtomicBool,
    seen: Mutex<Vec<Alert>>,
}

#[async_trait::async_trait]
impl karb_engine::alert::AlertSink for Refusing {
    async fn send(&self, a: Alert) -> bool {
        self.seen.lock().unwrap().push(a);
        self.deliver.load(std::sync::atomic::Ordering::SeqCst)
    }
}

#[tokio::test]
async fn an_undelivered_budget_alert_is_tried_again() {
    use std::sync::atomic::Ordering::SeqCst;
    let t = setup(tehran(2026, 12, 13, 10, 0), Budgets::default()).await;
    let sink = Arc::new(Refusing {
        deliver: std::sync::atomic::AtomicBool::new(false),
        seen: Mutex::new(Vec::new()),
    });
    let guard = BudgetGuard::new(
        t.pool.clone(),
        t.clock.clone(),
        big_role_cap(),
        sink.clone(),
    );
    let id = new_run(&t, 50_000_000).await;
    // 3.0 of the $6 global day cap (the role cap is out of the way): crosses
    // 50 %. Nobody is told.
    guard.record(&id, "a", 3_000_000, None).await.unwrap();
    let n = |s: &Refusing| s.seen.lock().unwrap().len();
    assert_eq!(n(&sink), 1);
    // The next check tries again, and this time it is delivered.
    sink.deliver.store(true, SeqCst);
    guard.record(&id, "a", 1_000, None).await.unwrap();
    assert_eq!(n(&sink), 2);
    // Delivered once: never repeated.
    guard.record(&id, "a", 1_000, None).await.unwrap();
    assert_eq!(n(&sink), 2);
}
