//! The site's base language, read from the `languages` settings row on the
//! caller's connection. Its own file: `text` holds pure text rules and names no
//! table, and a proposal card can name a person in the site's language without
//! needing the settings code; `crate::settings` re-exports it.

use crate::text::Lang;

/// The site's base language on the caller's connection: the `languages`
/// group's `base`, or Persian when there is no row or it cannot be read.
pub async fn base_lang_in(conn: &mut sqlx::SqliteConnection) -> anyhow::Result<Lang> {
    let row: Option<String> =
        sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'languages'"#)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(row
        .and_then(|v| serde_json::from_str::<serde_json::Value>(&v).ok())
        .and_then(|v| serde_json::from_value(v.get("base")?.clone()).ok())
        .unwrap_or_default())
}

impl crate::record_hook::RecordHook<'_> {
    /// The site's base language.
    pub async fn base_lang(&mut self) -> anyhow::Result<Lang> {
        base_lang_in(self.conn).await
    }
}
