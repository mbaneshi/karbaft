//! What the inbox is made of: a waiting item, the call that decides it, and
//! the source a store of waiting work implements. Their own file so a store
//! (proposals, changesets, a module's drafts) can be a source without needing
//! the inbox that merges them.

use crate::ctx::Ctx;
use async_trait::async_trait;
use serde::Serialize;
use serde_json::Value;

/// A command and its input, as a screen would run it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Call {
    pub command: String,
    pub input: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InboxItem {
    /// "proposal" | "changeset" | a module's source name.
    pub source: &'static str,
    pub id: String,
    /// What the person reads.
    pub summary: String,
    pub created_at: String,
    pub expires_at: Option<String>,
    /// The dashboard path of this source's own screen.
    pub href: &'static str,
    /// `None`: the person must open `href`.
    pub approve: Option<Call>,
    pub reject: Option<Call>,
    /// Source-specific facts the screen shows.
    pub detail: Value,
}

#[async_trait]
pub trait InboxSource: Send + Sync {
    fn name(&self) -> &'static str;
    /// Oldest first, at most `limit`; empty when `ctx.actor` may not read this source.
    async fn waiting(&self, ctx: &Ctx, limit: u32) -> anyhow::Result<Vec<InboxItem>>;
    /// How many wait in all. The notice job uses it; it returns a number and nothing else.
    async fn count(&self) -> anyhow::Result<u64>;
}

/// One read of the inbox.
#[derive(Debug, serde::Serialize)]
pub struct InboxView {
    pub items: Vec<InboxItem>,
    /// Sources that could not be read this time.
    pub failed: Vec<&'static str>,
}

/// The inbox as an address and its read hold it: [`crate::inbox::Inbox`],
/// which the files under it do not name.
#[async_trait::async_trait]
pub trait Waits: Send + Sync {
    async fn answer(&self, ctx: &crate::ctx::Ctx) -> InboxView;
}
