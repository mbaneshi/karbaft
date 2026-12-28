//! A module's database handle (`sdk::Db`): the only way a module command
//! reads and writes, so the kernel invariant K1 holds for module code too.
//!
//! - [`Db::read`] opens a read snapshot that is always rolled back: nothing
//!   written through it survives.
//! - [`Db::write`] opens a write transaction ([`Tx`], `BEGIN IMMEDIATE`).
//!   Inside it a command writes the module's own entities (validated,
//!   reference-checked, logged, hooks run, exactly like the generated
//!   commands), writes its own side tables through [`Tx::conn`], and logs
//!   what it did with [`Tx::audit`] (field names only, never values).
//! - [`Tx::commit`] refuses a transaction that changed rows but logged no
//!   event: a module command cannot write without an audit trail.
//!
//! A command gets its `Db` once, at boot, through
//! `ModuleBuilder::command_with(|db| MyCommand { db })`.

use crate::command::CommandError;
use crate::ctx::Ctx;
use crate::entity::{EntityDef, EntityStore, ListOrder, create_in, delete_in, update_in};
use crate::eventlog::{self, NewEvent};
use crate::person_message::{GONE, NO_SENDER, Rules};
use anyhow::anyhow;
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{Sqlite, SqliteConnection, SqlitePool, Transaction};
use std::sync::Arc;

struct Inner {
    pool: SqlitePool,
    store: EntityStore,
    module: String,
    entities: Vec<Arc<EntityDef>>,
    rules: Rules,
}

/// One module's handle on the site database. Cheap to clone.
#[derive(Clone)]
pub struct Db {
    inner: Arc<Inner>,
}

impl Db {
    pub(crate) fn new(
        pool: SqlitePool,
        store: EntityStore,
        module: String,
        entities: Vec<Arc<EntityDef>>,
        rules: Rules,
    ) -> Db {
        Db {
            inner: Arc::new(Inner {
                pool,
                store,
                module,
                entities,
                rules,
            }),
        }
    }

    /// The module this handle belongs to.
    pub fn module(&self) -> &str {
        &self.inner.module
    }

    /// One of this module's entity types; `None` for any other type.
    fn def(&self, type_: &str) -> Result<Arc<EntityDef>, CommandError> {
        self.inner
            .entities
            .iter()
            .find(|d| d.type_ == type_)
            .cloned()
            .ok_or_else(|| {
                CommandError::Other(anyhow!(
                    "module {} has no entity type {type_:?} (a module writes only its own)",
                    self.inner.module
                ))
            })
    }

    /// A read snapshot. Never committed: anything written through it is
    /// rolled back when it drops.
    pub async fn read(&self) -> Result<Read, CommandError> {
        Read::begin(&self.inner.pool).await
    }

    /// A write transaction for the command `command` (recorded on every
    /// event it logs). Holds the database write lock until commit or drop
    /// (drop = rollback), so keep it short and never await a provider in it.
    pub async fn write(&self, command: &str) -> Result<Tx, CommandError> {
        let mut tx = self.inner.store.begin().await?;
        let baseline = total_changes(&mut tx).await?;
        Ok(Tx {
            tx,
            db: self.clone(),
            command: command.to_owned(),
            baseline,
            events: 0,
            emitted: Vec::new(),
        })
    }

    /// One row of this module's entity `type_`: `{id, version, data, updated_at}`.
    pub async fn get(&self, type_: &str, id: &str) -> Result<Option<Value>, CommandError> {
        let def = self.def(type_)?;
        Ok(self.inner.store.get(&def, id).await?)
    }

    /// A page of this module's entity `type_`, newest first, optionally
    /// searched by title: `{items, next}`.
    pub async fn list(
        &self,
        type_: &str,
        q: Option<&str>,
        after: Option<&str>,
        limit: u32,
    ) -> Result<Value, CommandError> {
        let def = self.def(type_)?;
        Ok(self
            .inner
            .store
            .list_ordered(&def, q, after, limit, ListOrder::Newest)
            .await?)
    }
}

impl Db {
    /// The number in the one phone field of this module's record, or `None`
    /// when the record is gone.
    async fn phone_of(
        &self,
        conn: &mut SqliteConnection,
        type_: &str,
        id: &str,
    ) -> Result<Option<String>, CommandError> {
        let def = self.def(type_)?;
        let [field] = def.phone_fields.as_slice() else {
            return Err(CommandError::Other(anyhow!(
                "{type_} needs exactly one phone field to be written to"
            )));
        };
        let row: Option<Option<String>> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT CAST(json_extract(data, '$.{field}') AS TEXT) FROM {} WHERE id = ?",
            def.table
        )))
        .bind(id)
        .fetch_optional(conn)
        .await
        .map_err(anyhow::Error::from)?;
        Ok(row.map(Option::unwrap_or_default))
    }

    /// Whether `body` may go at `now` to the person this module's record is
    /// about: the text as it would be queued, or the refusal's code. Sends
    /// nothing (see [`Tx::message_to`]).
    pub async fn may_message(
        &self,
        conn: &mut SqliteConnection,
        now: DateTime<Utc>,
        type_: &str,
        id: &str,
        body: &str,
    ) -> Result<Result<String, &'static str>, CommandError> {
        let Some(phone) = self.phone_of(conn, type_, id).await? else {
            return Ok(Err(GONE));
        };
        match &self.inner.rules {
            Some(rules) => rules.check(conn, now, &phone, body).await,
            None => Ok(Err(NO_SENDER)),
        }
    }
}

