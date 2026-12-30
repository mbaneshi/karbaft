//! Drops a record's side rows, apart from `side_table` to close no circle.

use sqlx::{AssertSqlSafe, SqliteConnection};

pub(crate) async fn drop_of(
    tx: &mut SqliteConnection,
    tables: &[(&str, &str)],
    id: &str,
) -> anyhow::Result<()> {
    for (table, key) in tables {
        let sql = format!("DELETE FROM {table} WHERE {key} = ?");
        sqlx::query(AssertSqlSafe(sql))
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    Ok(())
}
