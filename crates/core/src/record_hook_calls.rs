//! `RecordHook`'s calls, a module's public read and `site()`; nothing names this file.

use crate::command::CommandError;
use crate::jobs::Once;
use crate::module_db::{Read, Tx};
use crate::records::Find;
use crate::side_table::SideTable;
use crate::site_facts::{Site, site_in};
use serde_json::Value;
use std::any::TypeId;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use crate::settings::SettingsGroup;

/// The schema of a tolerant group, built once: building it costs more than
/// reading the group's row, and every public page reads one.
fn schema_of<G: SettingsGroup>() -> anyhow::Result<Arc<Value>> {
    static BUILT: LazyLock<Mutex<HashMap<TypeId, Arc<Value>>>> = LazyLock::new(Default::default);
    // A poisoned lock still holds whole entries: each is put in one call.
    let mut built = BUILT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(schema) = built.get(&TypeId::of::<G>()) {
        return Ok(schema.clone());
    }
    let schema = Arc::new(serde_json::to_value(schemars::schema_for!(G))?);
    built.insert(TypeId::of::<G>(), schema.clone());
    Ok(schema)
}

/// The stored group as the settings API reads it, or its default.
async fn stored<G: SettingsGroup>(conn: &mut sqlx::SqliteConnection) -> anyhow::Result<G> {
    let row: Option<String> = sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = ?"#)
        .bind(G::GROUP)
        .fetch_optional(conn)
        .await?;
    let Some(row) = row else {
        return Ok(G::default());
    };
    let mut value = G::upgrade(serde_json::from_str(&row)?);
    if let (true, Some(row)) = (G::TOLERANT_READ, value.as_object_mut()) {
        let schema = schema_of::<G>()?;
        row.retain(|key, _| schema["properties"].get(key).is_some());
    }
    Ok(serde_json::from_value(value)?)
}

impl Read {
    /// A settings group the module declares. A broken row fails only this call.
    pub async fn settings<G: SettingsGroup>(&mut self) -> Result<G, CommandError> {
        if !self.hand.0.3.contains(&G::GROUP) {
            let module = self.hand.1.as_ref().map_or("", |door| door.1.as_str());
            let e = anyhow::anyhow!("{} is not a settings group of {module:?}", G::GROUP);
            return Err(e.into());
        }
        Ok(stored(self.conn()).await?)
    }

    /// The site's facts, in this snapshot.
    pub async fn site(&mut self) -> Result<Site, CommandError> {
        Ok(site_in(self.conn()).await?)
    }
}

impl Tx {
    /// The site's facts, as this transaction sees them.
    pub async fn site(&mut self) -> Result<Site, CommandError> {
        Ok(site_in(self.conn()).await?)
    }
}

impl Tx {
    /// The handle a hook of `type_`, one of this module's, gets: for a pass
    /// that runs the hook's own rule. What it writes is no event and is not
    /// counted as unlogged, so [`Tx::commit`] refuses a transaction that
    /// holds nothing else.
    pub fn hook<'a>(
        &'a mut self,
        ctx: &'a crate::ctx::Ctx,
        type_: &str,
    ) -> Result<crate::record_hook::RecordHook<'a>, CommandError> {
        self.hooked(ctx, type_)
    }
}

impl crate::module::ModuleRegistry {
    /// A read of `module`'s own records on `pool`, for its public pages.
    pub async fn read(
        &self,
        module: &str,
        pool: &sqlx::SqlitePool,
    ) -> Result<crate::module_db::Read, crate::command::CommandError> {
        let mut read = crate::module_db::Read::begin(pool).await?;
        let of = self.inner.modules.iter().find(|m| m.manifest.id == module);
        let reads = self.inner.reads.clone();
        let own = of.map(|_| reads.own(module));
        read.hand = (own.unwrap_or_default(), Some((reads, module.to_owned())));
        // A public page is anyone's.
        read.sees = crate::record_type::Sees::Nothing;
        Ok(read)
    }

    /// What the program itself asks of a module, by the name of a read the
    /// module declares: the same whether the module is on or off, `None` in a
    /// build without it. A name its owner does not declare is an error.
    pub async fn ask(
        &self,
        pool: &sqlx::SqlitePool,
        name: &str,
        narrow: serde_json::Value,
    ) -> Result<Option<serde_json::Value>, crate::command::CommandError> {
        let owner = name.split('.').next().unwrap_or_default();
        let mut read = self.read(owner, pool).await?;
        self.screen_reads()
            .load_program(&mut read, name, narrow)
            .await
    }
}

