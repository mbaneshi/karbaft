//! H0-6: consistent backups and their rotation (D3/FD-11: 30 days).
//!
//! `VACUUM INTO` copies a single transaction snapshot, so a backup is
//! consistent while the site keeps serving, and it carries no free pages
//! (nothing deleted lingers in it). Files are named
//! `ground-<UTC YYYYMMDDTHHMMSSZ>.db`; rotation only ever touches names of
//! exactly that shape.

use anyhow::{Context, bail};
use chrono::{DateTime, NaiveDateTime, Utc};
use sqlx::SqlitePool;
use std::path::{Path, PathBuf};

const PREFIX: &str = "ground-";
const SUFFIX: &str = ".db";
const STAMP: &str = "%Y%m%dT%H%M%SZ";

/// Writes a backup of `pool` into `dir` (created if missing) and returns
/// its path. Refuses to overwrite an existing backup.
pub async fn backup_into(
    pool: &SqlitePool,
    dir: &Path,
    now: DateTime<Utc>,
) -> anyhow::Result<PathBuf> {
    std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    let name = format!("{PREFIX}{}{SUFFIX}", now.format(STAMP));
    let file = dir.join(&name);
    if file.exists() {
        bail!("{} already exists", file.display());
    }
    // Written under a temporary name and renamed, so a crash mid-copy
    // never leaves a file that looks like a finished backup.
    let partial = dir.join(format!(".{name}.partial"));
    let _ = std::fs::remove_file(&partial);
    let target = partial
        .to_str()
        .context("backup path is not valid UTF-8")?
        .to_owned();
    sqlx::query("VACUUM INTO ?")
        .bind(&target)
        .execute(pool)
        .await
        .context("VACUUM INTO")?;
    std::fs::rename(&partial, &file)?;
    // The dashboard shows the newest backup's age from this row (the
    // server cannot read the backup folder). A failed mark never fails a
    // backup that landed.
    if let Err(e) = record(pool, now).await {
        tracing::warn!(error = %e, "backup taken, but its time was not recorded");
    }
    Ok(file)
}

/// Records `at` as the newest backup's time (`backup_mark`).
pub async fn record(pool: &SqlitePool, at: DateTime<Utc>) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO backup_mark (id, at) VALUES (1, ?) \
         ON CONFLICT(id) DO UPDATE SET at = excluded.at WHERE excluded.at > backup_mark.at",
    )
    .bind(crate::clock::to_db(at))
    .execute(pool)
    .await?;
    Ok(())
}

/// When the newest recorded backup was taken, if one was.
pub async fn last_recorded(pool: &SqlitePool) -> anyhow::Result<Option<DateTime<Utc>>> {
    let at: Option<String> = sqlx::query_scalar("SELECT at FROM backup_mark WHERE id = 1")
        .fetch_optional(pool)
        .await?;
    Ok(at
        .as_deref()
        .and_then(|t| DateTime::parse_from_rfc3339(t).ok())
        .map(|t| t.with_timezone(&Utc)))
}

/// Deletes this tool's backups in `dir` taken before `older_than`; returns
/// what it removed. Any other file is left alone.
pub fn rotate(dir: &Path, older_than: DateTime<Utc>) -> anyhow::Result<Vec<PathBuf>> {
    let mut removed = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(taken) = name.to_str().and_then(taken_at) else {
            continue;
        };
        if taken < older_than && entry.file_type()?.is_file() {
            std::fs::remove_file(entry.path())?;
            removed.push(entry.path());
        }
    }
    removed.sort();
    Ok(removed)
}

/// When the newest of this tool's backups in `dir` was taken, if any.
pub fn latest(dir: &Path) -> anyhow::Result<Option<DateTime<Utc>>> {
    let mut newest = None;
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(taken) = name.to_str().and_then(taken_at) else {
            continue;
        };
        if entry.file_type()?.is_file() && newest.is_none_or(|n| taken > n) {
            newest = Some(taken);
        }
    }
    Ok(newest)
}

fn taken_at(name: &str) -> Option<DateTime<Utc>> {
    let stamp = name.strip_prefix(PREFIX)?.strip_suffix(SUFFIX)?;
    NaiveDateTime::parse_from_str(stamp, STAMP)
        .ok()
        .map(|t| t.and_utc())
}
