//! The operator's emergency edit (`karb data put`, CLI only, never over
//! HTTP): a raw column write with an operator event. The CLI takes a
//! backup before calling [`put`].

use super::catalogue::{Source, TableSpec};
use super::types::Mask;
use super::value::{Bind, bind_all, ident};
use super::{DaftarError, EVENT_ENTITY};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use serde_json::json;
use sqlx::{AssertSqlSafe, SqlitePool};

/// Sets `sets` (`column`, text value) on the row `key` of `spec` and records
/// `data.put` (table, key and column names; never the values) in the same
/// transaction; returns the event's `seq`. Values are bound as text and
/// SQLite's column affinity converts numbers. Hidden columns and key
/// columns are refused; on an entity table the raw `data` column may be
/// set, and `version` is bumped (with `updated_at`/`updated_by`) unless
/// given, so a client holding the old version gets a conflict.
pub async fn put(
    pool: &SqlitePool,
    ctx: &Ctx,
    spec: &TableSpec,
    key: &str,
    sets: &[(String, String)],
) -> Result<i64, DaftarError> {
    super::owner_only(&ctx.actor)?;
    if sets.is_empty() {
        return Err(DaftarError::invalid("/set", "required", "nothing to set"));
    }
    if spec.key.is_empty() {
        return Err(DaftarError::invalid(
            "/key",
            "no_key",
            "this table has no usable key",
        ));
    }
    let mut assignments = Vec::new();
    let mut binds = Vec::new();
    for (col, value) in sets {
        let physical = spec
            .columns
            .iter()
            .find(|c| c.source == Source::Physical(col.clone()));
        let ok = match physical {
            Some(c) => c.column.mask != Mask::Hidden && !spec.key.contains(col),
            None => spec.entity.is_some() && col == "data",
        };
        if !ok {
            return Err(DaftarError::invalid(
                "/set",
                "column",
                format!("{col} cannot be set here"),
            ));
        }
        assignments.push(format!("{} = ?", ident(col)));
        binds.push(Bind::Text(value.clone()));
    }
    let given = |c: &str| sets.iter().any(|(s, _)| s == c);
    if spec.entity.is_some() {
        let now = karb_core::clock::to_db(ctx.clock.now());
        if !given("version") {
            assignments.push("\"version\" = \"version\" + 1".to_owned());
        }
        if !given("updated_at") {
            assignments.push("\"updated_at\" = ?".to_owned());
            binds.push(Bind::Text(now));
        }
        if !given("updated_by") {
            assignments.push("\"updated_by\" = ?".to_owned());
            binds.push(Bind::Text(ctx.actor.sub.clone()));
        }
    }
    let key_binds: Vec<Bind> = if spec.key.len() == 1 {
        vec![if spec.key_is_integer(0) {
            Bind::Int(key.parse().map_err(|_| DaftarError::RowNotFound)?)
        } else {
            Bind::Text(key.to_owned())
        }]
    } else {
        let parts: Vec<serde_json::Value> =
            serde_json::from_str(key).map_err(|_| DaftarError::RowNotFound)?;
        if parts.len() != spec.key.len() {
            return Err(DaftarError::RowNotFound);
        }
        parts.iter().map(Bind::from_json).collect()
    };
    binds.extend(key_binds);
    let keys: Vec<String> = spec.key.iter().map(|k| ident(k)).collect();
    // Why direct: the operator's raw edit; the table and the columns are whichever they named at
    // run time, and a kernel call names a declared record or table.
    let sql = format!(
        "UPDATE {} SET {} WHERE ({}) = ({})",
        ident(&spec.name),
        assignments.join(", "),
        keys.join(", "),
        vec!["?"; keys.len()].join(", ")
    );
    let mut tx = karb_core::db::begin_write_in(pool).await?;
    let affected = bind_all(sqlx::query(AssertSqlSafe(sql)), &binds)
        .execute(&mut *tx)
        .await
        .map_err(|e| match e.as_database_error() {
            Some(db) => DaftarError::QueryFailed(db.message().to_owned()),
            None => DaftarError::Other(e.into()),
        })?
        .rows_affected();
    if affected == 0 {
        return Err(DaftarError::RowNotFound);
    }
    let columns: Vec<&str> = sets.iter().map(|(c, _)| c.as_str()).collect();
    let seq = eventlog::append(
        &mut tx,
        ctx,
        Some("data.put"),
        NewEvent {
            entity_type: EVENT_ENTITY,
            entity_id: &spec.name,
            event: "data.put",
            before: None,
            after: Some(json!({"table": spec.name, "key": key, "columns": columns})),
            changed: Some(columns.iter().map(|c| (*c).to_owned()).collect()),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(seq)
}
