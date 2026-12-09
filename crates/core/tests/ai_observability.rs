//! AI telemetry (`ai_invocation`, append-only) and the bot replay table
//! (`bot_turn`): schema guarantees and retention.

use chrono::{DateTime, Duration, Utc};
use ground_core::clock::{FixedClock, to_db};
use ground_core::{db, retention};
use sqlx::SqlitePool;
use std::sync::Arc;

/// The `ai_invocation` delete trigger judges age by the database's own
/// clock, so tests that delete use real time.
fn t0() -> DateTime<Utc> {
    Utc::now()
}

async fn setup() -> (tempfile::TempDir, SqlitePool) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    (dir, pool)
}

async fn insert_invocation(
    pool: &SqlitePool,
    turn_ref: &str,
    call_index: i64,
    at: DateTime<Utc>,
) -> Result<sqlx::sqlite::SqliteQueryResult, sqlx::Error> {
    sqlx::query(
        "INSERT INTO ai_invocation (at, turn_ref, call_index, conversation_id, actor_sub,
           agent_sub, list_price_rial, customer_charge_rial, status, tool_call_names)
         VALUES (?, ?, ?, 'conv-1', 'user-1', 'agent-1', 100, 100, 'ok', '[]')",
    )
    .bind(to_db(at))
    .bind(turn_ref)
    .bind(call_index)
    .execute(pool)
    .await
}

async fn count(pool: &SqlitePool, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn ai_invocation_is_append_only() {
    let (_d, pool) = setup().await;
    insert_invocation(&pool, "t1", 0, t0()).await.unwrap();

    let upd = sqlx::query("UPDATE ai_invocation SET latency_ms = 5")
        .execute(&pool)
        .await
        .unwrap_err();
    assert!(upd.to_string().contains("append-only"), "{upd}");
    let del = sqlx::query("DELETE FROM ai_invocation")
        .execute(&pool)
        .await
        .unwrap_err();
    assert!(del.to_string().contains("append-only"), "{del}");
    assert_eq!(count(&pool, "ai_invocation").await, 1);
}

#[tokio::test]
async fn ai_invocation_turn_call_unique() {
    let (_d, pool) = setup().await;
    insert_invocation(&pool, "t1", 0, t0()).await.unwrap();
    insert_invocation(&pool, "t1", 1, t0()).await.unwrap();
    insert_invocation(&pool, "t2", 0, t0()).await.unwrap();
    assert!(insert_invocation(&pool, "t1", 0, t0()).await.is_err());
}

#[tokio::test]
async fn bot_turn_state_is_checked() {
    let (_d, pool) = setup().await;
    let ins = |state: &'static str| {
        sqlx::query("INSERT INTO bot_turn (key, conversation_id, state, at) VALUES (?, 'c', ?, ?)")
            .bind(format!("u:{state}"))
            .bind(state)
            .bind(to_db(t0()))
            .execute(&pool)
    };
    ins("running").await.unwrap();
    ins("done").await.unwrap();
    assert!(ins("bogus").await.is_err());
}

#[tokio::test]
async fn retention_sweeps_bot_turn_after_90_days() {
    let (_d, pool) = setup().await;
    for (key, age) in [("u:old", 91), ("u:edge", 89)] {
        sqlx::query(
            "INSERT INTO bot_turn (key, conversation_id, state, reply_seq, at)
             VALUES (?, 'c', 'done', 2, ?)",
        )
        .bind(key)
        .bind(to_db(t0() - Duration::days(age)))
        .execute(&pool)
        .await
        .unwrap();
    }
    let report = retention::sweep(&pool, &[], Arc::new(FixedClock(t0())))
        .await
        .unwrap();
    assert_eq!(report.bot_turns, 1);
    let left: Vec<String> = sqlx::query_scalar("SELECT key FROM bot_turn")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(left, ["u:edge"]);
}

#[tokio::test]
async fn telemetry_older_than_400_days_can_be_swept() {
    let (_d, pool) = setup().await;
    insert_invocation(&pool, "old", 0, t0() - Duration::days(401))
        .await
        .unwrap();
    insert_invocation(&pool, "new", 0, t0() - Duration::days(399))
        .await
        .unwrap();
    let report = retention::sweep(&pool, &[], Arc::new(FixedClock(t0())))
        .await
        .unwrap();
    assert_eq!(report.ai_invocations, 1);
    let left: Vec<String> = sqlx::query_scalar("SELECT turn_ref FROM ai_invocation")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(left, ["new"]);
}

#[tokio::test]
async fn telemetry_younger_than_400_days_cannot_be_deleted() {
    let (_d, pool) = setup().await;
    insert_invocation(&pool, "young", 0, Utc::now() - Duration::days(399))
        .await
        .unwrap();
    insert_invocation(&pool, "old", 0, Utc::now() - Duration::days(401))
        .await
        .unwrap();
    let err = sqlx::query("DELETE FROM ai_invocation WHERE turn_ref = 'young'")
        .execute(&pool)
        .await
        .unwrap_err();
    assert!(err.to_string().contains("append-only"), "{err}");
    sqlx::query("DELETE FROM ai_invocation WHERE turn_ref = 'old'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(count(&pool, "ai_invocation").await, 1);
}
