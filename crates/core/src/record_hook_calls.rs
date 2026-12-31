//! `RecordHook`'s calls, a module's public read and `site()`; nothing names this file.

use crate::command::CommandError;
use crate::module_db::{Read, Tx};
use crate::records::Find;
use crate::side_table::SideTable;
use crate::site_facts::{Site, site_in};
use serde_json::Value;

use crate::settings::SettingsGroup;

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
        let schema = serde_json::to_value(schemars::schema_for!(G))?;
        row.retain(|key, _| schema["properties"].get(key).is_some());
    }
    Ok(serde_json::from_value(value)?)
}

impl Read {
    /// The module's own settings group. A broken row fails only this call.
    pub async fn settings<G: SettingsGroup>(&mut self) -> Result<G, CommandError> {
        let module = self.hand.1.as_ref().map_or("", |door| door.1.as_str());
        if !crate::site_facts::group_is_of(module, G::GROUP) {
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
        Ok(read)
    }
}

impl crate::record_hook::RecordHook<'_> {
    /// The module's own records, as this write sees them.
    pub fn records(&mut self) -> crate::records::Records<'_> {
        {
            let own = self.own;
            let all = self.others.iter().map(|o| crate::record_type::RecordType {
                name: &o.0,
                table: &o.1,
                schema: &o.2,
            });
            crate::records::Records::new(self.conn, all.chain([own]))
        }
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

    /// Adds side rows of the same columns in one statement; how many. A taken
    /// one is left out.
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

    pub async fn at(&mut self, once: crate::jobs::Once<'_>) -> anyhow::Result<String> {
        crate::jobs::at(self.conn, self.ctx, self.module, once).await
    }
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
