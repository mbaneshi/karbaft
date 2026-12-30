//! `RecordHook`'s two calls. Nothing names this file, so it closes no circle.

impl crate::record_hook::RecordHook<'_> {
    /// The site's base language.
    pub async fn base_lang(&mut self) -> anyhow::Result<crate::text::Lang> {
        crate::base_lang::base_lang_in(self.conn).await
    }

    /// Queues the owner's message on the channels asked for.
    pub async fn tell_owner(&mut self, text: &str, bale: bool, sms: bool) -> anyhow::Result<bool> {
        crate::notify::owner_via(self.conn, self.ctx, text, bale, sms).await
    }
}
