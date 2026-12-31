//! The shape a record's data is in, kept beside the record. The database drops
//! a record's stamp on any write of its data, so a program that knows nothing
//! of stamps cannot leave a wrong one behind. No row means 0: not known.
//! Only a type with [`crate::entity::Entity::CHANGES`] is stamped. A stamp is
//! written in the transaction of the data write and AFTER it: written before,
//! the trigger removes it again.

use sqlx::{AssertSqlSafe, SqliteConnection, SqlitePool};

/// The stamps' table, and the triggers that keep `kind`'s records in `table`
/// from holding a stale one. `INSERT OR REPLACE` removes a row without running
/// a delete trigger, and `UPDATE OR REPLACE` can move a row onto another's id:
/// so there is a trigger after insert, and the one after update watches `id`.
///
/// A site keeps a trigger for ever once made. To change one, give it the next
/// number and drop the old name here (`DROP TRIGGER IF EXISTS`).
///
/// `table` and `kind` go into the text: `EntityDef::of`, which alone makes a
/// record type's names, asserts both are `^[a-z][a-z0-9_]*$`.
pub(crate) async fn ensure(pool: &SqlitePool, table: &str, kind: &str) -> anyhow::Result<()> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS record_shape (
            kind TEXT NOT NULL, id TEXT NOT NULL, shape INTEGER NOT NULL,
            PRIMARY KEY (kind, id))",
    )
    .execute(pool)
    .await?;
    for (name, after, ids) in [
        ("insert", "INSERT", "NEW.id"),
        ("update", "UPDATE OF data, id", "OLD.id, NEW.id"),
        ("delete", "DELETE", "OLD.id"),
    ] {
        sqlx::query(AssertSqlSafe(format!(
            "CREATE TRIGGER IF NOT EXISTS {table}_shape_{name}_1 AFTER {after} ON {table}
             BEGIN DELETE FROM record_shape WHERE kind = '{kind}' AND id IN ({ids}); END"
        )))
        .execute(pool)
        .await?;
    }
    Ok(())
}

pub(crate) async fn write(
    tx: &mut SqliteConnection,
    kind: &str,
    id: &str,
    shape: u32,
) -> anyhow::Result<()> {
    sqlx::query("INSERT OR REPLACE INTO record_shape (kind, id, shape) VALUES (?, ?, ?)")
        .bind(kind)
        .bind(id)
        .bind(shape)
        .execute(tx)
        .await?;
    Ok(())
}

/// The shape of the record, or 0 when it is not known.
pub async fn shape_of(pool: &SqlitePool, kind: &str, id: &str) -> anyhow::Result<u32> {
    let shape: Option<u32> =
        sqlx::query_scalar("SELECT shape FROM record_shape WHERE kind = ? AND id = ?")
            .bind(kind)
            .bind(id)
            .fetch_optional(pool)
            .await?;
    Ok(shape.unwrap_or(0))
}
