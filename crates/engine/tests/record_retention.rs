//! Records of finished runs are removed after 90 days (issue #834, founder
//! decision F-2a); unfinished ones and what a pending approval needs never.

use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::clock::{FixedClock, to_db};
use karb_core::ctx::Ctx;
use karb_engine::{
    EngineConfig, NewRun, RunStore, Started, Swept, load_dir, schema, sweep_records,
};
use serde_json::json;
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;
use std::path::Path;
use std::sync::Arc;

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 23, 9, 0, 0).unwrap()
}

async fn pool() -> SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    karb_core::db::MIGRATOR.run(&pool).await.unwrap();
    schema::setup(&pool).await.unwrap();
    pool
}

/// A run in `status`, last changed `days` ago, with one step and one spend.
async fn run(pool: &SqlitePool, id: &str, status: &str, days: i64) {
    let at = to_db(now() - Duration::days(days));
    sqlx::query(
        "INSERT INTO engine_run (id, role, pack, config_hash, code_version, status, input,
                                 max_turns, budget_usd_micros, spent_usd_micros,
                                 created_at, updated_at)
         VALUES (?1, 'r', 'p', 'h', '0', ?2, '{}', 1, 0, 0, ?3, ?3)",
    )
    .bind(id)
    .bind(status)
    .bind(&at)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO engine_step (run_id, step_no, kind, input_hash, provenance, status,
                                  started_at)
         VALUES (?, 1, 'model', 'h', 'internal', 'done', ?)",
    )
    .bind(id)
    .bind(&at)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO engine_spend (run_id, role, usd_micros, at) VALUES (?, 'r', 1, ?)")
        .bind(id)
        .bind(&at)
        .execute(pool)
        .await
        .unwrap();
}

async fn approval(pool: &SqlitePool, run: &str, status: &str) {
    let at = to_db(now() - Duration::days(200));
    sqlx::query(
        "INSERT INTO proposal (id, origin, key, command, input, content_hash, summary,
                               provenance, effect_key, proposed_by, status, created_at,
                               expires_at)
         VALUES ('p-' || ?1, 'engine', ?1 || ':1', 'c', '{}', 'h', 's', 'trusted', ?1, 'u',
                 ?2, ?3, ?3)",
    )
    .bind(run)
    .bind(status)
    .bind(&at)
    .execute(pool)
    .await
    .unwrap();
}

async fn ids(pool: &SqlitePool, sql: &'static str) -> Vec<String> {
    sqlx::query_scalar(sql).fetch_all(pool).await.unwrap()
}

const RUNS: &str = "SELECT id FROM engine_run ORDER BY id";

#[tokio::test]
async fn finished_runs_older_than_ninety_days_are_swept() {
    let pool = pool().await;
    for status in ["done", "failed", "cancelled", "over_budget"] {
        run(&pool, status, status, 91).await;
    }
    run(&pool, "young", "done", 89).await;
    approval(&pool, "done", "approved").await;
    approval(&pool, "young", "rejected").await;

    let swept = sweep_records(&pool, now()).await.unwrap();

    assert_eq!(
        swept,
        Swept {
            runs: 4,
            steps: 4,
            approvals: 1,
            ..Swept::default()
        }
    );
    assert_eq!(ids(&pool, RUNS).await, ["young"]);
    assert_eq!(
        ids(&pool, "SELECT run_id FROM engine_step").await,
        ["young"]
    );
    assert_eq!(ids(&pool, "SELECT id FROM proposal").await, ["p-young"]);
    // What the budgets read stays.
    assert_eq!(ids(&pool, "SELECT run_id FROM engine_spend").await.len(), 5);
    assert_eq!(sweep_records(&pool, now()).await.unwrap(), Swept::default());
}