impl<'a> crate::record_hook::RecordHook<'a> {
    /// The record as it was before this update, in today's shape of the type;
    /// `None` on a create and on a delete. Without it, "only this work changes
    /// this field" needs a copy of the field somewhere else. A row the type
    /// itself cannot read comes as it is stored, so a rule takes a missing
    /// field and its default as the same.
    pub fn before(&self) -> Option<&'a Value> {
        self.before.map(|was| &**was)
    }

    /// The command this write's event is logged under; the public way has its
    /// own (`<type>.intake`). Without it, "only these commands change this
    /// record" needs a mark a module writes and may leave behind.
    pub fn command(&self) -> &'a str {
        self.command
    }

    /// A new row in a table whose key the database counts; no number back.
    /// Without it, such a row is written by the module's own SQL, which no
    /// declaration checks.
    pub async fn append(
        &mut self,
        t: &SideTable,
        values: &[(&str, Value)],
    ) -> Result<(), CommandError> {
        t.append(self.conn, self.tables, values).await
    }

    /// The records of every type of the module, as this write sees them;
    /// read only.
    pub fn records(&mut self) -> crate::records::Records<'_> {
        let sees = crate::module_db::sees(self.ctx);
        let own = self.kin.iter().map(|k| k.record_type());
        crate::records::Records::new(self.conn, own, sees)
    }

    /// The row of one of the module's side tables under `key`.
    pub async fn row(&mut self, t: &SideTable, key: &str) -> Result<Option<Value>, CommandError> {
        t.row(self.conn, self.tables, key).await
    }

    /// The side rows `find` names.
    pub async fn rows(&mut self, t: &SideTable, find: &Find) -> Result<Vec<Value>, CommandError> {
        t.rows(self.conn, self.tables, find).await
    }

    /// Adds a side row; `false` when one of this key is there.
    pub async fn add_row(
        &mut self,
        t: &SideTable,
        key: &str,
        values: &[(&str, Value)],
    ) -> Result<bool, CommandError> {
        t.add(self.conn, self.tables, key, values).await
    }

    /// How many of `rows` were added: FEWER THAN ASKED MEANS SOME ARE WRITTEN
    /// AND SOME ARE NOT, so the caller must fail, and the write goes back.
    /// Not like `add_row`, whose `false` means nothing was written.
    ///
    /// One statement for all, each row with its key and the same columns in
    /// the same order. A row is not added when one of its key is there, in
    /// the table or earlier in `rows`.
    pub async fn add_rows(
        &mut self,
        t: &SideTable,
        rows: &[(&str, Vec<(&str, Value)>)],
    ) -> Result<u64, CommandError> {
        t.add_all(self.conn, self.tables, rows).await
    }

    /// Sets columns of a side row; `false` when there is none.
    pub async fn set_row(
        &mut self,
        t: &SideTable,
        key: &str,
        values: &[(&str, Value)],
    ) -> Result<bool, CommandError> {
        let one = t.keyed(self.tables, key)?;
        Ok(self.set_rows(t, &one, values).await? == 1)
    }

    /// Sets columns of every side row `find` names; how many.
    pub async fn set_rows(
        &mut self,
        t: &SideTable,
        find: &Find,
        values: &[(&str, Value)],
    ) -> Result<u64, CommandError> {
        t.set(self.conn, self.tables, find, values).await
    }

    /// Takes away every side row `find` names; how many.
    pub async fn drop_rows(&mut self, t: &SideTable, find: &Find) -> Result<u64, CommandError> {
        t.drop_rows(self.conn, self.tables, find).await
    }

    /// [`crate::jobs::at`] for a job of this module, with this write: set
    /// exactly when the record is saved. Returns the job's id.
    ///
    /// Module, key and command are this module's: another's command is an
    /// error. A job stays when its record goes, unless a hook cancels it: its command ends
    /// quietly on a row that is not there.
    pub async fn at(&mut self, once: Once<'_>) -> anyhow::Result<String> {
        let mine = self.commanded.get();
        let mine = mine.is_some_and(|(_, names)| names.iter().any(|n| n == once.command));
        anyhow::ensure!(mine, "{}: not a command of this module", once.command);
        crate::jobs::at(self.conn, self.ctx, self.module, once).await
    }

    /// [`crate::jobs::cancel_key`] for this module's pending job under `key`.
    pub async fn cancel_key(&mut self, key: &str) -> anyhow::Result<bool> {
        crate::jobs::cancel_key(self.conn, self.ctx, self.module, key).await
    }

    /// The site's facts, as this write sees them.
    pub async fn site(&mut self) -> Result<Site, CommandError> {
        Ok(site_in(self.conn).await?)
    }

    /// Queues the owner's message on the channels asked for.
    pub async fn tell_owner(&mut self, text: &str, bale: bool, sms: bool) -> anyhow::Result<bool> {
        crate::notify::owner_via(self.conn, self.ctx, text, bale, sms).await
    }
}
