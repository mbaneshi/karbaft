//! A record hook's handle, without the connection. Its calls stand in
//! `record_hook_calls`, so naming the type reaches nothing they call.

use crate::ctx::Ctx;
use sqlx::SqliteConnection;

pub struct RecordHook<'a> {
    pub(crate) conn: &'a mut SqliteConnection,
    pub(crate) ctx: &'a Ctx,
}
