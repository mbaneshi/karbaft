//! EXPERIMENT (issue #719), not for `dev`: a port under [`EntityStore`] so
//! records and their events can be kept outside SQLite.
//!
//! Only the generated writes and `get`/`list` go through it. Hooks, settings
//! and module side tables stay on a SQLite transaction (the "side" one), so a
//! write is two commits: records and events first, then the side transaction.
//! `Db::write`, changesets, `remove`, retention, revisions, dry runs, public
//! pages and `ref_titles` still read and write SQLite directly. The SQLite
//! store itself was not moved behind the trait.

use super::{
    EntityDef, EntityStore, ListOrder, phones_in, record_version, ref_value, refuse_language_slug,
};
use crate::command::{CommandError, FieldErrors};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use anyhow::anyhow;
use async_trait::async_trait;
use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub id: String,
    pub version: i64,
    pub data: Value,
    pub search_key: String,
    pub updated_at: String,
}

/// An event as the store is asked to keep it. The values are already reduced
/// to the entity's audited fields. No sequence or hash chain: that is the
/// store's to provide.
#[derive(Debug, Clone, PartialEq)]
pub struct Logged {
    pub command: String,
    pub actor: String,
    pub entity_type: String,
    pub entity_id: String,
    pub event: String,
    pub before: Option<Value>,
    pub after: Option<Value>,
}

#[async_trait]
pub trait Records: Send + Sync {
    /// A write transaction. It must hold off other writers until it ends:
    /// the checks made through it are check-then-act.
    async fn begin(&self) -> anyhow::Result<Box<dyn RecordsTx>>;
    async fn get(&self, table: &str, id: &str) -> anyhow::Result<Option<Row>>;
    /// Every row of a table, in no particular order.
    async fn scan(&self, table: &str) -> anyhow::Result<Vec<Row>>;
}

#[async_trait]
pub trait RecordsTx: Send {
    async fn get(&mut self, table: &str, id: &str) -> anyhow::Result<Option<Row>>;
    async fn scan(&mut self, table: &str) -> anyhow::Result<Vec<Row>>;
    async fn put(&mut self, table: &str, row: Row) -> anyhow::Result<()>;
    async fn remove(&mut self, table: &str, id: &str) -> anyhow::Result<()>;
    async fn append(&mut self, event: Logged) -> anyhow::Result<()>;
    /// Dropping without this leaves nothing behind.
    async fn commit(self: Box<Self>) -> anyhow::Result<()>;
}

fn row_value(r: &Row) -> Value {
    json!({ "id": r.id, "version": r.version, "data": r.data, "updated_at": r.updated_at })
}

async fn log(
    tx: &mut dyn RecordsTx,
    ctx: &Ctx,
    def: &EntityDef,
    verb: &str,
    id: &str,
    (before, after): (Option<Value>, Option<Value>),
    command: &str,
) -> anyhow::Result<()> {
    let (before, after, changed) = eventlog::safe_payload(&def.audit_values, before, after);
    // The same event shape the SQLite log takes; `changed` is not kept.
    let e = NewEvent {
        entity_type: &def.type_,
        entity_id: id,
        event: &format!("{}.{verb}", def.type_),
        before,
        after,
        changed,
    };
    tx.append(Logged {
        command: command.to_owned(),
        actor: ctx.actor.sub.clone(),
        entity_type: e.entity_type.to_owned(),
        entity_id: e.entity_id.to_owned(),
        event: e.event.to_owned(),
        before: e.before,
        after: e.after,
    })
    .await
}

