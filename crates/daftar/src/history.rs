//! A row's history (ruling 5): the `revisions` table's versions joined with
//! the event log, masked by the same rules as browse.
//!
//! Today only settings write into `revisions`, and keep there a value only
//! for the fields of the group's `AUDIT_VALUES` (#603); entities keep
//! their history in the event log, whose payload holds exactly the
//! entity's `AUDIT_VALUES` (the fields browse shows), so the visible cells
//! are complete and every other field is masked either way. Revision
//! values are never unmasked here.

use super::DaftarError;
use super::catalogue::{Source, TableSpec};
use super::types::{Cell, HistoryEntry, Mask, RowHistory};
use serde_json::Value;
use sqlx::SqlitePool;
use std::collections::BTreeMap;

type EventRow = (i64, String, Option<String>, String, Option<String>);

/// Newest first. An unknown key gives an empty history (a deleted row's
/// history stays readable).
pub async fn history(
    pool: &SqlitePool,
    spec: &TableSpec,
    key: &str,
) -> Result<RowHistory, DaftarError> {
    let entity_type = spec
        .entity
        .as_ref()
        .map_or_else(|| spec.name.clone(), |d| d.type_.clone());
    let events: Vec<EventRow> = sqlx::query_as(
        "SELECT seq, at, actor, event, after FROM event_log
         WHERE entity_type = ? AND entity_id = ? ORDER BY seq",
    )
    .bind(&entity_type)
    .bind(key)
    .fetch_all(pool)
    .await?;
    let revisions: Vec<(i64, String, Option<String>, String)> = sqlx::query_as(
        "SELECT version, at, author, value FROM revisions
         WHERE entity IN (?, ?) AND entity_id = ? ORDER BY at, version",
    )
    .bind(&entity_type)
    .bind(&spec.name)
    .bind(key)
    .fetch_all(pool)
    .await?;
    // A revision's stored value is shown as the table's `value` column
    // would be (settings: masked); never unmasked here.
    let revision_cell = |text: &str| match spec.column("value").map(|c| c.column.mask) {
        Some(Mask::Visible) => Cell::Value {
            value: serde_json::from_str(text).unwrap_or_else(|_| Value::String(text.to_owned())),
        },
        Some(Mask::Hidden) => Cell::Hidden,
        _ => Cell::Masked,
    };
    let mut used = vec![false; revisions.len()];
    let mut items = Vec::new();
    let mut version = 0i64;
    let prefix = format!("{entity_type}.");
    for (seq, at, actor, event, after) in events {
        let verb = event
            .strip_prefix(&prefix)
            .or_else(|| event.rsplit_once('.').map(|(_, v)| v))
            .unwrap_or(&event)
            .to_owned();
        match verb.as_str() {
            "created" => version = 1,
            "updated" => version += 1,
            _ => {}
        }
        let mut cells = BTreeMap::new();
        if let Some(def) = &spec.entity {
            let after: Option<Value> = after.as_deref().and_then(|t| serde_json::from_str(t).ok());
            if let Some(after) = after.filter(|_| verb == "created" || verb == "updated") {
                for c in &spec.columns {
                    let Source::DataField(f) = &c.source else {
                        continue;
                    };
                    let cell = if c.column.mask == Mask::Visible
                        && def.audit_values.iter().any(|a| a == f)
                    {
                        Cell::Value {
                            value: after.get(f).cloned().unwrap_or(Value::Null),
                        }
                    } else {
                        Cell::Masked
                    };
                    cells.insert(c.column.name.clone(), cell);
                }
            }
        }
        // The revision written in the same transaction: same author, and
        // the same version (counted from the log) or the same time.
        let matched = revisions
            .iter()
            .enumerate()
            .find(|(i, r)| !used[*i] && r.2 == actor && (r.0 == version || r.1 == at));
        let mut entry_version = version;
        if let Some((i, r)) = matched {
            used[i] = true;
            entry_version = r.0;
            cells.insert("value".to_owned(), revision_cell(&r.3));
        }
        items.push(HistoryEntry {
            version: entry_version,
            at,
            actor: actor.unwrap_or_else(|| "system".to_owned()),
            event: verb,
            event_seq: Some(seq),
            cells,
        });
    }
    for (i, (v, at, author, value)) in revisions.iter().enumerate() {
        if used[i] {
            continue;
        }
        let mut cells = BTreeMap::new();
        cells.insert("value".to_owned(), revision_cell(value));
        items.push(HistoryEntry {
            version: *v,
            at: at.clone(),
            actor: author.clone().unwrap_or_else(|| "system".to_owned()),
            event: if *v == 1 { "created" } else { "updated" }.to_owned(),
            event_seq: None,
            cells,
        });
    }
    items.sort_by(|a, b| {
        (b.at.as_str(), b.event_seq.unwrap_or(0)).cmp(&(a.at.as_str(), a.event_seq.unwrap_or(0)))
    });
    Ok(RowHistory { items })
}
