//! The owner's chat history: `agent_message`, the kernel's table, read and
//! appended as the kernel's turn did it, and one lock per conversation.

use anyhow::Context as _;
use karb_core::capability::Message;
use sqlx::{SqliteConnection, SqlitePool};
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
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT owner, content FROM agent_message
         WHERE conversation_id = ? AND seq <= ? ORDER BY seq",
    )
    .bind(id)
    .bind(seq)
    .fetch_all(pool)
    .await?;
    if rows.is_empty() || rows.iter().any(|(o, _)| o != owner) {
        return Ok(None);
    }
    rows.iter()
        .map(|(_, c)| serde_json::from_str(c).context("stored agent message corrupt"))
        .collect::<anyhow::Result<_>>()
        .map(Some)
}

/// The text of `owner`'s message `seq`; `None` when it is gone.
pub(super) async fn content_at(
    pool: &SqlitePool,
    owner: &str,
    id: &str,
    seq: i64,
) -> anyhow::Result<Option<String>> {
    let stored: Option<String> = sqlx::query_scalar(
        "SELECT content FROM agent_message WHERE conversation_id = ? AND seq = ? AND owner = ?",
    )
    .bind(id)
    .bind(seq)
    .bind(owner)
    .fetch_optional(pool)
    .await?;
    stored
        .map(|c| {
            serde_json::from_str::<Message>(&c)
                .map(|m| m.content)
                .context("stored agent message corrupt")
        })
        .transpose()
}

/// Appends `messages` to the conversation inside the caller's write
/// transaction and returns the last one's number.
pub(super) async fn append(
    tx: &mut SqliteConnection,
    owner: &str,
    conversation_id: &str,
    messages: &[Message],
    now: &str,
) -> anyhow::Result<i64> {
    let mut seq: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(seq), 0) FROM agent_message WHERE conversation_id = ?",
    )
    .bind(conversation_id)
    .fetch_one(&mut *tx)
    .await?;
    for m in messages {
        seq += 1;
        let role = serde_json::to_value(m.role)?;
        sqlx::query(
            "INSERT INTO agent_message (conversation_id, owner, seq, role, content, at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(conversation_id)
        .bind(owner)
        .bind(seq)
        .bind(role.as_str().unwrap_or_default())
        .bind(serde_json::to_string(m)?)
        .bind(now)
        .execute(&mut *tx)
        .await?;
    }
    Ok(seq)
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
