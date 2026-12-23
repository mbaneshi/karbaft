//! A message delivered again: the stored outcome of its turn, from the
//! engine's `engine_chat_turn` row or, for a turn done before this site's
//! switch was turned on, from the kernel's `bot_turn` row.

use super::history;
use super::turn::{ChatError, TurnOutcome};
use crate::run::RunId;
use anyhow::Context as _;
use karb_core::agent::{ASSISTANT_ORIGIN, RecordProposals};
use sqlx::SqlitePool;

/// The outcome of the turn run `run` filed; `None` when it has filed none.
pub(super) async fn chat_turn(
    pool: &SqlitePool,
    run: &RunId,
    owner: &str,
) -> Result<Option<TurnOutcome>, ChatError> {
    let found: Option<(String, i64, Option<String>, String)> = sqlx::query_as(
        "SELECT conversation_id, reply_seq, changeset_id, proposal_ids FROM engine_chat_turn
         WHERE run_id = ? AND owner_sub = ?",
    )
    .bind(&run.0)
    .bind(owner)
    .fetch_optional(pool)
    .await
    .context("reading the chat turn")?;
    let Some((conversation_id, seq, changeset_id, ids)) = found else {
        return Ok(None);
    };
    let proposal_ids = serde_json::from_str(&ids).context("stored proposal ids corrupt")?;
    Ok(Some(TurnOutcome {
        reply: reply(pool, owner, &conversation_id, seq).await?,
        conversation_id,
        changeset_id,
        proposal_ids,
        // A replayed turn carries no view, as the kernel's does not; the
        // history does.
        view: None,
    }))
}

/// The turn the kernel's path recorded under `key`: its outcome when done,
/// [`ChatError::TurnInProgress`] while it says it runs, `None` with no row.
pub(super) async fn bot_turn(
    pool: &SqlitePool,
    records: Option<&RecordProposals>,
    key: &str,
    owner: &str,
) -> Result<Option<TurnOutcome>, ChatError> {
    let found: Option<(String, String, Option<i64>, Option<String>)> = sqlx::query_as(
        "SELECT conversation_id, state, reply_seq, changeset_id FROM bot_turn WHERE key = ?",
    )
    .bind(key)
    .fetch_optional(pool)
    .await
    .context("reading the bot turn")?;
    let Some((conversation_id, state, seq, changeset_id)) = found else {
        return Ok(None);
    };
    if state != "done" {
        return Err(ChatError::TurnInProgress);
    }
    let seq = seq.context("done bot turn without a reply")?;
    let reply = reply(pool, owner, &conversation_id, seq).await?;
    let proposal_ids = match records {
        Some(records) => records
            .proposals
            .ids_by_key_prefix(ASSISTANT_ORIGIN, &format!("{key}:"))
            .await
            .context("reading the turn's proposals")?,
        None => Vec::new(),
    };
    Ok(Some(TurnOutcome {
        conversation_id,
        reply,
        changeset_id,
        proposal_ids,
        view: None,
    }))
}

/// The stored reply at `seq`, if it is still there and `owner`'s: one
/// removed by retention reads as a conversation that is gone.
async fn reply(
    pool: &SqlitePool,
    owner: &str,
    conversation_id: &str,
    seq: i64,
) -> Result<String, ChatError> {
    history::content_at(pool, owner, conversation_id, seq)
        .await?
        .ok_or(ChatError::ConversationNotFound)
}
