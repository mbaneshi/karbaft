//! The inbox: one read over everything that waits for a person. Each store
//! of waiting work (proposals, page changesets, a module's drafts) is an
//! [`InboxSource`]; the [`Inbox`] merges them, oldest first. It decides
//! nothing: every item carries the command that approves or rejects it.

use crate::ctx::Ctx;
use async_trait::async_trait;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;
use std::sync::Arc;

/// At most this many items come back from one read.
pub const INBOX_LIMIT: u32 = 100;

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

#[derive(Debug, Serialize)]
pub struct InboxView {
    pub items: Vec<InboxItem>,
    /// Sources that could not be read this time.
    pub failed: Vec<&'static str>,
}

#[derive(Clone)]
pub struct Inbox {
    sources: Vec<Arc<dyn InboxSource>>,
}

impl Inbox {
    /// Source names must be unique.
    pub fn new(sources: Vec<Arc<dyn InboxSource>>) -> anyhow::Result<Inbox> {
        let mut seen = HashSet::new();
        for s in &sources {
            anyhow::ensure!(
                seen.insert(s.name()),
                "duplicate inbox source: {}",
                s.name()
            );
        }
        Ok(Inbox { sources })
    }

    /// Merged by `created_at`, oldest first (ties keep source order), at
    /// most [`INBOX_LIMIT`]. A source that fails is named in `failed` and
    /// logged by name only: its error may hold content.
    pub async fn waiting(&self, ctx: &Ctx) -> InboxView {
        let mut items = Vec::new();
        let mut failed = Vec::new();
        for s in &self.sources {
            match s.waiting(ctx, INBOX_LIMIT).await {
                Ok(mut got) => items.append(&mut got),
                Err(_) => {
                    tracing::warn!(source = s.name(), "inbox source could not be read");
                    failed.push(s.name());
                }
            }
        }
        items.sort_by(|a, b| a.created_at.cmp(&b.created_at));
        items.truncate(INBOX_LIMIT as usize);
        InboxView { items, failed }
    }

    /// A failing source counts as zero and is logged by name.
    pub async fn count(&self) -> u64 {
        let mut total = 0;
        for s in &self.sources {
            match s.count().await {
                Ok(n) => total += n,
                Err(_) => tracing::warn!(source = s.name(), "inbox source could not be counted"),
            }
        }
        total
    }
}
