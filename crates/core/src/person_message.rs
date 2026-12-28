//! A message to the person a record is about. A module names one of its own
//! records, never a number ([`crate::module_db::Tx::message_to`]); the kernel
//! reads the number from the record's phone field and asks the module that
//! holds the rules for messages (do-not-contact, quiet hours, the day's cap).

use crate::command_error::CommandError;
use crate::ctx::Ctx;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::SqliteConnection;
use std::sync::Arc;

/// The rules for messages to people outside the business, and the way they
/// go. One module of a build holds them (`ModuleBuilder::message_rules`). A
/// refusal is a code, never a number or a text.
#[async_trait]
pub trait MessageRules: Send + Sync {
    /// Whether `body` may go to `phone` at `now`: the text as it would be
    /// queued, or the refusal. Reads only.
    async fn check(
        &self,
        conn: &mut SqliteConnection,
        now: DateTime<Utc>,
        phone: &str,
        body: &str,
    ) -> Result<Result<String, &'static str>, CommandError>;

    /// The same check, then the message is queued and counted for the module
    /// `source`, all on the caller's transaction: its outbox id, or the refusal.
    async fn send(
        &self,
        conn: &mut SqliteConnection,
        ctx: &Ctx,
        source: &str,
        phone: &str,
        body: &str,
    ) -> Result<Result<String, &'static str>, CommandError>;
}

pub(crate) type Rules = Option<Arc<dyn MessageRules>>;

/// The refusal of a build in which no module holds the rules.
pub(crate) const NO_SENDER: &str = "no_sender";
/// The refusal for a record that is no longer there.
pub(crate) const GONE: &str = "gone";
