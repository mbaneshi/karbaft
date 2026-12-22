//! `register_engine_commands`: every `engine.*` command in one call, and the
//! cap raise reachable by a human only.

use chrono::{TimeZone, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::FixedClock;
use karb_core::command::Commands;
use karb_core::ctx::Ctx;
use karb_core::ids::UuidV7;
use karb_core::policy::RolePolicy;
use karb_core::proposal::Proposals;
use karb_engine::{
    ApprovalStore, BudgetGuard, Budgets, Control, FakeAlertSink, register_engine_commands, schema,
};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;
use std::sync::Arc;

async fn setup() -> (SqlitePool, Commands, Ctx) {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    karb_core::db::MIGRATOR.run(&pool).await.unwrap();
    schema::setup(&pool).await.unwrap();
    let clock = Arc::new(FixedClock(
        Utc.with_ymd_and_hms(2026, 12, 13, 9, 0, 0).unwrap(),
    ));
    let mut commands = Commands::new(Arc::new(RolePolicy));
    register_engine_commands(
        &mut commands,
        ApprovalStore::new(Proposals::new(pool.clone(), clock.clone()), pool.clone()),
        Control::new(pool.clone(), clock.clone()),
        BudgetGuard::new(
            pool.clone(),
            clock.clone(),
            Budgets::default(),
            Arc::new(FakeAlertSink::default()),
        ),
    );
    let ctx = Ctx {
        lang: None,
        actor: Actor {
            sub: "u1".into(),
            username: "founder".into(),
            perms: vec!["engine:budget".into()],
            kind: ActorKind::Human,
        },
        clock,
        ids: Arc::new(UuidV7),
        cause: None,
    };
    (pool, commands, ctx)
}

fn names(list: &Value) -> Vec<String> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn registers_every_engine_command() {
    let (_, commands, _) = setup().await;
    assert_eq!(
        names(&commands.list()),
        [
            "engine.approval.decide",
            "engine.approval.list",
            "engine.budget.raise_today",
            "engine.hold_outbox",
            "engine.pause_agents",
            "engine.pause_role",
        ]
    );
    // None of them is offered to an agent.
    let agent = Actor {
        sub: "agent:writer".into(),
        username: "agent:writer".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Agent,
    };
    assert!(names(&commands.list_for(&agent)).is_empty());
}

#[tokio::test]
async fn raise_today_adds_to_todays_cap() {
    let (pool, commands, ctx) = setup().await;
    let out = commands
        .run(
            &ctx,
            "engine.budget.raise_today",
            json!({"scope_key": "writer", "usd": 1.5}),
        )
        .await
        .unwrap();
    assert_eq!(out["raised_usd_micros"], 1_500_000);
    let (key, day, micros): (String, String, i64) =
        sqlx::query_as("SELECT role_or_global, day, usd_micros FROM engine_cap_raise")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        (key.as_str(), day.as_str(), micros),
        ("writer", "2026-12-13", 1_500_000)
    );
}

#[tokio::test]
async fn raise_today_refuses_unusable_amounts() {
    let (pool, commands, ctx) = setup().await;
    for usd in [json!(0), json!(-1), json!(1e300)] {
        let r = commands
            .run(
                &ctx,
                "engine.budget.raise_today",
                json!({"scope_key": "global", "usd": usd}),
            )
            .await;
        assert!(r.is_err(), "{usd}");
    }
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM engine_cap_raise")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}
