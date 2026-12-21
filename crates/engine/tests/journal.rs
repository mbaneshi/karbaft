use async_trait::async_trait;
use chrono::{TimeZone, Utc};
use karb_core::auth::Actor;
use karb_core::clock::FixedClock;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_core::ids::UuidV7;
use karb_core::policy::RolePolicy;
use karb_engine::schema;
use karb_engine::{
    Journal, Lease, NewRun, Provenance, RunStatus, RunStore, StepKind, StepStatus, ToolOutcome,
    effect_applied, effect_key, run_tool,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;
use std::sync::Arc;

struct T {
    pool: SqlitePool,
    store: RunStore,
    journal: Journal,
    ctx: Ctx,
    cmds: Commands,
}

#[derive(Deserialize, JsonSchema)]
struct In {
    name: String,
}

/// Creates one `engine_test_item` row and logs it in the same transaction (K1).
struct MakeItem(SqlitePool);

#[async_trait]
impl Command for MakeItem {
    const NAME: &'static str = "test.make_item";
    const DESCRIPTION: &'static str = "Creates a test item.";
    const PERMISSION: &'static str = "test.write";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    type Input = In;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: In) -> Result<Value, CommandError> {
        let pool = self.0.clone();
        let id = ctx.ids.new_id();
        let mut tx = pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(anyhow::Error::from)?;
        sqlx::query("INSERT INTO engine_test_item (id, name) VALUES (?, ?)")
            .bind(&id)
            .bind(&input.name)
            .execute(&mut *tx)
            .await
            .map_err(anyhow::Error::from)?;
        eventlog::append(
            &mut tx,
            ctx,
            Some(Self::NAME),
            NewEvent {
                entity_type: "engine_test_item",
                entity_id: &id,
                event: "engine_test_item.created",
                before: None,
                after: None,
                changed: None,
            },
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(json!({"id": id}))
    }
}

/// Reads only; writes nothing and logs nothing.
struct ReadItems(SqlitePool);

#[async_trait]
impl Command for ReadItems {
    const NAME: &'static str = "test.read_items";
    const DESCRIPTION: &'static str = "Counts test items.";
    const PERMISSION: &'static str = "test.read";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    type Input = Value;
    type Output = Value;

    async fn execute(&self, _ctx: &Ctx, _input: Value) -> Result<Value, CommandError> {
        let pool = &self.0;
        let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM engine_test_item")
            .fetch_one(pool)
            .await
            .map_err(anyhow::Error::from)?;
        Ok(json!({"count": n}))
    }
}

async fn setup() -> (T, ()) {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    karb_core::db::MIGRATOR.run(&pool).await.unwrap();
    schema::setup(&pool).await.unwrap();
    sqlx::query("CREATE TABLE IF NOT EXISTS engine_test_item (id TEXT PRIMARY KEY, name TEXT)")
        .execute(&pool)
        .await
        .unwrap();
    let clock = Arc::new(FixedClock(
        Utc.with_ymd_and_hms(2026, 12, 13, 9, 0, 0).unwrap(),
    ));
    let mut actor = Actor::system();
    actor.perms = ["test.write", "test.read"].map(String::from).into();
    let ctx = Ctx {
        lang: None,
        actor,
        clock: clock.clone(),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let mut cmds = Commands::new(Arc::new(RolePolicy));
    cmds.register(MakeItem(pool.clone()));
    cmds.register(ReadItems(pool.clone()));
    (
        T {
            store: RunStore::new(pool.clone(), clock.clone()),
            journal: Journal::new(pool.clone(), clock),
            pool,
            ctx,
            cmds,
        },
        (),
    )
}

async fn claimed(t: &T) -> Lease {
    t.store
        .create(
            &t.ctx,
            NewRun {
                role: "writer".into(),
                pack: "p".into(),
                config_hash: "h".into(),
                code_version: "v".into(),
                input: json!({}),
                max_turns: 30,
                budget_usd_micros: 300_000,
            },
        )
        .await
        .unwrap();
    t.store.claim_due("w1", 1).await.unwrap().remove(0)
}

#[tokio::test]
async fn begin_finish_records_ordered_steps() {
    let (t, _g) = setup().await;
    let l = claimed(&t).await;
    let a = t
        .journal
        .begin(&l, StepKind::Model, &json!({"p": 1}), Provenance::Trusted)
        .await
        .unwrap();
    assert!(
        t.journal
            .finish(
                &l,
                a,
                json!({"ok": true}),
                1200,
                json!({"gen_ai.operation.name": "chat"})
            )
            .await
            .unwrap()
    );
    let b = t
        .journal
        .begin(&l, StepKind::Tool, &json!({"p": 2}), Provenance::Untrusted)
        .await
        .unwrap();
    assert_eq!((a, b), (1, 2));
    let steps = t.journal.steps(&l.run_id).await.unwrap();
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[0].kind, StepKind::Model);
    assert_eq!(steps[0].status, StepStatus::Done);
    assert_eq!(steps[0].cost_usd_micros, 1200);
    assert_eq!(steps[0].output, Some(json!({"ok": true})));
    assert_eq!(steps[0].attrs["gen_ai.operation.name"], "chat");
    assert_eq!(steps[1].status, StepStatus::Started);
    assert_eq!(steps[1].provenance, Provenance::Untrusted);
    assert_eq!(steps[1].output, None);
    // Finishing twice does nothing.
    assert!(
        !t.journal
            .finish(&l, a, json!({}), 0, json!({}))
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn input_hash_ignores_key_order() {
    let (t, _g) = setup().await;
    let l = claimed(&t).await;
    let a = t
        .journal
        .begin(
            &l,
            StepKind::Model,
            &json!({"a": 1, "b": {"x": 1, "y": 2}}),
            Provenance::Trusted,
        )
        .await
        .unwrap();
    let again = t
        .journal
        .begin(
            &l,
            StepKind::Model,
            &json!({"b": {"y": 2, "x": 1}, "a": 1}),
            Provenance::Trusted,
        )
        .await
        .unwrap();
    assert_eq!(a, again);
    let h = &t.journal.steps(&l.run_id).await.unwrap()[0].input_hash;
    assert_eq!(h.len(), 64);
}

#[tokio::test]
async fn begin_after_crash_resumes_started_step_with_same_input() {
    let (t, _g) = setup().await;
    let l = claimed(&t).await;
    let first = t
        .journal
        .begin(&l, StepKind::Tool, &json!({"q": "x"}), Provenance::Internal)
        .await
        .unwrap();
    // Crash: no finish. The lease expires and another worker reclaims it.
    let clock2 = Arc::new(FixedClock(
        Utc.with_ymd_and_hms(2026, 12, 13, 9, 5, 0).unwrap(),
    ));
    let store2 = RunStore::new(t.pool.clone(), clock2.clone());
    let j2 = Journal::new(t.pool.clone(), clock2);
    let l2 = store2.claim_due("w2", 1).await.unwrap().remove(0);
    assert!(l2.token > l.token);
    let resumed = j2
        .begin(
            &l2,
            StepKind::Tool,
            &json!({"q": "x"}),
            Provenance::Internal,
        )
        .await
        .unwrap();
    assert_eq!(resumed, first);
    assert_eq!(j2.steps(&l2.run_id).await.unwrap().len(), 1);
    // A different input starts a new step.
    let next = j2
        .begin(
            &l2,
            StepKind::Tool,
            &json!({"q": "y"}),
            Provenance::Internal,
        )
        .await
        .unwrap();
    assert_eq!(next, first + 1);
    // The stale lease can neither begin nor finish.
    assert!(
        j2.begin(&l, StepKind::Tool, &json!({"q": "z"}), Provenance::Internal)
            .await
            .is_err()
    );
    assert!(!j2.finish(&l, first, json!({}), 0, json!({})).await.unwrap());
}

#[tokio::test]
async fn released_lease_cannot_write_steps() {
    let (t, _g) = setup().await;
    let l = claimed(&t).await;
    let s = t
        .journal
        .begin(&l, StepKind::Wait, &json!({}), Provenance::Trusted)
        .await
        .unwrap();
    assert!(
        t.store
            .set_status(&l, RunStatus::Parked, None, Some("approval:1"))
            .await
            .unwrap()
    );
    assert!(
        t.journal
            .begin(&l, StepKind::Wait, &json!({"n": 2}), Provenance::Trusted)
            .await
            .is_err()
    );
    assert!(
        !t.journal
            .finish(&l, s, json!({}), 0, json!({}))
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn tool_with_applied_effect_is_not_rerun() {
    let (t, _g) = setup().await;
    let l = claimed(&t).await;
    let key = effect_key(&l.run_id, 1);
    assert!(!effect_applied(&t.pool, &key).await.unwrap());
    let first = run_tool(
        &t.pool,
        &t.cmds,
        &t.ctx,
        &l,
        1,
        "test.make_item",
        json!({"name": "a"}),
    )
    .await
    .unwrap();
    assert!(matches!(first, ToolOutcome::Ran(_)));
    assert!(effect_applied(&t.pool, &key).await.unwrap());
    let second = run_tool(
        &t.pool,
        &t.cmds,
        &t.ctx,
        &l,
        1,
        "test.make_item",
        json!({"name": "a"}),
    )
    .await
    .unwrap();
    assert!(matches!(second, ToolOutcome::AlreadyApplied));
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM engine_test_item")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(n, 1);
}

#[tokio::test]
async fn read_only_tool_reruns_harmlessly() {
    let (t, _g) = setup().await;
    let l = claimed(&t).await;
    let key = effect_key(&l.run_id, 1);
    for _ in 0..2 {
        let out = run_tool(
            &t.pool,
            &t.cmds,
            &t.ctx,
            &l,
            1,
            "test.read_items",
            json!({}),
        )
        .await
        .unwrap();
        assert!(matches!(out, ToolOutcome::Ran(_)));
    }
    assert!(!effect_applied(&t.pool, &key).await.unwrap());
}

#[tokio::test]
async fn effect_key_is_not_derived_from_model_output() {
    let (t, _g) = setup().await;
    let l = claimed(&t).await;
    assert_eq!(effect_key(&l.run_id, 3), format!("engine:{}:3", l.run_id.0));
    assert_eq!(effect_key(&l.run_id, 3), effect_key(&l.run_id, 3));
    assert_ne!(effect_key(&l.run_id, 3), effect_key(&l.run_id, 4));
}

#[tokio::test]
async fn run_tool_refuses_after_lease_lost() {
    let (t, _g) = setup().await;
    let l = claimed(&t).await;
    let clock2 = Arc::new(FixedClock(
        Utc.with_ymd_and_hms(2026, 12, 13, 9, 5, 0).unwrap(),
    ));
    let l2 = RunStore::new(t.pool.clone(), clock2)
        .claim_due("w2", 1)
        .await
        .unwrap()
        .remove(0);
    assert!(l2.token > l.token);
    let err = run_tool(
        &t.pool,
        &t.cmds,
        &t.ctx,
        &l,
        1,
        "test.make_item",
        json!({"name": "a"}),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, CommandError::Forbidden { ref reason } if reason == "lease lost"));
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM engine_test_item")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
    assert!(
        !effect_applied(&t.pool, &effect_key(&l.run_id, 1))
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn begin_does_not_resume_step_of_different_kind() {
    let (t, _g) = setup().await;
    let l = claimed(&t).await;
    let a = t
        .journal
        .begin(&l, StepKind::Model, &json!({"p": 1}), Provenance::Trusted)
        .await
        .unwrap();
    let b = t
        .journal
        .begin(&l, StepKind::Tool, &json!({"p": 1}), Provenance::Trusted)
        .await
        .unwrap();
    assert_eq!((a, b), (1, 2));
}

#[tokio::test]
async fn input_hash_is_stable() {
    let (t, _g) = setup().await;
    let l = claimed(&t).await;
    t.journal
        .begin(
            &l,
            StepKind::Model,
            &json!({"b": [1, {"z": null, "a": "ب"}], "a": 1.5}),
            Provenance::Trusted,
        )
        .await
        .unwrap();
    let h = &t.journal.steps(&l.run_id).await.unwrap()[0].input_hash;
    assert_eq!(
        h,
        "36cd3818cc84425b052301e09069acfd46b1c116be7fb604c4b740d4bd25f4f1"
    );
}
