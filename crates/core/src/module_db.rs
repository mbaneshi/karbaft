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
use crate::payment::{GatewayAnswer, Payments, RecordPayment};
use anyhow::anyhow;
use serde_json::Value;
use sqlx::{Sqlite, SqliteConnection, SqlitePool, Transaction};
use std::sync::{Arc, OnceLock};

struct Inner {
    pool: SqlitePool,
    store: EntityStore,
    module: String,
    entities: Vec<Arc<EntityDef>>,
    payments: Arc<OnceLock<Payments>>,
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
        payments: Arc<OnceLock<Payments>>,
    ) -> Db {
        Db {
            inner: Arc::new(Inner {
                pool,
                store,
                module,
                entities,
                payments,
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

    fn payments(&self) -> Result<&Payments, CommandError> {
        let missing = || CommandError::CapabilityMissing("payments".into());
        self.inner.payments.get().ok_or_else(missing)
    }

    /// Every payment attempt for one of this module's records, newest first.
    pub async fn payments_of(
        &self,
        type_: &str,
        record_id: &str,
    ) -> Result<Vec<RecordPayment>, CommandError> {
        self.def(type_)?;
        self.payments()?
            .record_payments(Some(type_), Some(record_id))
            .await
    }

    /// The payments for this module's `type_` records that the owner has to
    /// check or return: captured but not marked on the record, sent back, or
    /// open with a gateway no longer in use. `payment.held` lists all types.
    pub async fn held_payments(&self, type_: &str) -> Result<Vec<RecordPayment>, CommandError> {
        self.def(type_)?;
        self.payments()?.record_payments(Some(type_), None).await
    }

    /// Asks the gateway again about a verified payment (people only). Never
    /// call it inside a write transaction.
    pub async fn ask_payment(
        &self,
        ctx: &Ctx,
        type_: &str,
        payment_id: &str,
    ) -> Result<GatewayAnswer, CommandError> {
        self.def(type_)?;
        self.payments()?.ask_again(ctx, type_, payment_id).await
    }

    /// Tells the site's listeners about committed entity writes.
    pub(crate) fn changed(&self, emitted: &[Emitted]) {
        for (def, id, event) in emitted {
            self.inner.store.changed(def, id, event);
        }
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
    tx: Transaction<'static, Sqlite>,
    db: Db,
    command: String,
    baseline: i64,
    events: usize,
    emitted: Vec<Emitted>,
}

/// An entity write to announce after the commit.
pub(crate) type Emitted = (Arc<EntityDef>, String, &'static str);

impl Tx {
    /// A module's handle on a transaction the kernel owns (a payment's hook);
    /// [`Tx::into_parts`] takes it back.
    pub(crate) fn over(tx: Transaction<'static, Sqlite>, db: Db, command: &str) -> Tx {
        Tx {
            tx,
            db,
            command: command.to_owned(),
            baseline: 0,
            events: 0,
            emitted: Vec::new(),
        }
    }

    pub(crate) fn into_parts(self) -> (Transaction<'static, Sqlite>, Vec<Emitted>) {
        (self.tx, self.emitted)
    }

    pub(crate) fn module(&self) -> &str {
        self.db.module()
    }

    /// The kernel logged an event of its own on this transaction.
    pub(crate) fn logged(&mut self) {
        self.events += 1;
    }

    /// Opens a payment of `amount_rial` for this module's record: the attempt
    /// is written on this transaction, which is committed, and only then is the
    /// gateway asked. Returns where to send the payer. A record has one open
    /// attempt: asking again returns its page. The type must be declared with
    /// `ModuleBuilder::payable`; agents are refused. The amount comes from the
    /// record, never from the request.
    pub async fn commit_for_payment(
        self,
        ctx: &Ctx,
        type_: &str,
        record_id: &str,
        amount_rial: i64,
    ) -> Result<String, CommandError> {
        let payments = self.db.payments()?.clone();
        payments
            .commit_record(self, ctx, type_, record_id, amount_rial)
            .await
    }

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
        self.db.changed(&self.emitted);
        Ok(())
    }
}
