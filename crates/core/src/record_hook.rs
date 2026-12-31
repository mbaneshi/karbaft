//! A record hook's handle, without the connection. Its calls stand in
//! `record_hook_calls`, so naming the type reaches nothing they call.

use crate::ctx::Ctx;
use crate::record_type::RecordType;
use crate::side_declaration::SideTable;
use sqlx::SqliteConnection;

pub struct RecordHook<'a> {
    pub(crate) conn: &'a mut SqliteConnection,
    pub(crate) ctx: &'a Ctx,
    /// The type whose hook this is: the one it may read.
    pub(crate) own: RecordType<'a>,
    /// The module of that type: its jobs are the ones it may set and cancel.
    pub(crate) module: &'a str,
    /// The side tables its module declared: the ones it may write.
    pub(crate) tables: &'a [SideTable],
}
