//! How a list that names no order goes by the time of creation, and the
//! indexes for the orders a list can have.

use sqlx::{AssertSqlSafe, SqlitePool};

/// Made at every start, with the record's table `t`.
pub(crate) async fn indexes(pool: &SqlitePool, t: &str) -> sqlx::Result<()> {
    for (name, by) in [
        ("updated_at", "updated_at"),
        ("created_at", "created_at, id"),
    ] {
        let index = format!("CREATE INDEX IF NOT EXISTS {t}_{name} ON {t} ({by})");
        sqlx::query(AssertSqlSafe(index)).execute(pool).await?;
    }
    Ok(())
}

/// `created_at` to order by. `walk`: by its index, row after row, which is quick
/// when nothing else has to hold. Else `+` keeps the index out: SQLite would
/// walk all of it, and a search that finds nothing took up to twice as long.
pub(crate) fn by_creation(walk: bool) -> &'static str {
    if walk { "created_at" } else { "+created_at" }
}