/// The mark a later turn of the conversation reads stays while the history
/// it speaks of does.
#[tokio::test]
async fn a_run_that_had_a_document_stays_while_its_conversation_does() {
    let pool = pool().await;
    for (id, input) in [
        ("asked", r#"{"conversation_id": "c1", "document": "f"}"#),
        ("later", r#"{"conversation_id": "c1", "after_document": 1}"#),
        ("plain", r#"{"conversation_id": "c1", "after_document": 0}"#),
    ] {
        run(&pool, id, "done", 91).await;
        sqlx::query("UPDATE engine_run SET kind = 'chat', input = ? WHERE id = ?")
            .bind(input)
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
    }
    sqlx::query(
        "INSERT INTO agent_message (conversation_id, owner, seq, role, content, at)
         VALUES ('c1', 'u', 1, 'user', '{}', ?)",
    )
    .bind(to_db(now()))
    .execute(&pool)
    .await
    .unwrap();

    assert_eq!(sweep_records(&pool, now()).await.unwrap().runs, 1);
    assert_eq!(ids(&pool, RUNS).await, ["asked", "later"]);

    sqlx::query("DELETE FROM agent_message")
        .execute(&pool)
        .await
        .unwrap();
    // A change still waiting for the owner keeps them too: it says it was
    // made from a file.
    sqlx::query(
        "INSERT INTO changeset (id, status, summary, ops, base, proposed_by, conversation_id,
                                created_at)
         VALUES ('cs', 'proposed', 's', '[]', '{}', 'u', 'c1', ?)",
    )
    .bind(to_db(now()))
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(sweep_records(&pool, now()).await.unwrap().runs, 0);
    sqlx::query("UPDATE changeset SET status = 'rejected'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(sweep_records(&pool, now()).await.unwrap().runs, 2);
}

#[tokio::test]
async fn unfinished_runs_are_never_swept() {
    let pool = pool().await;
    for status in ["queued", "running", "parked", "waiting"] {
        run(&pool, status, status, 400).await;
    }
    assert_eq!(sweep_records(&pool, now()).await.unwrap(), Swept::default());
    assert_eq!(ids(&pool, RUNS).await.len(), 4);
}

#[tokio::test]
async fn a_run_with_a_pending_approval_is_kept() {
    let pool = pool().await;
    run(&pool, "a", "cancelled", 200).await;
    // Its neighbour by name must not be held by that approval.
    run(&pool, "a1", "done", 200).await;
    approval(&pool, "a", "pending").await;

    let swept = sweep_records(&pool, now()).await.unwrap();

    assert_eq!((swept.runs, swept.approvals), (1, 0));
    assert_eq!(ids(&pool, RUNS).await, ["a"]);
    assert_eq!(ids(&pool, "SELECT id FROM proposal").await, ["p-a"]);
}

#[tokio::test]
async fn a_swept_workflow_run_keeps_its_key() {
    let pool = pool().await;
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/config");
    let (config, hash): (EngineConfig, _) = load_dir(&fixture).unwrap();
    let clock = Arc::new(FixedClock(now()));
    let runs = RunStore::new(pool.clone(), clock.clone());
    let ctx = Ctx {
        lang: None,
        actor: karb_core::auth::Actor::system(),
        clock,
        ids: Arc::new(karb_core::ids::UuidV7),
        cause: None,
    };
    let start = || {
        runs.start(
            &ctx,
            Started {
                config: &config,
                run: NewRun {
                    role: "r".into(),
                    pack: "p".into(),
                    config_hash: hash.as_str().to_owned(),
                    code_version: "0".into(),
                    input: json!({}),
                    max_turns: 1,
                    budget_usd_micros: 0,
                },
                owner_sub: "u".into(),
                workflow: "w".into(),
                key: Some("lead:1".into()),
            },
        )
    };
    let (first, started) = start().await.unwrap();
    assert!(started);
    sqlx::query("UPDATE engine_run SET status = 'done', updated_at = ?")
        .bind(to_db(now() - Duration::days(91)))
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(sweep_records(&pool, now()).await.unwrap().runs, 1);

    let (again, started) = start().await.unwrap();

    assert!(!started);
    assert_eq!(again, first);
    assert!(ids(&pool, RUNS).await.is_empty());
}

/// One finished chat run whose input is no JSON stays, because nobody can say
/// whether it had a document. The other old runs go, one that is no chat with
/// whatever input it has, and nothing else does.
#[tokio::test]
async fn an_unreadable_run_keeps_only_itself() {
    let pool = pool().await;
    for (id, days) in [
        ("odd", 91),
        ("sound", 91),
        ("odd-run", 91),
        ("asked", 91),
        ("young", 89),
    ] {
        run(&pool, id, "done", days).await;
    }
    let asked = r#"{"conversation_id": "c1", "document": "f", "after_document": 0}"#;
    for (id, input) in [("odd", "{cut off"), ("asked", asked)] {
        sqlx::query("UPDATE engine_run SET kind = 'chat', input = ? WHERE id = ?")
            .bind(input)
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
    }
    sqlx::query("UPDATE engine_run SET input = '{cut off' WHERE id = 'odd-run'")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO agent_message (conversation_id, owner, seq, role, content, at)
         VALUES ('c1', 'u', 1, 'user', '{}', ?)",
    )
    .bind(to_db(now()))
    .execute(&pool)
    .await
    .unwrap();
    for (runs, failed) in [(2, false), (0, true)] {
        let swept = sweep_records(&pool, now()).await.unwrap();
        assert_eq!((swept.runs, swept.unreadable), (runs, 1));
        assert_eq!(swept.failed(), failed);
        assert_eq!(ids(&pool, RUNS).await, ["asked", "odd", "young"]);
    }
}
