//! The owner's chat history: `agent_message`, one owner's messages at a time, read and
//! checked as the older turn (`crate::agent`) does it, and one lock per conversation.

use crate::agent::conversation_with_views;
use crate::store::chat;
use anyhow::Context as _;
use karb_core::capability::Message;
use serde_json::Value;
use sqlx::SqlitePool;
use std::collections::HashMap;
use std::sync::{Arc, Weak};
use tokio::sync::{Mutex, OwnedMutexGuard};

/// The stored messages of `owner`'s conversation `id`, oldest first; `None`
/// when it does not exist or belongs to someone else.
pub(super) async fn conversation(
    pool: &SqlitePool,
    owner: &str,
    id: &str,
) -> anyhow::Result<Option<Vec<Message>>> {
    read(pool, owner, id, i64::MAX).await
}

/// [`conversation`] up to and with message `seq`.
pub(super) async fn read(
    pool: &SqlitePool,
    owner: &str,
    id: &str,
    seq: i64,
) -> anyhow::Result<Option<Vec<Message>>> {
    let rows = chat::messages_to(pool, id, seq).await?;
    if rows.is_empty() || rows.iter().any(|(o, _)| o != owner) {
        return Ok(None);
    }
    rows.iter()
        .map(|(_, c)| serde_json::from_str(c).context("stored agent message corrupt"))
        .collect::<anyhow::Result<_>>()
        .map(Some)
}

/// The latest view that still passes today's check among the messages of the
/// conversation up to and with message `seq`.
pub(super) async fn last_view(
    pool: &SqlitePool,
    owner: &str,
    id: &str,
    seq: i64,
) -> anyhow::Result<Option<Value>> {
    // Counted, not read: the messages themselves are read once, below, which
    // also answers `None` for a conversation that is not `owner`'s. Both are
    // in message order, so the first `seen` of them are the ones.
    let seen = chat::count_to(pool, id, seq).await?;
    let all = conversation_with_views(pool, owner, id).await?;
    Ok(all
        .unwrap_or_default()
        .into_iter()
        .take(usize::try_from(seen).unwrap_or(0))
        .filter_map(|(_, view)| view)
        .next_back())
}

/// The text of `owner`'s message `seq`; `None` when it is gone.
pub(super) async fn content_at(
    pool: &SqlitePool,
    owner: &str,
    id: &str,
    seq: i64,
) -> anyhow::Result<Option<String>> {
    let stored = chat::message(pool, id, seq).await?;
    stored
        .filter(|(o, _)| o == owner)
        .map(|(_, c)| {
            serde_json::from_str::<Message>(&c)
                .map(|m| m.content)
                .context("stored agent message corrupt")
        })
        .transpose()
}

/// One lock per conversation, so turns on it run one after another.
#[derive(Default)]
pub(super) struct ConversationLocks(std::sync::Mutex<HashMap<String, Weak<Mutex<()>>>>);

impl ConversationLocks {
    pub(super) async fn lock(&self, id: &str) -> OwnedMutexGuard<()> {
        let m = {
            let mut map = self.0.lock().expect("conversation locks");
            map.retain(|_, w| w.strong_count() > 0);
            match map.get(id).and_then(Weak::upgrade) {
                Some(m) => m,
                None => {
                    let m = Arc::new(Mutex::new(()));
                    map.insert(id.to_owned(), Arc::downgrade(&m));
                    m
                }
            }
        };
        m.lock_owned().await
    }
}
