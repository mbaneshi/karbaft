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

use crate::asked::Asked;
use crate::auth::ActorKind;
use crate::capability::SmsNow;
use crate::capability::{Capabilities, files::Files};
use crate::clock::{Clock, is_db_time, to_db};
use crate::command::{CommandError, ErasedCommand};
use crate::ctx::Ctx;
use crate::customer::Customer;
use crate::entity::commands::keep_owner;
use crate::entity::{
    EntityDef, EntityStore, ListOrder, create_in, delete_in, forget_in, update_in,
};
use crate::eventlog::{self, NewEvent};
use crate::inbox_item::{InboxView, Waits};
use crate::jobs::Once;
use crate::record_hook::RecordHook;
use crate::record_type::{Commanded, Sees};
use crate::records::{Find, Records};
use crate::side_table::SideTable;
use anyhow::Context;
use anyhow::anyhow;
use async_trait::async_trait;
use serde_json::Value;
use sqlx::{Sqlite, SqliteConnection, SqlitePool, Transaction};
use std::sync::Arc;

struct Inner {
    pool: SqlitePool,
    store: EntityStore,
    module: String,
    own: Own,
    caps: Capabilities,
    reads: Arc<dyn Answers>,
}

/// Whose rows `ctx`'s caller reaches, of a type with `CUSTOMER`.
pub(crate) fn sees(ctx: &Ctx) -> Sees {
    match ctx.actor.kind {
        ActorKind::Human | ActorKind::System => Sees::All,
        ActorKind::Visitor => match ctx.actor.customer() {
            Some(id) => Sees::Own(id.to_owned()),
            None => Sees::Nothing,
        },
        ActorKind::Agent => Sees::Unsaid,
    }
}

/// One module's handle on the site database. Cheap to clone.
#[derive(Clone)]
pub struct Db {
    inner: Arc<Inner>,
    /// Every change of a write must be in the module's unlogged tables.
    quiet: bool,
    sees: Sees,
}

impl Db {
    pub(crate) fn new(
        pool: SqlitePool,
        store: EntityStore,
        module: String,
        own: Own,
        caps: Capabilities,
        reads: Arc<dyn Answers>,
    ) -> Db {
        Db {
            quiet: false,
            sees: Sees::default(),
            inner: Arc::new(Inner {
                pool,
                store,
                module,
                own,
                caps,
                reads,
            }),
        }
    }

    /// This handle as `ctx`'s caller. Of a type with `CUSTOMER` a customer
    /// then reaches their own rows, another's being not found; staff and
    /// jobs all of them; a visitor none. Without it such a type is refused.
    /// Its `read`, `write`, `get` and every read they make take the caller
    /// along, a named read of another module too. `conn` does not: a module
    /// with such a type uses none. A side table's row has no owner: get the
    /// record through `records` first, then what stands beside it.
    pub fn caller(&self, ctx: &Ctx) -> Db {
        let sees = sees(ctx);
        Db {
            inner: self.inner.clone(),
            quiet: self.quiet,
            sees,
        }
    }

    /// Whether the site has `name`, in the words of a manifest's `requires`.
    pub fn has(&self, name: &str) -> bool {
        self.inner.caps.has(name)
    }

    /// The site's files, to keep one or read a public picture. Not for an
    /// address for a key: its handle notes only what needs no event.
    pub fn files(&self) -> Result<Files, CommandError> {
        let files = self.inner.caps.files().filter(|_| !self.quiet);
        files.ok_or_else(|| CommandError::CapabilityMissing("files".into()))
    }

    /// An SMS that goes out at once and is kept nowhere: for a text that holds
    /// a token or a code, which the outbox would store. It does not ask the
    /// recipient's "no", so it is never for news or advertising. Who calls it
    /// is listed by file in `tests/sms_now.rs`.
    ///
    /// Call it outside a `Tx`, with what the send means already written: a
    /// rollback takes no message back.
    pub fn sms(&self) -> Result<SmsNow, CommandError> {
        let sms = Some(self.inner.caps.sms()).filter(|s| s.configured() && !self.quiet);
        sms.map(SmsNow::new)
            .ok_or_else(|| CommandError::CapabilityMissing("sms".into()))
    }