async fn total_changes(conn: &mut SqliteConnection) -> Result<i64, CommandError> {
    Ok(sqlx::query_scalar("SELECT total_changes()")
        .fetch_one(&mut *conn)
        .await
        .map_err(anyhow::Error::from)?)
}

/// A read snapshot (see [`Db::read`]).
pub struct Read {
    tx: Transaction<'static, Sqlite>,
}

impl Read {
    /// A read snapshot on `pool` (a public page's loader gets one on the
    /// server's read-only pool).
    pub async fn begin(pool: &SqlitePool) -> Result<Read, CommandError> {
        let tx = pool.begin().await.map_err(anyhow::Error::from)?;
        Ok(Read { tx })
    }

    /// For `sqlx::query(..).fetch_*(read.conn())`.
    pub fn conn(&mut self) -> &mut SqliteConnection {
        &mut self.tx
    }
}

/// What a module command did, for the event log: names, never values.
#[derive(Debug, Clone, Copy)]
pub struct Audit<'a> {
    /// The thing acted on, e.g. `deal` or `kn_index`.
    pub entity_type: &'a str,
    pub entity_id: &'a str,
    /// `<entity_type>.<verb>`, e.g. `deal.won`.
    pub event: &'a str,
    /// The names of the fields it changed.
    pub changed: &'a [&'a str],
}

/// A module's write transaction (see [`Db::write`]). Dropping it rolls
/// everything back.
pub struct Tx {
    tx: crate::db::WriteTx,
    db: Db,
    command: String,
    baseline: i64,
    events: usize,
    emitted: Vec<(Arc<EntityDef>, String, &'static str)>,
}

impl Tx {
    /// The connection, for the module's own tables (setup DDL) and reads.
    /// Every change made through it must be covered by an [`Tx::audit`] or
    /// an entity write in this transaction, or [`Tx::commit`] refuses.
    pub fn conn(&mut self) -> &mut SqliteConnection {
        &mut self.tx
    }

    /// Logs one event (hash-chained, with this transaction's command and
    /// `ctx`'s actor and cause). Field names only: no values reach the log.
    pub async fn audit(&mut self, ctx: &Ctx, a: Audit<'_>) -> Result<(), CommandError> {
        eventlog::append(
            &mut self.tx,
            ctx,
            Some(&self.command),
            NewEvent {
                entity_type: a.entity_type,
                entity_id: a.entity_id,
                event: a.event,
                before: None,
                after: None,
                changed: Some(a.changed.iter().map(|f| (*f).to_owned()).collect()),
            },
        )
        .await?;
        self.events += 1;
        Ok(())
    }

    /// Creates a row of this module's entity `type_`, exactly as
    /// `<type>.create` would (validation, references, event, `on_created`).
    pub async fn create(
        &mut self,
        ctx: &Ctx,
        type_: &str,
        data: Value,
    ) -> Result<(String, i64), CommandError> {
        let def = self.db.def(type_)?;
        let out = create_in(&mut self.tx, ctx, &def, data, &self.command).await?;
        self.events += 1;
        self.emitted.push((def, out.0.clone(), "created"));
        Ok(out)
    }

    /// Updates a row as `<type>.update` would (optimistic lock by version).
    pub async fn update(
        &mut self,
        ctx: &Ctx,
        type_: &str,
        id: &str,
        data: Value,
        version: i64,
    ) -> Result<i64, CommandError> {
        let def = self.db.def(type_)?;
        let v = update_in(
            &mut self.tx,
            ctx,
            &def,
            id,
            data,
            version,
            None,
            &self.command,
        )
        .await?;
        self.events += 1;
        self.emitted.push((def, id.to_owned(), "updated"));
        Ok(v)
    }

    /// Deletes a row as `<type>.delete` would (refused while referenced).
    pub async fn delete(
        &mut self,
        ctx: &Ctx,
        type_: &str,
        id: &str,
        version: i64,
    ) -> Result<(), CommandError> {
        let def = self.db.def(type_)?;
        delete_in(&mut self.tx, ctx, &def, id, version, &self.command).await?;
        self.events += 1;
        self.emitted.push((def, id.to_owned(), "deleted"));
        Ok(())
    }

    /// Queues `body` to the person this module's record `type_`/`id` is about,
    /// under the rules for messages of this site: the outbox id, or the
    /// refusal's code. The message goes out only if this transaction commits,
    /// and is not an event: log what the command did as for any other write.
    pub async fn message_to(
        &mut self,
        ctx: &Ctx,
        type_: &str,
        id: &str,
        body: &str,
    ) -> Result<Result<String, &'static str>, CommandError> {
        let Some(phone) = self.db.phone_of(&mut self.tx, type_, id).await? else {
            return Ok(Err(GONE));
        };
        match &self.db.inner.rules {
            Some(rules) => {
                let source = &self.db.inner.module;
                rules.send(&mut self.tx, ctx, source, &phone, body).await
            }
            None => Ok(Err(NO_SENDER)),
        }
    }

    /// Commits. Refused (and rolled back) when rows changed but no event
    /// was logged in this transaction (K1).
    pub async fn commit(mut self) -> Result<(), CommandError> {
        let now = total_changes(&mut self.tx).await?;
        if now > self.baseline && self.events == 0 {
            return Err(CommandError::Other(anyhow!(
                "{}: the transaction changed rows but logged no event; call Tx::audit (K1)",
                self.command
            )));
        }
        self.tx.commit().await.map_err(anyhow::Error::from)?;
        for (def, id, event) in &self.emitted {
            self.db.inner.store.changed(def, id, event);
        }
        Ok(())
    }
}
