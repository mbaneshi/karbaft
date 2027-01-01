//! `RunStore::end_owned_by` (issue #834): a person who is switched off has
//! no run left working for them.

use chrono::{TimeZone, Utc};
use karb_core::auth::Actor;
use karb_core::clock::FixedClock;
use karb_core::command::CommandError;
use karb_core::ctx::Ctx;
use karb_core::proposal::{ApproveGuard, Proposals};
use karb_engine::{Control, EngineGuard, Lease, RunId, RunStatus, RunStore, schema};
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;
use std::sync::Arc;

struct T {
    pool: SqlitePool,
    runs: RunStore,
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
        Utc.with_ymd_and_hms(2026, 12, 23, 9, 0, 0).unwrap(),
    ));
    T {
        runs: RunStore::new(pool.clone(), clock.clone()),
        ctx: Ctx {
            lang: None,
            actor: Actor::system(),
            clock,
            ids: Arc::new(karb_core::ids::UuidV7),
            cause: None,
        },
        pool,
    }
}

/// A run of `owner` with what was written in its input and one step, leased
/// under token 1 when it is `running`.
async fn run(t: &T, id: &str, owner: &str, kind: &str, status: &str) {
    sqlx::query(
        "INSERT INTO engine_run (id, role, pack, config_hash, code_version, status, input,
                                 max_turns, budget_usd_micros, spent_usd_micros, created_at,
                                 updated_at, owner_sub, kind, start_key, workflow, parked_on,
                                 wake_at, lease_worker, lease_token, lease_expires_at)
         VALUES (?1, 'r', 'p', 'h', '0', ?3, json_object('text', 'SECRET'), 1, 0, 0,
                 '2026-12-23T08:00:00.000Z', '2026-12-23T08:00:00.000Z', ?2, ?4, 'k-' || ?1,
                 'w', CASE ?3 WHEN 'parked' THEN 'approval:p-' || ?1 END,
                 CASE ?3 WHEN 'waiting' THEN '2026-12-23T08:00:00.000Z' END,
                 'w1', 1, '2999-01-01T00:00:00.000Z')",
    )
    .bind(id)
    .bind(owner)
    .bind(status)
    .bind(kind)
    .execute(&t.pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO engine_step (run_id, step_no, kind, input_hash, provenance, output, status,
                                  started_at)
         VALUES (?, 1, 'model', 'h', 'internal', '\"SECRET\"', 'done',
                 '2026-12-23T08:00:00.000Z')",
    )
    .bind(id)
    .execute(&t.pool)
    .await
    .unwrap();
}

async fn text(t: &T, sql: &'static str, id: &str) -> Option<String> {
    sqlx::query_scalar(sql)
        .bind(id)
        .fetch_one(&t.pool)
        .await
        .unwrap()
}

async fn key(t: &T, id: &str) -> Option<String> {
    text(t, "SELECT start_key FROM engine_run WHERE id = ?", id).await
}

async fn status(t: &T, id: &str) -> RunStatus {
    t.runs.get(&RunId(id.into())).await.unwrap().unwrap().status
}

#[tokio::test]
async fn every_unfinished_run_of_the_owner_is_cancelled() {
    let t = setup().await;
    for s in ["queued", "running", "parked", "waiting", "done", "failed"] {
        run(&t, s, "gone", "run", s).await;
    }
    run(&t, "other", "stays", "run", "running").await;

    assert_eq!(t.runs.end_owned_by(&t.ctx, "gone").await.unwrap(), 4);

    for id in ["queued", "running", "parked", "waiting"] {
        let run = t.runs.get(&RunId(id.into())).await.unwrap().unwrap();
        assert_eq!(run.status, RunStatus::Cancelled, "{id}");
        assert_eq!((run.lease_token, run.lease_expires_at), (2, None), "{id}");
        assert_eq!((run.parked_on, run.wake_at), (None, None), "{id}");
        // A workflow's key and input are its own: only a chat run loses them.
        assert!(run.start_key.is_some(), "{id}");
        assert_eq!(run.input["text"], "SECRET", "{id}");
    }
    assert_eq!(status(&t, "done").await, RunStatus::Done);
    assert_eq!(status(&t, "failed").await, RunStatus::Failed);
    assert_eq!(status(&t, "other").await, RunStatus::Running);
    assert!(
        t.runs
            .claim_due("w2", 10)
            .await
            .unwrap()
            .iter()
            .all(|l| l.run_id.0 == "other")
    );
    // Twice is safe.
    assert_eq!(t.runs.end_owned_by(&t.ctx, "gone").await.unwrap(), 0);
}

#[tokio::test]
async fn a_worker_still_on_the_run_is_fenced() {
    let t = setup().await;
    run(&t, "a", "gone", "run", "running").await;
    let lease = Lease {
        run_id: RunId("a".into()),
        worker: "w1".into(),
        token: 1,
        expires_at: Utc.with_ymd_and_hms(2999, 1, 1, 0, 0, 0).unwrap(),
    };

    t.runs.end_owned_by(&t.ctx, "gone").await.unwrap();

    assert!(!t.runs.renew(&lease).await.unwrap());
    assert!(
        !t.runs
            .set_status(&lease, RunStatus::Done, None, None)
            .await
            .unwrap()
    );
    assert_eq!(status(&t, "a").await, RunStatus::Cancelled);
}

