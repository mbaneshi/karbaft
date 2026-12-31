//! Old values leave the settings' history at the server's start, and only
//! there (#603).

use karb_core::config::Config;
use karb_core::module::Capabilities;
use karb_server::app::{build_app_with, build_state};
use sqlx::SqlitePool;

const OLD: &str = r#"{"sms_phone":"09121110001"}"#;

async fn kept(pool: &SqlitePool) -> String {
    sqlx::query_scalar("SELECT value FROM revisions WHERE id = 'old'")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn only_the_servers_start_cleans_and_a_failure_does_not_stop_it() {
    let dir = tempfile::tempdir().unwrap();
    let config = || Config::minimal(dir.path());
    let command = || build_state(config(), karb_modules::all(), Capabilities::default());
    let start = || build_app_with(config(), karb_modules::all(), Capabilities::default());
    let pool = command().await.unwrap().pool;
    sqlx::query(
        "INSERT INTO revisions (id, entity, entity_id, version, value, author, at)
         VALUES ('old', 'settings', 'notify', 1, ?, 'a', '2026-01-01T00:00:00.000Z')",
    )
    .bind(OLD)
    .execute(&pool)
    .await
    .unwrap();

    // A one-shot command, the one that says "back up first" among them.
    command().await.unwrap();
    assert_eq!(kept(&pool).await, OLD);

    let stop = "CREATE TRIGGER stop BEFORE UPDATE ON revisions
                BEGIN SELECT RAISE(ABORT, 'stopped'); END";
    sqlx::raw_sql(stop).execute(&pool).await.unwrap();
    let _ = start().await.unwrap();
    assert_eq!(kept(&pool).await, OLD);

    sqlx::raw_sql("DROP TRIGGER stop")
        .execute(&pool)
        .await
        .unwrap();
    let _ = start().await.unwrap();
    assert_eq!(kept(&pool).await, r#"{"sms_phone":null}"#);
}
