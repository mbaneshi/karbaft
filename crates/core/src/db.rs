//! The site's SQLite database: one file per site, WAL mode, migrations embedded.

use anyhow::Context;
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use std::path::Path;
use std::time::Duration;

pub const DB_FILE: &str = "ground.db";

/// The migrations this binary carries.
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

/// `(applied, carried)`: successful migrations in the database and the
/// number this binary carries (H0-12).
pub async fn migration_status(pool: &SqlitePool) -> anyhow::Result<(i64, i64)> {
    let applied: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations WHERE success = 1")
            .fetch_one(pool)
            .await?;
    Ok((applied, MIGRATOR.iter().count() as i64))
}

/// Opens an existing site database read-only: no migrations, no create.
/// For inspection commands (`ground status`, #58).
pub async fn open_read_only(data_dir: &Path) -> anyhow::Result<SqlitePool> {
    let file = data_dir.join(DB_FILE);
    anyhow::ensure!(file.exists(), "no database at {}", file.display());
    let options = SqliteConnectOptions::new()
        .filename(file)
        .read_only(true)
        .busy_timeout(Duration::from_secs(2))
        .pragma("temp_store", "MEMORY");
    SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .context("opening database read-only")
}

pub async fn open(data_dir: &Path) -> anyhow::Result<SqlitePool> {
    std::fs::create_dir_all(data_dir)
        .with_context(|| format!("creating data dir {}", data_dir.display()))?;
    let options = SqliteConnectOptions::new()
        .filename(data_dir.join(DB_FILE))
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5))
        .foreign_keys(true)
        // the scratch image has no /tmp
        .pragma("temp_store", "MEMORY")
        // H0-4: deleted content is overwritten with zeros, so a purged
        // person's values do not linger in free pages (best effort, O3).
        .pragma("secure_delete", "ON");
    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .connect_with(options)
        .await
        .context("opening database")?;
    MIGRATOR.run(&pool).await.context("running migrations")?;
    Ok(pool)
}