    /// The same for an address, which is handed only their reading half.
    pub(crate) fn pictures(&self) -> Option<Files> {
        self.inner.caps.files()
    }

    /// The agent's door, for a command that must know what it would offer.
    pub fn agent(&self) -> ModuleAgent<'_> {
        ModuleAgent(&*self.inner.reads)
    }

    /// The module this handle belongs to.
    pub fn module(&self) -> &str {
        &self.inner.module
    }

    /// One of this module's entity types; `None` for any other type.
    fn def(&self, type_: &str) -> Result<Arc<EntityDef>, CommandError> {
        self.inner
            .own
            .0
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
        let mut read = Read::begin(&self.inner.pool).await?;
        let door = (self.inner.reads.clone(), self.inner.module.clone());
        read.hand = (self.inner.own.clone(), Some(door));
        read.sees = self.sees.clone();
        Ok(read)
    }

    /// This handle as an address for a key holds it: it writes the module's
    /// unlogged tables and nothing else, whatever event it logs.
    pub(crate) fn quiet_only(mut self) -> Db {
        self.quiet = true;
        self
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
            unlogged: 0,
            conned: false,
            emitted: Vec::new(),
        })
    }

    /// One row of this module's entity `type_`: `{id, version, data, updated_at}`.
    pub async fn get(&self, type_: &str, id: &str) -> Result<Option<Value>, CommandError> {
        let def = self.def(type_)?;
        let row = self.inner.store.get(&def, id).await?;
        let Some(Customer::GoesWith { field, .. }) = def.customer else {
            return Ok(row);
        };
        match &self.sees {
            Sees::All => Ok(row),
            Sees::Own(own) => Ok(row.filter(|r| r["data"][field] == own.as_str())),
            Sees::Nothing => Ok(None),
            Sees::Unsaid => Err(Sees::unsaid(type_).into()),
        }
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
        // The page does not narrow: a customer asks `read().records()`.
        if def.customer.is_some() {
            match self.sees {
                Sees::All => {}
                Sees::Unsaid => return Err(Sees::unsaid(type_).into()),
                _ => return Err(anyhow!("{type_}: a customer asks read().records()").into()),
            }
        }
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

/// Answers [`Read::ask`] for the module `asker`: `named_read`, which this file
/// does not name.
#[async_trait]
pub(crate) trait Answers: Send + Sync {
    async fn answer(
        &self,
        read: &mut Read,
        asker: &str,
        name: &str,
        narrow: Value,
    ) -> Result<Option<Value>, CommandError>;

    /// Whether the record type has a public rule; `None`: no such type.
    fn public(&self, type_: &str) -> Option<bool>;
}

/// The agent's door from inside a module's command ([`Db::agent`]).
pub struct ModuleAgent<'a>(&'a dyn Answers);

impl ModuleAgent<'_> {
    /// Whether this record type has a public rule; `None`: no such type. A key
    /// that sees published records only never reads a type without one.
    pub fn published(&self, type_: &str) -> Option<bool> {
        self.0.public(type_)
    }
}

/// A module's own record types, side tables, (once built) commands with the site's clock, and the
/// settings groups it declares.
pub(crate) type Own = (Vec<Arc<EntityDef>>, Vec<SideTable>, Arc<Commanded>, Groups);
pub(crate) type Groups = Vec<&'static str>;

/// Whose read it is: what is the module's own, and whom it asks as which module
/// (`None`: nobody, it is begun from a pool or is itself answering).
pub(crate) type Hand = (Own, Option<(Arc<dyn Answers>, String)>);

/// Says once which commands are a module's, with the clock an expiry is read by.
pub(crate) fn commanded(own: &Own, clock: &Arc<dyn Clock>, built: &[Box<dyn ErasedCommand>]) {
    let names = built.iter().map(|c| c.name().to_owned()).collect();
    own.2.get_or_init(|| (clock.clone(), names));
}

