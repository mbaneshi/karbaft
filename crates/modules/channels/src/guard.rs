//! The seal: threads and messages are written only by this module's own
//! commands. Right before its `tx.create`, `tx.update` or `tx.delete` a
//! command writes a seal row ([`sealed`]); the entity hook of that same write
//! consumes it ([`consume`]). The seal table is not an entity and has no
//! command, so the generic `<type>.create/update/delete` commands, which
//! reach the hooks with no seal, are refused. A seal lives and dies inside one
//! transaction; [`check_consumed`] fails the command if a write left one.

use karb_core::sdk::{CommandError, SqliteConnection, anyhow, sqlx};

pub(crate) const SETUP: &str = "
    CREATE TABLE IF NOT EXISTS channels_seal (kind TEXT NOT NULL);
    DELETE FROM channels_seal;";

/// Writes a seal for the one entity write that follows; `kind` is the
/// entity type being written.
pub(crate) async fn sealed(tx: &mut SqliteConnection, kind: &str) -> Result<(), CommandError> {
    sqlx::query("INSERT INTO channels_seal (kind) VALUES (?)")
        .bind(kind)
        .execute(tx)
        .await
        .map_err(anyhow::Error::from)?;
    Ok(())
}

/// Fails the command if a seal was left unused.
pub(crate) async fn check_consumed(tx: &mut SqliteConnection) -> Result<(), CommandError> {
    let (left,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM channels_seal")
        .fetch_one(tx)
        .await
        .map_err(anyhow::Error::from)?;
    if left != 0 {
        return Err(CommandError::Other(anyhow::anyhow!(
            "channels: a seal was left unused"
        )));
    }
    Ok(())
}

/// The entity hooks' side: takes the seal of `kind`, or refuses the write.
pub(crate) async fn consume(tx: &mut SqliteConnection, kind: &str) -> anyhow::Result<()> {
    let n = sqlx::query(
        "DELETE FROM channels_seal WHERE rowid =
             (SELECT rowid FROM channels_seal WHERE kind = ? LIMIT 1)",
    )
    .bind(kind)
    .execute(tx)
    .await?
    .rows_affected();
    if n != 1 {
        anyhow::bail!("channels: written only by its own commands");
    }
    Ok(())
}
