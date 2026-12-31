//! `RecordHook`'s calls, a module's public read and `site()`; nothing names this file.

use crate::command::CommandError;
use crate::module_db::{Read, Tx};
use crate::site_facts::{Site, site_in};

impl Read {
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
        read.own = of.map(|m| m.entities.clone()).unwrap_or_default();
        Ok(read)
    }
}

impl crate::record_hook::RecordHook<'_> {
    /// The module's own records, as this write sees them.
    pub fn records(&mut self) -> crate::records::Records<'_> {
        crate::records::Records::new(self.conn, [self.own])
    }

    /// The site's facts, as this write sees them.
    pub async fn site(&mut self) -> Result<Site, CommandError> {
        Ok(site_in(self.conn).await?)
    }

    /// The site's base language.
    pub async fn base_lang(&mut self) -> anyhow::Result<crate::text::Lang> {
        crate::base_lang::base_lang_in(self.conn).await
    }

    /// Queues the owner's message on the channels asked for.
    pub async fn tell_owner(&mut self, text: &str, bale: bool, sms: bool) -> anyhow::Result<bool> {
        crate::notify::owner_via(self.conn, self.ctx, text, bale, sms).await
    }
}