/// Who a read of one's own is for: from their session, never from what was
/// sent.
#[derive(Clone)]
pub struct Me {
    /// The person's id.
    pub id: String,
    pub now: chrono::DateTime<chrono::Utc>,
}

/// A read snapshot (see [`Db::read`]).
pub struct Read {
    tx: Transaction<'static, Sqlite>,
    pub(crate) sees: Sees,
    pub(crate) hand: Hand,
    pub(crate) inbox: Option<Arc<dyn Waits>>,
    /// Set for a read of one's own, and whether its load asked for it.
    pub(crate) me: Option<Me>,
    pub(crate) asked_me: bool,
}

impl Read {
    /// A read snapshot on `pool` (a public page's loader gets one on the
    /// server's read-only pool).
    pub async fn begin(pool: &SqlitePool) -> Result<Read, CommandError> {
        let tx = pool.begin().await.map_err(anyhow::Error::from)?;
        Ok(Read {
            tx,
            sees: Sees::default(),
            hand: Hand::default(),
            inbox: None,
            me: None,
            asked_me: false,
        })
    }

    /// Who reads their own, in the load of a `NamedRead::mine`: an error
    /// anywhere else.
    pub fn me(&mut self) -> Result<Me, CommandError> {
        let Some(me) = self.me.clone() else {
            let reason = "read.me() is for a read of one's own".to_owned();
            return Err(CommandError::Forbidden { reason });
        };
        self.asked_me = true;
        Ok(me)
    }

    /// Everything that waits for who asks (`Inbox::waiting`); only a read an
    /// address began holds the inbox.
    pub async fn inbox(&mut self, asker: &impl Asked) -> Result<InboxView, CommandError> {
        let inbox = self.inbox.clone();
        let inbox = inbox.ok_or_else(|| anyhow!("this read holds no inbox"))?;
        Ok(inbox.answer(asker.asked()).await)
    }

    /// The module's own records; none on a read begun from a pool.
    pub fn records(&mut self) -> Records<'_> {
        let own = self.hand.0.0.iter().map(|d| d.record_type());
        Records::new(&mut self.tx, own, self.sees.clone())
    }

    /// The row of one of the module's side tables under `key`.
    pub async fn row(&mut self, t: &SideTable, key: &str) -> Result<Option<Value>, CommandError> {
        t.row(&mut self.tx, &self.hand.0.1, key).await
    }

    /// The side rows `find` names.
    pub async fn rows(&mut self, t: &SideTable, find: &Find) -> Result<Vec<Value>, CommandError> {
        t.rows(&mut self.tx, &self.hand.0.1, find).await
    }

    /// Another module's named read `name`, which this module's manifest says
    /// it `asks`, narrowed by an object of plain values: one key for each part,
    /// with the fields that are given. `None`: nobody to ask, the owner is off
    /// or not in this build. That is not an empty list. A call that is dropped
    /// half way leaves this read the owner's: begin another.
    pub async fn ask(&mut self, name: &str, narrow: Value) -> Result<Option<Value>, CommandError> {
        let door = self.hand.1.clone();
        let (reads, me) = door.ok_or_else(|| anyhow!("{name}: nothing is asked from here"))?;
        reads.answer(self, &me, name, narrow).await
    }

    /// Each `input.id` for which a run of `command`, one of this module's own,
    /// waits for a person. Nothing else of an input is answered, ids only.
    /// Never for a customer or a visitor: a command's name does not say whose
    /// records its ids are.
    pub async fn proposed(&mut self, command: &str) -> Result<Vec<String>, CommandError> {
        if matches!(self.sees, Sees::Own(_) | Sees::Nothing) {
            let reason = format!("{command}: what waits is not for a customer or a visitor");
            return Err(CommandError::Forbidden { reason });
        }
        let own = self.hand.0.2.get();
        let own = own.filter(|(_, mine)| mine.iter().any(|c| c == command));
        let Some(now) = own.map(|(clock, _)| to_db(clock.now())) else {
            let reason = format!("{command}: not a command of this module");
            return Err(CommandError::Forbidden { reason });
        };
        let ids: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT json_extract(input, '$.id') FROM proposal
             WHERE status = 'pending' AND expires_at > ? AND command = ?
               AND json_type(input, '$.id') = 'text' ORDER BY 1",
        )
        .bind(now)
        .bind(command)
        .fetch_all(self.conn())
        .await
        .map_err(anyhow::Error::from)?;
        Ok(ids.into_iter().filter(|id| is_id(id)).collect())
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
    pub changed: &'a [&'static str],
}

