//! [`Entity::GOES_WITH`](super::Entity::GOES_WITH): a record that goes when
//! the record it names goes, as any delete or erasure goes, with its own event.

use super::EntityDef;
use anyhow::{bail, ensure};
use sqlx::{AssertSqlSafe, SqliteConnection};
use std::sync::Arc;

/// The records that went along, to be announced after the commit.
pub(crate) type Gone = Vec<(Arc<EntityDef>, String)>;

/// `(id, version)` of the rows of `child` whose `field` names `id`.
pub(super) async fn rows(
    tx: &mut SqliteConnection,
    child: &EntityDef,
    field: &str,
    id: &str,
) -> anyhow::Result<Vec<(String, i64)>> {
    let sql = format!(
        "SELECT id, version FROM {} WHERE json_extract(data, '$.{field}') = ? ORDER BY id",
        child.table
    );
    let rows = sqlx::query_as(AssertSqlSafe(sql)).bind(id);
    Ok(rows.fetch_all(tx).await?)
}

/// At the start: each name is an `x-ref` field, and no chain leads back.
pub(crate) fn check(defs: &[&EntityDef]) -> anyhow::Result<()> {
    fn walk<'a>(
        defs: &[&'a EntityDef],
        def: &'a EntityDef,
        path: &mut Vec<&'a str>,
    ) -> anyhow::Result<()> {
        ensure!(
            !path.contains(&def.type_.as_str()),
            "GOES_WITH leads back to {:?}",
            def.type_
        );
        path.push(&def.type_);
        for name in def.goes_with {
            let Some(r) = def.refs.iter().find(|r| r.field == *name) else {
                bail!("{}: GOES_WITH {name:?} is not an x-ref field", def.type_);
            };
            for parent in defs.iter().filter(|d| d.type_ == r.target) {
                walk(defs, parent, path)?;
            }
        }
        path.pop();
        Ok(())
    }
    defs.iter()
        .try_for_each(|def| walk(defs, def, &mut Vec::new()))
}

/// Hangs each type under the types it goes with. Once, when all are built.
pub(crate) fn link(defs: &[Arc<EntityDef>]) {
    for parent in defs {
        let children = defs.iter().flat_map(|child| {
            let names = child.goes_with.iter().filter(|name| {
                let to = |r: &super::RefField| r.field == **name && r.target == parent.type_;
                child.refs.iter().any(to)
            });
            names.map(|name| (child.clone(), *name))
        });
        // A second build of the same definitions finds it done.
        let _ = parent.goes.set(children.collect());
    }
}
