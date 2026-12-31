//! The records that belong to signed-in customers ([`Customer`]): deleted on
//! the account's own transaction, exported with it, and swept daily.

use crate::ctx::Ctx;
use crate::entity::{Customer, EntityDef, delete_in};
use serde_json::{Map, Value, json};
use sqlx::{AssertSqlSafe, SqliteConnection, SqlitePool};
use std::sync::Arc;

/// `(id, version, data, created_at, updated_at)` of `subject`'s records.
type Row = (String, i64, String, String, String);

async fn rows(tx: &mut SqliteConnection, def: &EntityDef, subject: &str) -> sqlx::Result<Vec<Row>> {
    let Some(Customer::GoesWith { field, .. }) = def.customer else {
        return Ok(Vec::new());
    };
    sqlx::query_as(AssertSqlSafe(format!(
        "SELECT id, version, data, created_at, updated_at FROM {}
          WHERE json_extract(data, '$.{field}') = ? ORDER BY created_at, id",
        def.table
    )))
    .bind(subject)
    .fetch_all(tx)
    .await
}

/// Whether any record still belongs to `subject`.
pub(crate) async fn holds(
    pool: &SqlitePool,
    defs: &[Arc<EntityDef>],
    subject: &str,
) -> anyhow::Result<bool> {
    let mut conn = pool.acquire().await?;
    for def in defs {
        if !rows(&mut conn, def, subject).await?.is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Deletes every record of `subject`, each as any delete goes.
pub(crate) async fn erase_in(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    defs: &[Arc<EntityDef>],
    subject: &str,
    command: &str,
) -> anyhow::Result<()> {
    for def in defs {
        for (id, version, ..) in rows(tx, def, subject).await? {
            delete_in(tx, ctx, def, &id, version, command).await?;
        }
    }
    Ok(())
}

/// `{type: [..]}` with what each type `gives` and the two times.
pub(crate) async fn export_in(
    tx: &mut SqliteConnection,
    defs: &[Arc<EntityDef>],
    subject: &str,
) -> anyhow::Result<Value> {
    let mut out = Map::new();
    for def in defs {
        let Some(Customer::GoesWith { gives, .. }) = def.customer else {
            continue;
        };
        let mut list = Vec::new();
        for (_, _, data, created_at, updated_at) in rows(tx, def, subject).await? {
            let data: Value = serde_json::from_str(&data)?;
            let mut row: Map<_, _> = gives
                .iter()
                .filter_map(|f| Some(((*f).to_owned(), data.get(f)?.clone())))
                .collect();
            row.insert("created_at".into(), json!(created_at));
            row.insert("updated_at".into(), json!(updated_at));
            list.push(Value::Object(row));
        }
        out.insert(def.type_.clone(), Value::Array(list));
    }
    Ok(Value::Object(out))
}

/// The daily safety net, `(gone, unowned)`: the records of an account the log
/// says was erased go (their module was not in the build that day). One whose
/// account is missing with no such line stays, and is counted so that somebody
/// sees it: a site restored or moved without its accounts keeps its records.
pub(crate) async fn sweep(
    pool: &SqlitePool,
    defs: &[Arc<EntityDef>],
    ctx: &Ctx,
) -> anyhow::Result<(u64, u64)> {
    let (mut gone, mut unowned) = (0, 0);
    for def in defs {
        let Some(Customer::GoesWith { field, .. }) = def.customer else {
            continue;
        };
        let missing: Vec<(String, i64, bool)> = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT c, n, EXISTS (SELECT 1 FROM event_log WHERE entity_type = 'end_user'
                AND entity_id = c AND event IN ('end_user.erased', 'end_user.purged'))
               FROM (SELECT json_extract(data, '$.{field}') AS c, COUNT(*) AS n FROM {} GROUP BY c)
              WHERE c != '' AND c NOT IN (SELECT id FROM end_user)",
            def.table
        )))
        .fetch_all(pool)
        .await?;
        for (subject, n, erased) in missing {
            if !erased {
                unowned += n.unsigned_abs();
                continue;
            }
            let mut tx = crate::db::begin_write_in(pool).await?;
            let one = std::slice::from_ref(def);
            erase_in(&mut tx, ctx, one, &subject, "retention.sweep").await?;
            tx.commit().await?;
            gone += n.unsigned_abs();
        }
    }
    Ok((gone, unowned))
}
