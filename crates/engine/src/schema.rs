//! Engine-owned DDL, idempotent, run at every boot. Tables are `engine_*`;
//! nothing here touches the frozen core migrations.

use sqlx::SqlitePool;

/// Version 1 baseline. Never edit; add a step to `MIGRATIONS`.
pub const SETUP: &str = "
CREATE TABLE IF NOT EXISTS engine_run (
    id TEXT PRIMARY KEY,
    role TEXT NOT NULL,
    pack TEXT NOT NULL,
    config_hash TEXT NOT NULL,
    code_version TEXT NOT NULL,
    status TEXT NOT NULL,
    input TEXT NOT NULL,
    wake_at TEXT,
    parked_on TEXT,
    lease_worker TEXT,
    lease_token INTEGER NOT NULL DEFAULT 0,
    lease_expires_at TEXT,
    max_turns INTEGER NOT NULL,
    budget_usd_micros INTEGER NOT NULL,
    spent_usd_micros INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS engine_run_status_wake ON engine_run (status, wake_at);
CREATE TABLE IF NOT EXISTS engine_step (
    run_id TEXT NOT NULL,
    step_no INTEGER NOT NULL,
    kind TEXT NOT NULL,
    input_hash TEXT NOT NULL,
    provenance TEXT NOT NULL,
    output TEXT,
    status TEXT NOT NULL,
    cost_usd_micros INTEGER NOT NULL DEFAULT 0,
    attrs TEXT NOT NULL DEFAULT '{}',
    started_at TEXT NOT NULL,
    finished_at TEXT,
    PRIMARY KEY (run_id, step_no)
);
CREATE TABLE IF NOT EXISTS engine_approval (
    id TEXT PRIMARY KEY,
    run_id TEXT NOT NULL,
    tool TEXT NOT NULL,
    input TEXT NOT NULL,
    content_hash TEXT NOT NULL,
    summary TEXT NOT NULL,
    provenance TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    requested_at TEXT NOT NULL,
    decided_at TEXT,
    decided_by TEXT
);
CREATE INDEX IF NOT EXISTS engine_approval_status ON engine_approval (status, requested_at);
CREATE TABLE IF NOT EXISTS engine_config_version (
    hash TEXT PRIMARY KEY,
    body TEXT NOT NULL,
    loaded_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS engine_spend (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id TEXT NOT NULL,
    role TEXT NOT NULL,
    usd_micros INTEGER NOT NULL,
    rial INTEGER,
    at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS engine_spend_at ON engine_spend (at);
CREATE TABLE IF NOT EXISTS engine_alert_sent (
    \"window\" TEXT NOT NULL,
    kind TEXT NOT NULL,
    threshold INTEGER NOT NULL,
    PRIMARY KEY (\"window\", kind, threshold)
);
CREATE TABLE IF NOT EXISTS engine_cap_raise (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    role_or_global TEXT NOT NULL,
    day TEXT NOT NULL,
    usd_micros INTEGER NOT NULL,
    by TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS engine_cap_raise_key ON engine_cap_raise (role_or_global, day);
CREATE TABLE IF NOT EXISTS engine_control (
    key TEXT PRIMARY KEY,
    value INTEGER NOT NULL,
    set_by TEXT NOT NULL,
    set_at TEXT NOT NULL
);
";

/// Ordered schema steps applied on top of `SETUP` (version 1). Versions are
/// strictly ascending and start at 2. Each step runs in its own transaction
/// together with the version bump.
pub const MIGRATIONS: &[(i64, &str)] = &[
    (
        2,
        "
ALTER TABLE engine_approval ADD COLUMN step_no INTEGER;
ALTER TABLE engine_approval ADD COLUMN result TEXT;
ALTER TABLE engine_approval ADD COLUMN expires_at TEXT;
",
    ),
    (
        3,
        "
ALTER TABLE engine_run ADD COLUMN owner_sub TEXT;
ALTER TABLE engine_run ADD COLUMN workflow TEXT;
ALTER TABLE engine_run ADD COLUMN start_key TEXT;
CREATE UNIQUE INDEX engine_run_start_key ON engine_run (workflow, start_key)
    WHERE start_key IS NOT NULL;
CREATE TABLE engine_workflow (
    name TEXT PRIMARY KEY,
    enabled INTEGER NOT NULL,
    owner_sub TEXT NOT NULL,
    set_at TEXT NOT NULL
);
",
    ),
    (
        4,
        "
ALTER TABLE engine_run ADD COLUMN kind TEXT NOT NULL DEFAULT 'run';
CREATE UNIQUE INDEX engine_run_chat_key ON engine_run (kind, start_key)
    WHERE kind = 'chat';
",
    ),
    (
        5,
        "
CREATE TABLE engine_chat_turn (
    run_id TEXT PRIMARY KEY,
    key TEXT UNIQUE,
    conversation_id TEXT NOT NULL,
    owner_sub TEXT NOT NULL,
    reply_seq INTEGER NOT NULL,
    changeset_id TEXT,
    proposal_ids TEXT NOT NULL,
    at TEXT NOT NULL
);
",
    ),
    (
        6,
        "
CREATE TABLE engine_run_key (
    workflow TEXT NOT NULL,
    start_key TEXT NOT NULL,
    run_id TEXT NOT NULL,
    PRIMARY KEY (workflow, start_key)
);
",
    ),
];

/// Create the baseline, then bring the database up to the latest version.
/// Safe to call any number of times.
pub async fn setup(pool: &SqlitePool) -> anyhow::Result<()> {
    debug_assert!(
        MIGRATIONS.first().is_none_or(|m| m.0 == 2)
            && MIGRATIONS.windows(2).all(|w| w[0].0 < w[1].0),
        "MIGRATIONS must be strictly ascending from 2"
    );
    sqlx::raw_sql(SETUP).execute(pool).await?;
    sqlx::raw_sql("CREATE TABLE IF NOT EXISTS engine_schema_version (version INTEGER NOT NULL)")
        .execute(pool)
        .await?;
    sqlx::raw_sql(
        "INSERT INTO engine_schema_version (version)
         SELECT 1 WHERE NOT EXISTS (SELECT 1 FROM engine_schema_version)",
    )
    .execute(pool)
    .await?;
    for (target, sql) in MIGRATIONS {
        let mut conn = pool.acquire().await?;
        sqlx::raw_sql("BEGIN IMMEDIATE").execute(&mut *conn).await?;
        let step = async {
            let current: i64 = sqlx::query_scalar("SELECT MAX(version) FROM engine_schema_version")
                .fetch_one(&mut *conn)
                .await?;
            if current < *target {
                sqlx::raw_sql(*sql).execute(&mut *conn).await?;
                sqlx::query("UPDATE engine_schema_version SET version = ?")
                    .bind(*target)
                    .execute(&mut *conn)
                    .await?;
            }
            anyhow::Ok(())
        }
        .await;
        match step {
            Ok(()) => {
                sqlx::raw_sql("COMMIT").execute(&mut *conn).await?;
            }
            Err(e) => {
                let _ = sqlx::raw_sql("ROLLBACK").execute(&mut *conn).await;
                return Err(e);
            }
        }
    }
    Ok(())
}

/// Current schema version; a database with no version row is at version 1.
pub async fn version(pool: &SqlitePool) -> anyhow::Result<i64> {
    let v: Option<i64> = sqlx::query_scalar("SELECT MAX(version) FROM engine_schema_version")
        .fetch_one(pool)
        .await?;
    Ok(v.unwrap_or(1))
}
