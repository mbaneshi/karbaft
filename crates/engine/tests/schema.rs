use karb_engine::schema::{self, MIGRATIONS, SETUP};
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::{Row, SqlitePool};

async fn pool() -> SqlitePool {
    SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap()
}

async fn approval_columns(pool: &SqlitePool) -> Vec<String> {
    sqlx::query("PRAGMA table_info(engine_approval)")
        .fetch_all(pool)
        .await
        .unwrap()
        .iter()
        .map(|r| r.get::<String, _>("name"))
        .collect()
}

async fn approval_count(pool: &SqlitePool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM engine_approval")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn fresh_database_ends_at_the_latest_version() {
    let pool = pool().await;
    schema::setup(&pool).await.unwrap();
    assert_eq!(
        schema::version(&pool).await.unwrap(),
        MIGRATIONS.last().unwrap().0
    );
    let cols = approval_columns(&pool).await;
    for c in ["step_no", "result", "expires_at"] {
        assert!(cols.iter().any(|x| x == c), "missing column {c}");
    }
}

#[tokio::test]
async fn phase_a_database_is_migrated_and_keeps_its_rows() {
    let pool = pool().await;
    sqlx::raw_sql(SETUP).execute(&pool).await.unwrap();
    sqlx::query(
        "INSERT INTO engine_approval
         (id, run_id, tool, input, content_hash, summary, provenance, status, requested_at)
         VALUES ('a1', 'r1', 'crm.send', '{\"x\":1}', 'h1', 'sum', 'agent', 'pending', '2026-12-13T09:00:00Z')",
    )
    .execute(&pool)
    .await
    .unwrap();

    schema::setup(&pool).await.unwrap();

    let row = sqlx::query(
        "SELECT run_id, tool, input, content_hash, summary, provenance, status, requested_at,
                step_no, result, expires_at
         FROM engine_approval WHERE id = 'a1'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(row.get::<String, _>("run_id"), "r1");
    assert_eq!(row.get::<String, _>("tool"), "crm.send");
    assert_eq!(row.get::<String, _>("input"), "{\"x\":1}");
    assert_eq!(row.get::<String, _>("content_hash"), "h1");
    assert_eq!(row.get::<String, _>("summary"), "sum");
    assert_eq!(row.get::<String, _>("provenance"), "agent");
    assert_eq!(row.get::<String, _>("status"), "pending");
    assert_eq!(row.get::<String, _>("requested_at"), "2026-12-13T09:00:00Z");
    assert!(row.get::<Option<i64>, _>("step_no").is_none());
    assert!(row.get::<Option<String>, _>("result").is_none());
    assert!(row.get::<Option<String>, _>("expires_at").is_none());
    assert_eq!(schema::version(&pool).await.unwrap(), 2);
}

#[tokio::test]
async fn setup_twice_changes_nothing() {
    let pool = pool().await;
    sqlx::raw_sql(SETUP).execute(&pool).await.unwrap();
    sqlx::query(
        "INSERT INTO engine_approval
         (id, run_id, tool, input, content_hash, summary, provenance, requested_at)
         VALUES ('a1', 'r1', 't', '{}', 'h', 's', 'p', '2026-12-13T09:00:00Z')",
    )
    .execute(&pool)
    .await
    .unwrap();
    schema::setup(&pool).await.unwrap();
    let v = schema::version(&pool).await.unwrap();
    let n = approval_count(&pool).await;
    schema::setup(&pool).await.unwrap();
    assert_eq!(schema::version(&pool).await.unwrap(), v);
    assert_eq!(approval_count(&pool).await, n);
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM engine_schema_version")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 1);
}
