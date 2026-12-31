//! A record that belongs to a signed-in customer goes with their account:
//! deleted on the account's own transaction, exported with it, and its field
//! written by the module's own command only.

use super::{EntityDef, delete_in, is_identifier};
use crate::command::{CommandError, FieldErrors};
use crate::ctx::Ctx;
use serde_json::{Map, Value, json};
use sqlx::{AssertSqlSafe, SqliteConnection, SqlitePool};
use std::sync::Arc;

/// What becomes of a record when its customer's account goes.
#[derive(Debug, Clone, Copy)]
pub enum Customer {
    /// `field` holds the account's id and the record goes with the account;
    /// `gives` are the fields the account's export shows.
    GoesWith {
        field: &'static str,
        gives: &'static [&'static str],
    },
}

/// A declaration that does not fit its schema is a wiring bug.
pub(super) fn check(kind: &str, schema: &Value, c: Customer, intake: &[&str]) {
    let Customer::GoesWith { field, gives } = c;
    let has = |f: &str| schema["properties"].get(f).is_some();
    assert!(!gives.is_empty(), "{kind}: CUSTOMER gives nothing");
    assert!(is_identifier(field), "{kind}: CUSTOMER field {field:?}");
    for f in gives.iter().chain([&field]) {
        assert!(has(f), "{kind}: CUSTOMER names {f:?}, not in the schema");
    }
    assert!(
        !intake.contains(&field),
        "{kind}: a form may not set {field}"
    );
}

/// For every writer but the module's own: the customer's id is not set on a
/// new record, and not changed or dropped on an old one.
pub(super) fn guard(
    def: &EntityDef,
    before: Option<&Value>,
    data: &mut Value,
) -> Result<(), CommandError> {
    let Some(Customer::GoesWith { field, .. }) = def.customer else {
        return Ok(());
    };
    let set = |v: &&Value| !v.is_null() && v.as_str() != Some("");
    let was = before.and_then(|b| b.get(field)).filter(set);
    let Some(data) = data.as_object_mut() else {
        return Ok(());
    };
    let now = data.get(field).filter(set);
    if now.is_some() && now != was {
        let mut errors = FieldErrors::default();
        let message = format!("{field} is not written by hand");
        errors.insert(format!("/data/{field}"), "field.locked".into(), message);
        return Err(CommandError::Invalid(errors));
    }
    if let Some(was) = was {
        data.insert(field.to_owned(), was.clone());
    }
    Ok(())
}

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

/// `(account, records, erased)` for each account that records of `def` name
/// and that is not there; `erased`: the log says it was.
pub(crate) async fn missing(
    pool: &SqlitePool,
    def: &EntityDef,
) -> sqlx::Result<Vec<(String, i64, bool)>> {
    let Some(Customer::GoesWith { field, .. }) = def.customer else {
        return Ok(Vec::new());
    };
    sqlx::query_as(AssertSqlSafe(format!(
        "SELECT c, n, EXISTS (SELECT 1 FROM event_log WHERE entity_type = 'end_user'
            AND entity_id = c AND event IN ('end_user.erased', 'end_user.purged'))
           FROM (SELECT json_extract(data, '$.{field}') AS c, COUNT(*) AS n FROM {} GROUP BY c)
          WHERE c != '' AND c NOT IN (SELECT id FROM end_user)",
        def.table
    )))
    .fetch_all(pool)
    .await
}
