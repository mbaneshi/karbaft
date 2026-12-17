use chrono::{TimeZone, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::FixedClock;
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::ids::UuidV7;
use karb_core::policy::RolePolicy;
use karb_engine::schema;
use karb_engine::{Control, ControlDecision, RiskTier, register_control_commands};
use serde_json::json;
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;
use std::sync::Arc;

fn human() -> Actor {
    Actor {
        sub: "u1".into(),
        username: "founder".into(),
        perms: vec!["engine:control".into()],
        kind: ActorKind::Human,
    }
}

struct T {
    pool: SqlitePool,
    control: Control,
    ctx: Ctx,
}

async fn setup() -> T {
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
    let ctx = Ctx {
        lang: None,
        actor: human(),
        clock: clock.clone(),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    T {
        control: Control::new(pool.clone(), clock),
        pool,
        ctx,
    }
}

fn is_stop(d: &ControlDecision) -> bool {
    matches!(d, ControlDecision::Stop { .. })
}

#[tokio::test]
async fn paused_role_stops_its_steps_only() {
    let t = setup().await;
    assert_eq!(
        t.control.check("writer", RiskTier::R2).await.unwrap(),
        ControlDecision::Go
    );
    t.control.pause_role(&t.ctx, "writer", true).await.unwrap();
    // Turning it on twice is not an error.
    t.control.pause_role(&t.ctx, "writer", true).await.unwrap();
    let d = t.control.check("writer", RiskTier::R0).await.unwrap();
    assert!(matches!(&d, ControlDecision::Stop { reason } if reason.contains("pause_role:writer")));
    assert_eq!(
        t.control.check("sales", RiskTier::R0).await.unwrap(),
        ControlDecision::Go
    );
    t.control.pause_role(&t.ctx, "writer", false).await.unwrap();
    assert_eq!(
        t.control.check("writer", RiskTier::R0).await.unwrap(),
        ControlDecision::Go
    );
}

#[tokio::test]
async fn pause_agents_stops_every_role() {
    let t = setup().await;
    t.control.pause_agents(&t.ctx, true).await.unwrap();
    for role in ["writer", "sales", "ghost"] {
        for tier in [RiskTier::R0, RiskTier::R4] {
            let d = t.control.check(role, tier).await.unwrap();
            assert!(
                matches!(&d, ControlDecision::Stop { reason } if reason.contains("pause_agents"))
            );
        }
    }
    t.control.pause_agents(&t.ctx, false).await.unwrap();
    assert_eq!(
        t.control.check("writer", RiskTier::R4).await.unwrap(),
        ControlDecision::Go
    );
}

#[tokio::test]
async fn hold_outbox_stops_r3_but_not_r2() {
    let t = setup().await;
    t.control.hold_outbox(&t.ctx, true).await.unwrap();
    assert_eq!(
        t.control.check("writer", RiskTier::R2).await.unwrap(),
        ControlDecision::Go
    );
    for tier in [RiskTier::R3, RiskTier::R4] {
        let d = t.control.check("writer", tier).await.unwrap();
        assert!(matches!(&d, ControlDecision::Stop { reason } if reason.contains("hold_outbox")));
    }
    t.control.hold_outbox(&t.ctx, false).await.unwrap();
    assert!(!is_stop(
        &t.control.check("writer", RiskTier::R3).await.unwrap()
    ));

    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT event, after FROM event_log WHERE event = 'engine_control.set' ORDER BY seq",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(rows.len(), 2);
    let on: serde_json::Value = serde_json::from_str(&rows[0].1).unwrap();
    assert_eq!(on["key"], "hold_outbox");
    assert_eq!(on["value"], 1);
    assert_eq!(on["set_by"], "u1");
    let off: serde_json::Value = serde_json::from_str(&rows[1].1).unwrap();
    assert_eq!(off["value"], 0);
}

#[tokio::test]
async fn agent_cannot_toggle_control() {
    let t = setup().await;
    let agent_ctx = Ctx {
        actor: Actor::agent_for(&human()),
        ..t.ctx.clone()
    };
    for r in [
        t.control.pause_role(&agent_ctx, "writer", true).await,
        t.control.pause_agents(&agent_ctx, true).await,
        t.control.hold_outbox(&agent_ctx, true).await,
    ] {
        assert!(matches!(r.unwrap_err(), CommandError::Forbidden { .. }));
    }

    // Also unreachable through the command pipeline: Autonomy::Never.
    let mut cmds = Commands::new(Arc::new(RolePolicy));
    register_control_commands(&mut cmds, t.control.clone());
    for (name, input) in [
        ("engine.pause_role", json!({"role": "writer", "on": true})),
        ("engine.pause_agents", json!({"on": true})),
        ("engine.hold_outbox", json!({"on": true})),
    ] {
        let err = cmds.run(&agent_ctx, name, input).await.unwrap_err();
        assert!(matches!(err, CommandError::Forbidden { .. }), "{name}");
    }

    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM engine_control")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
    let events: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE event = 'engine_control.set'")
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(events, 0);

    // A human can drive the same commands.
    cmds.run(&t.ctx, "engine.pause_agents", json!({"on": true}))
        .await
        .unwrap();
    assert!(is_stop(
        &t.control.check("writer", RiskTier::R0).await.unwrap()
    ));
}
