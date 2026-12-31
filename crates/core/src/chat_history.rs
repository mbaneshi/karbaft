//! `agent_message`, the history of the chats with the assistant: its one
//! writer. Who may read a conversation is decided by the callers.

use crate::capability::Message;
use serde_json::Value;
use sqlx::SqliteConnection;

/// Appends `messages` to the conversation inside the caller's write
/// transaction, which must hold the write lock already, and returns the last
/// one's number. `view`, the reply's checked tree, goes on that last
/// message's row.
pub async fn append(
    tx: &mut SqliteConnection,
    owner: &str,
    conversation_id: &str,
    messages: &[Message],
    view: Option<&Value>,
    now: &str,
) -> anyhow::Result<i64> {
    let mut seq: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(seq), 0) FROM agent_message WHERE conversation_id = ?",
    )
    .bind(conversation_id)
    .fetch_one(&mut *tx)
    .await?;
    let end = seq + i64::try_from(messages.len())?;
    for m in messages {
        seq += 1;
        let role = serde_json::to_value(m.role)?;
        sqlx::query(
            "INSERT INTO agent_message (conversation_id, owner, seq, role, content, at, view)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(conversation_id)
        .bind(owner)
        .bind(seq)
        .bind(role.as_str().unwrap_or_default())
        .bind(serde_json::to_string(m)?)
        .bind(now)
        .bind(view.filter(|_| seq == end).map(Value::to_string))
        .execute(&mut *tx)
        .await?;
    }
    Ok(seq)
}
