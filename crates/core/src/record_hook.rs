//! A record hook's handle, without the connection. Its calls stand in
//! `record_hook_calls`, so naming the type reaches nothing they call.

use crate::ctx::Ctx;
use crate::record_type::{Commanded, Kin};
use crate::side_declaration::SideTable;
use sqlx::SqliteConnection;
use std::ops::Deref;

/// The record as it was, shaped when a hook first asks: a write whose hooks
/// do not ask pays nothing for it.
pub(crate) type Before<'a> = dyn Deref<Target = serde_json::Value> + Send + Sync + 'a;

pub struct RecordHook<'a> {
    pub(crate) conn: &'a mut SqliteConnection,
    pub(crate) ctx: &'a Ctx,
    /// The command the write's event is logged under.
    pub(crate) command: &'a str,
    /// The record as it was, in an update.
    pub(crate) before: Option<&'a Before<'a>>,
    /// The record types of its module: the ones it may read.
    pub(crate) kin: &'a [Kin],
    /// Its module's commands: the ones its jobs may run.
    pub(crate) commanded: &'a Commanded,
    /// The module of that type: its jobs are the ones it may set and cancel.
    pub(crate) module: &'a str,
    /// The side tables its module declared: the ones it may write.
    pub(crate) tables: &'a [SideTable],
}
