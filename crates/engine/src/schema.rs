//! Engine-owned DDL, idempotent, run at every boot. Tables are `engine_*`;
//! nothing here touches the frozen core migrations.

use sqlx::SqlitePool;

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

pub async fn setup(pool: &SqlitePool) -> anyhow::Result<()> {
    sqlx::raw_sql(SETUP).execute(pool).await?;
    Ok(())
}