/// `check_refs`, asking the store in place of a `SELECT`.
async fn refs(
    tx: &mut dyn RecordsTx,
    def: &EntityDef,
    data: &Value,
    before: Option<&Value>,
) -> Result<(), CommandError> {
    let mut errors = FieldErrors::default();
    for r in &def.refs {
        let Some(id) = ref_value(data, &r.field) else {
            continue;
        };
        if before.and_then(|b| ref_value(b, &r.field)) == Some(id) {
            continue;
        }
        if tx.get(&r.target_table, id).await?.is_none() {
            errors.insert(
                format!("/data/{}", r.field),
                "ref".to_owned(),
                format!("no {} with id {id:?}", r.target),
            );
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(CommandError::Invalid(errors))
    }
}

fn guard(row: Option<Row>, expected_version: i64) -> Result<Row, CommandError> {
    match row {
        None => Err(CommandError::EntityNotFound),
        Some(r) if r.version != expected_version => {
            Err(CommandError::EntityConflict { current: r.version })
        }
        Some(r) => Ok(r),
    }
}

pub(super) async fn create(
    store: &EntityStore,
    records: &dyn Records,
    ctx: &Ctx,
    def: &EntityDef,
    data: Value,
    op: &str,
) -> Result<(String, i64), CommandError> {
    let command = format!("{}.{op}", def.type_);
    let mut tx = records.begin().await?;
    let mut side = store.begin().await?;
    let base = crate::settings::base_lang_in(&mut side).await?;
    let lang = ctx.lang.unwrap_or(base);
    let phones = phones_in(&mut side).await?;
    let data = def.validate(data, lang, phones)?;
    refuse_language_slug(def, &data, None)?;
    refs(tx.as_mut(), def, &data, None).await?;
    let id = ctx.ids.new_id();
    let row = Row {
        id: id.clone(),
        version: 1,
        search_key: def.key_of(&data),
        updated_at: crate::clock::to_db(ctx.clock.now()),
        data: data.clone(),
    };
    tx.put(&def.table, row).await?;
    let values = (None, Some(data.clone()));
    log(tx.as_mut(), ctx, def, "created", &id, values, &command).await?;
    record_version(&mut side, ctx, def, &id, 1, &data, None).await?;
    (def.on_created)(&mut side, ctx, &id, &data).await?;
    // Crash or failure between these two: the record and its event are kept,
    // whatever the hook wrote is lost.
    tx.commit().await?;
    side.commit().await.map_err(anyhow::Error::from)?;
    store.changed(def, &id, "created");
    Ok((id, 1))
}

#[allow(clippy::too_many_arguments)]
pub(super) async fn update(
    store: &EntityStore,
    records: &dyn Records,
    ctx: &Ctx,
    def: &EntityDef,
    id: &str,
    data: Value,
    expected_version: i64,
    ops: Option<&Value>,
) -> Result<i64, CommandError> {
    let command = format!("{}.update", def.type_);
    let mut tx = records.begin().await?;
    let mut side = store.begin().await?;
    let lang = ctx
        .lang
        .unwrap_or(crate::settings::base_lang_in(&mut side).await?);
    let phones = phones_in(&mut side).await?;
    let data = def.validate(data, lang, phones)?;
    let found = tx.get(&def.table, id).await?;
    let before = found.as_ref().map(|r| r.data.clone());
    refuse_language_slug(def, &data, before.as_ref())?;
    refs(tx.as_mut(), def, &data, before.as_ref()).await?;
    let mut row = guard(found, expected_version)?;
    row.version += 1;
    row.search_key = def.key_of(&data);
    row.updated_at = crate::clock::to_db(ctx.clock.now());
    row.data = data.clone();
    let version = row.version;
    tx.put(&def.table, row).await?;
    let values = (before, Some(data.clone()));
    log(tx.as_mut(), ctx, def, "updated", id, values, &command).await?;
    record_version(&mut side, ctx, def, id, version, &data, ops).await?;
    (def.on_updated)(&mut side, ctx, id, &data).await?;
    tx.commit().await?;
    side.commit().await.map_err(anyhow::Error::from)?;
    store.changed(def, id, "updated");
    Ok(version)
}

pub(super) async fn delete(
    store: &EntityStore,
    records: &dyn Records,
    ctx: &Ctx,
    def: &EntityDef,
    id: &str,
    expected_version: i64,
) -> Result<(), CommandError> {
    let command = format!("{}.delete", def.type_);
    let mut tx = records.begin().await?;
    let mut side = store.begin().await?;
    let row = guard(tx.get(&def.table, id).await?, expected_version)?;
    for b in &def.referenced_by {
        let count = tx
            .scan(&b.table)
            .await?
            .iter()
            .filter(|r| ref_value(&r.data, &b.field) == Some(id))
            .count() as i64;
        if count > 0 {
            return Err(CommandError::EntityReferenced {
                by: b.type_.clone(),
                field: b.field.clone(),
                count,
            });
        }
    }
    if !def.held_by().is_empty() || def.versioned {
        return Err(anyhow!("held_by and versioned deletes are not ported").into());
    }
    tx.remove(&def.table, id).await?;
    let values = (Some(row.data), None);
    log(tx.as_mut(), ctx, def, "deleted", id, values, &command).await?;
    (def.on_deleted)(&mut side, ctx, id).await?;
    tx.commit().await?;
    side.commit().await.map_err(anyhow::Error::from)?;
    store.changed(def, id, "deleted");
    Ok(())
}

pub(super) async fn get(
    records: &dyn Records,
    def: &EntityDef,
    id: &str,
) -> anyhow::Result<Option<Value>> {
    Ok(records.get(&def.table, id).await?.as_ref().map(row_value))
}

/// The whole table, filtered and sorted here: the port has no query.
pub(super) async fn list(
    records: &dyn Records,
    def: &EntityDef,
    q: Option<&str>,
    after: Option<&str>,
    limit: u32,
    order: ListOrder,
) -> anyhow::Result<Value> {
    let limit = limit.clamp(1, 200) as usize;
    let key = q.map(crate::text::search_key).filter(|k| !k.is_empty());
    let mut rows = records.scan(&def.table).await?;
    rows.retain(|r| key.as_ref().is_none_or(|k| r.search_key.contains(k)));
    let cursor = |r: &Row| match order {
        ListOrder::Newest => r.id.clone(),
        _ => format!("{}|{}", r.updated_at, r.id),
    };
    match order {
        ListOrder::Newest => rows.sort_by(|a, b| b.id.cmp(&a.id)),
        ListOrder::UpdatedAsc => rows.sort_by_key(cursor),
        ListOrder::UpdatedDesc => rows.sort_by_key(|r| std::cmp::Reverse(cursor(r))),
    }
    if let Some(after) = after {
        rows.retain(|r| match order {
            ListOrder::UpdatedAsc => cursor(r).as_str() > after,
            _ => cursor(r).as_str() < after,
        });
    }
    let next = (rows.len() > limit).then(|| cursor(&rows[limit - 1]));
    rows.truncate(limit);
    Ok(json!({ "items": rows.iter().map(row_value).collect::<Vec<_>>(), "next": next }))
}
