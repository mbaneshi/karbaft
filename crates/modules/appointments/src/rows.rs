//! One field of one service, location or provider row, and the rows of those
//! three tables, for the server's public booking pages and its delivery
//! check. **Direct calls from the server** (`karb-server`'s
//! `booking_facts.rs`), not commands: they are asked while the module is
//! switched off too. They read only this module's tables.

use karb_core::sdk::{SqliteConnection, sqlx};

/// The kind of row a field is read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Service,
    Location,
    Provider,
}

impl Row {
    fn table(self) -> &'static str {
        match self {
            Row::Service => "appointments_service",
            Row::Location => "appointments_location",
            Row::Provider => "appointments_provider",
        }
    }
}

/// One field of one row as text, if the row and the field exist. `field` is a
/// literal at every call, never input.
pub async fn row_field(
    conn: &mut SqliteConnection,
    row: Row,
    id: &str,
    field: &str,
) -> sqlx::Result<Option<String>> {
    let table = row.table();
    let sql = format!("SELECT json_extract(data, '$.{field}') FROM {table} WHERE id = ?");
    Ok(
        sqlx::query_scalar::<_, Option<String>>(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .fetch_optional(conn)
            .await?
            .flatten(),
    )
}

/// Every stored row of locations, providers and services, as `(kind, data)`
/// with the data as stored (JSON text), in that order. A table this site does
/// not have is skipped.
pub async fn sample_rows(conn: &mut SqliteConnection) -> sqlx::Result<Vec<(&'static str, String)>> {
    let mut out = Vec::new();
    for row in [Row::Location, Row::Provider, Row::Service] {
        let table = row.table();
        let what = match row {
            Row::Location => "location",
            Row::Provider => "provider",
            Row::Service => "service",
        };
        let there: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?)",
        )
        .bind(table)
        .fetch_one(&mut *conn)
        .await?;
        if !there {
            continue;
        }
        let rows: Vec<String> =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT data FROM {table}")))
                .fetch_all(&mut *conn)
                .await?;
        out.extend(rows.into_iter().map(|data| (what, data)));
    }
    Ok(out)
}
