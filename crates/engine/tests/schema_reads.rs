//! A connection that last looked at the tables before a schema step added
//! columns still reads runs and steps afterwards. The ladder is empty until the
//! lock, so the step is made by hand here.

use karb_core::clock::SystemClock;
use karb_engine::{RunId, journal::Journal, run::RunStore, schema};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::sync::Arc;

#[tokio::test]
async fn a_connection_from_before_a_schema_step_reads_runs() {
    let dir = tempfile::tempdir().unwrap();
    let pool = SqlitePoolOptions::new()
        .max_connections(2)
        .connect_with(
            SqliteConnectOptions::new()
                .filename(dir.path().join("t.db"))
                .create_if_missing(true),
        )
        .await
        .unwrap();
    karb_core::db::MIGRATOR.run(&pool).await.unwrap();
    schema::setup(&pool).await.unwrap();
    // This connection now knows the tables as they are before the step.
    let mut early = pool.acquire().await.unwrap();
    sqlx::query("SELECT id FROM engine_run")
        .fetch_all(&mut *early)
        .await
        .unwrap();
    sqlx::raw_sql(
        "ALTER TABLE engine_run ADD COLUMN of_a_later_step TEXT;
         ALTER TABLE engine_step ADD COLUMN of_a_later_step TEXT;",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO engine_run (id, role, pack, config_hash, code_version, status, input,
                                 max_turns, budget_usd_micros, created_at, updated_at)
         VALUES ('r1', 'a', 'p', 'h', 'v', 'done', '{}', 1, 1,
                 '2026-12-24T00:00:00Z', '2026-12-24T00:00:00Z')",
    )
    .execute(&pool)
    .await
    .unwrap();
    // Hold the other one, so the reads below use the early one.
    let later = pool.acquire().await.unwrap();
    drop(early);
    let id = RunId("r1".to_owned());
    let run = RunStore::new(pool.clone(), Arc::new(SystemClock))
        .get(&id)
        .await
        .unwrap();
    assert_eq!(run.unwrap().id, id);
    let steps = Journal::new(pool.clone(), Arc::new(SystemClock))
        .steps(&id)
        .await
        .unwrap();
    assert!(steps.is_empty());
    drop(later);
}
