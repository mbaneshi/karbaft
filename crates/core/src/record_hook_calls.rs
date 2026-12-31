//! `RecordHook`'s calls and a module's public read; nothing names this file.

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
        let own = of.map(|m| (m.entities.clone(), reads.own(module).1));
        read.hand = (own.unwrap_or_default(), Some((reads, module.to_owned())));
        Ok(read)
    }
}

impl crate::record_hook::RecordHook<'_> {
    /// The module's own records, as this write sees them.
    pub fn records(&mut self) -> crate::records::Records<'_> {
        crate::records::Records::new(self.conn, [self.own])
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
