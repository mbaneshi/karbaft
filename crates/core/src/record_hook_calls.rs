//! `RecordHook`'s calls, a module's public read and `site()`; nothing names this file.

use crate::command::CommandError;
use crate::module_db::{Read, Tx};
use crate::site_facts::{Site, site_in};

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
        // Nobody was named: a type with an owner is an error, not an empty
        // list. `read_as` names the caller.
        read.sees = crate::record_type::Sees::default();
        Ok(read)
    }

    /// [`ModuleRegistry::read`] for `ctx`: of a customer's type it reaches
    /// what [`crate::module_db::Db::caller`] would.
    pub async fn read_as(
        &self,
        ctx: &crate::ctx::Ctx,
        module: &str,
        pool: &sqlx::SqlitePool,
    ) -> Result<crate::module_db::Read, crate::command::CommandError> {
        let mut read = self.read(module, pool).await?;
        read.sees = crate::module_db::sees(ctx);
        Ok(read)
    }
}

impl crate::record_hook::RecordHook<'_> {
    /// The module's own records, as this write sees them.
    pub fn records(&mut self) -> crate::records::Records<'_> {
        let sees = crate::module_db::sees(self.ctx);
        crate::records::Records::new(self.conn, [self.own], sees)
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