#[tokio::test]
async fn a_chat_run_loses_its_text_and_its_key() {
    let t = setup().await;
    run(&t, "c", "gone", "chat", "running").await;
    sqlx::query(
        "UPDATE engine_run SET input = json_set(input, '$.later', 'mark-1',
             '$.conversation_id', 'c1', '$.after_document', 1)",
    )
    .execute(&t.pool)
    .await
    .unwrap();

    t.runs.end_owned_by(&t.ctx, "gone").await.unwrap();

    let input = text(&t, "SELECT input FROM engine_run WHERE id = ?", "c").await;
    let input: serde_json::Value = serde_json::from_str(&input.unwrap()).unwrap();
    // What the program reads the row by, and nothing else.
    assert_eq!(
        input,
        serde_json::json!({"text": "", "conversation_id": "c1", "after_document": 1})
    );
    let output = text(&t, "SELECT output FROM engine_step WHERE run_id = ?", "c").await;
    assert_eq!(output, None);
    assert_eq!(key(&t, "c").await, None);
}

#[tokio::test]
async fn a_chat_run_that_filed_something_keeps_its_key() {
    let t = setup().await;
    run(&t, "changeset", "gone", "chat", "running").await;
    run(&t, "proposal", "gone", "chat", "running").await;
    run(&t, "turn", "gone", "chat", "running").await;
    sqlx::query(
        "INSERT INTO event_log (id, at, entity_type, entity_id, event, prev_hash, hash, cause)
         VALUES ('e', '2026-12-23T08:00:00.000Z', 'changeset', 'x', 'changeset.proposed',
                 'p', 'h', 'engine:changeset:2:for:gone')",
    )
    .execute(&t.pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO proposal (id, origin, key, command, content_hash, provenance, effect_key,
                               proposed_by, created_at, expires_at)
         VALUES ('p', 'assistant', 'proposal:0', 'c', 'h', 'internal', 'e', 'u',
                 '2026-12-23T08:00:00.000Z', '2026-12-30T08:00:00.000Z')",
    )
    .execute(&t.pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO engine_chat_turn (run_id, key, conversation_id, owner_sub, reply_seq,
                                       proposal_ids, at)
         VALUES ('turn', 'k-turn', 'c', 'gone', 1, '[]', '2026-12-23T08:00:00.000Z')",
    )
    .execute(&t.pool)
    .await
    .unwrap();

    t.runs.end_owned_by(&t.ctx, "gone").await.unwrap();

    for id in ["changeset", "proposal", "turn"] {
        assert_eq!(key(&t, id).await, Some(format!("k-{id}")), "{id}");
        assert_eq!(status(&t, id).await, RunStatus::Cancelled, "{id}");
    }
    // Nothing new was filed.
    let filed: (i64, i64) = sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM proposal), (SELECT COUNT(*) FROM engine_chat_turn)",
    )
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(filed, (1, 1));
}

#[tokio::test]
async fn a_pending_approval_of_an_ended_run_can_no_longer_be_approved() {
    let t = setup().await;
    run(&t, "a", "gone", "run", "parked").await;
    sqlx::query(
        "INSERT INTO proposal (id, origin, key, command, input, content_hash, summary,
                               provenance, effect_key, proposed_by, created_at, expires_at)
         VALUES ('p-a', 'engine', 'a:1', 'c', '{}', 'h', 's', 'trusted', 'e', 'u',
                 '2026-12-23T08:00:00.000Z', '2026-12-30T08:00:00.000Z')",
    )
    .execute(&t.pool)
    .await
    .unwrap();
    // The run has no workflow, so only its state decides.
    sqlx::query("UPDATE engine_run SET workflow = NULL")
        .execute(&t.pool)
        .await
        .unwrap();
    let clock = t.ctx.clock.clone();
    let proposals = Proposals::new(t.pool.clone(), clock.clone());
    let guard = EngineGuard::new(t.pool.clone(), Control::new(t.pool.clone(), clock));
    let pending = proposals.pending(Some("engine")).await.unwrap();
    assert!(guard.may_approve(&pending[0]).await.is_ok());

    t.runs.end_owned_by(&t.ctx, "gone").await.unwrap();

    let refused = guard.may_approve(&pending[0]).await.unwrap_err();
    let CommandError::Invalid(fields) = refused else {
        panic!("{refused:?}");
    };
    assert_eq!(
        fields.codes.get("").map(String::as_str),
        Some("approval.stale")
    );
}

#[tokio::test]
async fn a_chat_run_that_began_to_settle_keeps_its_key() {
    let t = setup().await;
    run(&t, "a", "gone", "chat", "running").await;
    sqlx::query(
        "INSERT INTO engine_step (run_id, step_no, kind, input_hash, provenance, status,
                                  started_at)
         VALUES ('a', 2, 'handoff', 'h', 'internal', 'started', '2026-12-23T08:00:00.000Z')",
    )
    .execute(&t.pool)
    .await
    .unwrap();

    assert_eq!(t.runs.end_owned_by(&t.ctx, "gone").await.unwrap(), 1);

    assert_eq!(key(&t, "a").await.as_deref(), Some("k-a"));
}
