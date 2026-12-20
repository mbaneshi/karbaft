//! The inbox: one read over everything that waits for a person. Each store
//! of waiting work (proposals, page changesets, a module's drafts) is an
//! [`InboxSource`]; the [`Inbox`] merges them, oldest first. It decides
//! nothing: every item carries the command that approves or rejects it.

use crate::auth::ActorKind;
use crate::clock::to_db;
use crate::command::{Autonomy, Command, CommandError, Commands};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::jalali::persian_digits;
use crate::notify;
use async_trait::async_trait;
use chrono::Duration;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use serde_json::json;
use sqlx::SqlitePool;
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
    /// logged by name only: its error may hold content. Only a person reads
    /// the inbox: any other actor gets an empty view, whatever it holds.
    pub async fn waiting(&self, ctx: &Ctx) -> InboxView {
        let mut items = Vec::new();
        let mut failed = Vec::new();
        if ctx.actor.kind != ActorKind::Human {
            return InboxView { items, failed };
        }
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

/// The owner hears at most once in this many hours that something waits.
pub const NOTICE_EVERY_HOURS: i64 = 24;

impl Inbox {
    /// Registers `inbox.notice`, which a job runs.
    pub fn register_commands(inbox: &Arc<Inbox>, pool: SqlitePool, commands: &mut Commands) {
        commands.register(Notice {
            inbox: inbox.clone(),
            pool,
        });
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NoticeInput {}

struct Notice {
    inbox: Arc<Inbox>,
    pool: SqlitePool,
}

#[async_trait]
impl Command for Notice {
    const NAME: &'static str = "inbox.notice";
    const DESCRIPTION: &'static str =
        "Tells the owner, at most once a day, how many items wait in the inbox.";
    const PERMISSION: &'static str = "inbox:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = NoticeInput;
    type Output = Value;

    /// The text holds the count and nothing else. One `inbox.noticed` event
    /// marks each send; no channel set up means nothing is written.
    async fn execute(&self, ctx: &Ctx, _: NoticeInput) -> Result<Value, CommandError> {
        let waiting = self.inbox.count().await;
        if waiting == 0 {
            return Ok(json!({"waiting": 0, "noticed": 0}));
        }
        let since = to_db(ctx.clock.now() - Duration::hours(NOTICE_EVERY_HOURS));
        let mut tx = self
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(anyhow::Error::from)?;
        let recent: Option<i64> = sqlx::query_scalar(
            "SELECT 1 FROM event_log
             WHERE entity_type = 'inbox' AND entity_id = 'notice' AND event = 'inbox.noticed'
               AND at >= ? LIMIT 1",
        )
        .bind(&since)
        .fetch_optional(&mut *tx)
        .await
        .map_err(anyhow::Error::from)?;
        if recent.is_some() {
            return Ok(json!({"waiting": waiting, "noticed": 0}));
        }
        let text = format!(
            "{} مورد در صندوق تأیید منتظر تصمیم شماست.",
            persian_digits(&waiting.to_string())
        );
        if !notify::owner_via(&mut tx, ctx, &text, true, false).await? {
            return Ok(json!({"waiting": waiting, "noticed": 0}));
        }
        eventlog::append(
            &mut tx,
            ctx,
            Some(Self::NAME),
            NewEvent {
                entity_type: "inbox",
                entity_id: "notice",
                event: "inbox.noticed",
                before: None,
                after: Some(json!({ "waiting": waiting })),
                changed: None,
            },
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(json!({"waiting": waiting, "noticed": 1}))
    }
}
