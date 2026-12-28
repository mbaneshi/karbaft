//! A record hook's handle, without the connection. Its methods stand beside
//! what they call (`base_lang`, `notify`), so naming the type reaches neither.

use crate::ctx::Ctx;
use sqlx::SqliteConnection;

pub struct RecordHook<'a> {
    pub(crate) conn: &'a mut SqliteConnection,
    pub(crate) ctx: &'a Ctx,
}