fn is_id(s: &str) -> bool {
    s.len() == 36 && uuid::Uuid::try_parse(s).is_ok()
}

/// Whether `values` may stand in the log: an object with no key outside
/// `keys` and no text but an id, a day, a moment or one of `words`. The error names
/// the key, never the value.
fn only_plain(values: &Value, keys: &[&str], words: &[&'static str]) -> anyhow::Result<()> {
    // One form only: what the parsed day writes back.
    let day = |s: &str| {
        chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")
            .is_ok_and(|d| d.format("%Y-%m-%d").to_string() == s)
    };
    let values = values
        .as_object()
        .context("K6: logged values are an object")?;
    for (key, value) in values {
        anyhow::ensure!(
            keys.contains(&key.as_str()),
            "K6: a logged value under an undeclared key"
        );
        let plain = match value {
            Value::String(s) => is_id(s) || day(s) || is_db_time(s) || words.contains(&s.as_str()),
            Value::Array(_) | Value::Object(_) => false,
            Value::Null | Value::Bool(_) | Value::Number(_) => true,
        };
        anyhow::ensure!(plain, "K6: the logged value of {key} is free text");
    }
    Ok(())
}

/// A module's write transaction (see [`Db::write`]). Dropping it rolls
/// everything back.
pub struct Tx {
    tx: crate::db::WriteTx,
    db: Db,
    command: String,
    baseline: i64,
    events: usize,
    /// Rows changed by side calls on tables declared unlogged.
    unlogged: i64,
    /// The connection was taken: what it did is not all counted.
    conned: bool,
    emitted: Vec<(Arc<EntityDef>, String, &'static str)>,
}

impl Tx {
    /// The connection, for the module's own tables (setup DDL) and reads.
    /// Every change made through it must be covered by an [`Tx::audit`] or
    /// an entity write in this transaction, or [`Tx::commit`] refuses.
    pub fn conn(&mut self) -> &mut SqliteConnection {
        self.conned = true;
        &mut self.tx
    }

    /// [`Tx::hook`], which stands with the hook's calls.
    pub(crate) fn hooked<'a>(
        &'a mut self,
        ctx: &'a Ctx,
        type_: &str,
    ) -> Result<RecordHook<'a>, CommandError> {
        let inner = &self.db.inner;
        let def = inner.own.0.iter().find(|d| d.type_ == type_);
        let def = def.ok_or_else(|| {
            anyhow!(
                "module {} has no entity type {type_:?} (a hook is of its own)",
                inner.module
            )
        })?;
        Ok(def.hook(&mut self.tx, ctx, &self.command))
    }

    /// The module's own records, as this transaction sees them.
    pub fn records(&mut self) -> Records<'_> {
        let own = self.db.inner.own.0.iter().map(|d| d.record_type());
        Records::new(&mut self.tx, own, self.db.sees.clone())
    }

    /// The row of one of the module's side tables under `key`.
    pub async fn row(&mut self, t: &SideTable, key: &str) -> Result<Option<Value>, CommandError> {
        t.row(&mut self.tx, &self.db.inner.own.1, key).await
    }

    /// The side rows `find` names.
    pub async fn rows(&mut self, t: &SideTable, find: &Find) -> Result<Vec<Value>, CommandError> {
        t.rows(&mut self.tx, &self.db.inner.own.1, find).await
    }

    /// Sets columns of every side row `find` names; how many. Not an event.
    pub async fn set_rows(
        &mut self,
        t: &SideTable,
        find: &Find,
        values: &[(&str, Value)],
    ) -> Result<u64, CommandError> {
        let done = t
            .set(&mut self.tx, &self.db.inner.own.1, find, values)
            .await?;
        self.count(t, done);
        Ok(done)
    }

    /// Takes away every side row `find` names; how many. Not an event.
    pub async fn drop_rows(&mut self, t: &SideTable, find: &Find) -> Result<u64, CommandError> {
        let done = t
            .drop_rows(&mut self.tx, &self.db.inner.own.1, find)
            .await?;
        self.count(t, done);
        Ok(done)
    }

    /// Adds a side row; `false` when one of this key is there. Not an event.
    pub async fn add_row(
        &mut self,
        t: &SideTable,
        key: &str,
        values: &[(&str, Value)],
    ) -> Result<bool, CommandError> {
        let added = t
            .add(&mut self.tx, &self.db.inner.own.1, key, values)
            .await?;
        self.count(t, added.into());
        Ok(added)
    }

    /// A new row in a table whose key the database counts; no number back.
    /// Not an event.
    pub async fn append(
        &mut self,
        t: &SideTable,
        values: &[(&str, Value)],
    ) -> Result<(), CommandError> {
        t.append(&mut self.tx, &self.db.inner.own.1, values).await?;
        self.count(t, 1);
        Ok(())
    }

    /// Sets columns of a side row; `false` when there is none. Not an event.
    pub async fn set_row(
        &mut self,
        t: &SideTable,
        key: &str,
        values: &[(&str, Value)],
    ) -> Result<bool, CommandError> {
        let one = t.keyed(&self.db.inner.own.1, key)?;
        Ok(self.set_rows(t, &one, values).await? == 1)
    }

    fn count(&mut self, t: &SideTable, rows: u64) {
        if t.quiet(&self.db.inner.own.1) {
            self.unlogged += i64::try_from(rows).unwrap_or_default();
        }
    }

    /// [`crate::jobs::at`] for a job of this module, with this write, as
    /// `RecordHook::at`: the command must be this module's. Returns the
    /// job's id; while a job of the key is pending or running, that one's,
    /// and nothing is written, so a step that asks for the next from inside
    /// its own run needs another key.
    pub async fn at(&mut self, ctx: &Ctx, once: Once<'_>) -> anyhow::Result<String> {
        let mine = self.db.inner.own.2.get();
        let mine = mine.is_some_and(|(_, names)| names.iter().any(|n| n == once.command));
        anyhow::ensure!(mine, "{}: not a command of this module", once.command);
        let before = total_changes(&mut self.tx).await?;
        let id = crate::jobs::at(&mut self.tx, ctx, &self.db.inner.module, once).await?;
        if total_changes(&mut self.tx).await? != before {
            self.events += 1;
        }
        Ok(id)
    }

    /// [`crate::jobs::cancel_key`] for this module's pending job under `key`.
    pub async fn cancel_key(&mut self, ctx: &Ctx, key: &str) -> anyhow::Result<bool> {
        let module = &self.db.inner.module;
        let found = crate::jobs::cancel_key(&mut self.tx, ctx, module, key).await?;
        if found {
            self.events += 1;
        }
        Ok(found)
    }

    /// Logs one event (hash-chained, with this transaction's command and
    /// `ctx`'s actor and cause). Field names only: no values reach the log.
    pub async fn audit(&mut self, ctx: &Ctx, a: Audit<'_>) -> Result<(), CommandError> {
        self.log(ctx, a, None, None).await
    }

    /// [`Tx::audit`] with values: `a.changed` names the only keys `before`
    /// and `after` may hold. A text must be an id, a day (`2026-12-28`), a
    /// moment as `to_db` writes it or one of the fixed `words`: the log is
    /// never erased. Numbers, yes/no and null are free, so a person's
    /// identifier that is a number (a phone stored as one) does not go here.
    pub async fn audit_values(
        &mut self,
        ctx: &Ctx,
        a: Audit<'_>,
        before: Option<Value>,
        after: Option<Value>,
        words: &[&'static str],
    ) -> Result<(), CommandError> {
        for side in [&before, &after].into_iter().flatten() {
            only_plain(side, a.changed, words)?;
        }
        self.log(ctx, a, before, after).await
    }

    async fn log(
        &mut self,
        ctx: &Ctx,
        a: Audit<'_>,
        before: Option<Value>,
        after: Option<Value>,
    ) -> Result<(), CommandError> {
        eventlog::append(
            &mut self.tx,
            ctx,
            Some(&self.command),
            NewEvent {
                entity_type: a.entity_type,
                entity_id: a.entity_id,
                event: a.event,
                before,
                after,
                changed: Some(a.changed.iter().map(|f| (*f).to_owned()).collect()),
            },
        )
        .await?;
        self.events += 1;
        Ok(())
    }

    /// For a write to a type with `CUSTOMER`, on this transaction: a
    /// customer writes their own row only, and the kernel puts their id in.
    async fn owned(
        &mut self,
        def: &EntityDef,
        id: Option<&str>,
        mut data: Value,
    ) -> Result<Value, CommandError> {
        let Some(Customer::GoesWith { field, .. }) = def.customer else {
            return Ok(data);
        };
        let own = match &self.db.sees {
            // Staff and jobs make a row for whom they name; they move none.
            Sees::All => {
                if let Some(id) = id.filter(|_| !data.is_null()) {
                    let row = self.records().get(&def.type_, id).await?;
                    keep_owner(field, row, &mut data)?;
                }
                return Ok(data);
            }
            Sees::Own(own) => own.clone(),
            Sees::Nothing => return Err(CommandError::EntityNotFound),
            Sees::Unsaid => return Err(Sees::unsaid(&def.type_).into()),
        };
        if let Some(id) = id
            && self.records().get(&def.type_, id).await?.is_none()
        {
            return Err(CommandError::EntityNotFound);
        }
        if let Some(data) = data.as_object_mut() {
            data.insert(field.to_owned(), own.into());
        }
        Ok(data)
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
        let data = self.owned(&def, None, data).await?;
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
        let data = self.owned(&def, Some(id), data).await?;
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

    /// [`Self::update`] for erasing: the row keeps no key that the type does
    /// not have (a plain update keeps those for a newer version), and a
    /// versioned type keeps no version from before. Every write that empties
    /// personal fields and leaves the row uses this one; its callers are
    /// listed in `tests/forget.rs`.
    pub async fn forget(
        &mut self,
        ctx: &Ctx,
        type_: &str,
        id: &str,
        data: Value,
        version: i64,
    ) -> Result<i64, CommandError> {
        let def = self.db.def(type_)?;
        let data = self.owned(&def, Some(id), data).await?;
        let (tx, command) = (&mut self.tx, &self.command);
        let v = forget_in(tx, ctx, &def, id, data, version, command).await?;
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
        self.owned(&def, Some(id), Value::Null).await?;
        delete_in(&mut self.tx, ctx, &def, id, version, &self.command).await?;
        self.events += 1;
        self.emitted.push((def, id.to_owned(), "deleted"));
        Ok(())
    }

    /// Commits. Refused (and rolled back) when rows changed but no event
    /// was logged in this transaction (K1), unless every one of them is in a
    /// side table declared unlogged.
    pub async fn commit(mut self) -> Result<(), CommandError> {
        let now = total_changes(&mut self.tx).await?;
        let changed = now - self.baseline;
        // A table made or dropped is no counted change, so a quiet write
        // takes no connection either.
        if self.db.quiet && (self.conned || changed != self.unlogged) {
            return Err(CommandError::Other(anyhow!(
                "{}: an address for a key writes only unlogged tables",
                self.command
            )));
        }
        if changed > self.unlogged && self.events == 0 {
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
