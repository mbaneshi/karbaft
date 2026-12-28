//! What a record hook may do without the connection, inside the record's own
//! transaction. Its methods are written beside what they call
//! (`base_lang`, `notify`), so that naming this type reaches neither.

use crate::ctx::Ctx;
use sqlx::SqliteConnection;

pub struct RecordHook<'a> {
    pub(crate) conn: &'a mut SqliteConnection,
    pub(crate) ctx: &'a Ctx,
}
