//! `agent_message`, the owner's chat history, and `bot_turn`, one row per turn
//! of a chat client. Rows in, rows out: who may read a conversation and what a
//! message means is decided by the callers.

use anyhow::Context as _;
use sqlx::sqlite::SqliteQueryResult;
use sqlx::{SqliteConnection, SqliteExecutor, SqlitePool};

/// The messages of conversation `id`, oldest first: owner, message, view.
pub(crate) async fn messages(
    pool: &SqlitePool,
    id: &str,
) -> sqlx::Result<Vec<(String, String, Option<String>)>> {
    sqlx::query_as(
        "SELECT owner, content, view FROM agent_message WHERE conversation_id = ? ORDER BY seq",
    )
    .bind(id)
    .fetch_all(pool)
    .await
}

/// The same up to and with message `seq`, without the views.
pub(crate) async fn messages_to(
    pool: &SqlitePool,
    id: &str,
    seq: i64,
) -> sqlx::Result<Vec<(String, String)>> {
    sqlx::query_as(
        "SELECT owner, content FROM agent_message
         WHERE conversation_id = ? AND seq <= ? ORDER BY seq",
    )
    .bind(id)
    .bind(seq)
    .fetch_all(pool)
    .await
}

/// How many messages conversation `id` has up to and with `seq`.
pub(crate) async fn count_to(pool: &SqlitePool, id: &str, seq: i64) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT COUNT(*) FROM agent_message WHERE conversation_id = ? AND seq <= ?")
        .bind(id)
        .bind(seq)
        .fetch_one(pool)
        .await
}

/// Message `seq` of conversation `id`: owner and message.
pub(crate) async fn message(
    pool: &SqlitePool,
    id: &str,
    seq: i64,
) -> sqlx::Result<Option<(String, String)>> {
    sqlx::query_as("SELECT owner, content FROM agent_message WHERE conversation_id = ? AND seq = ?")
        .bind(id)
        .bind(seq)
        .fetch_optional(pool)
        .await
}

/// A `bot_turn` row.
#[derive(sqlx::FromRow)]
pub(crate) struct BotTurn {
    pub conversation_id: String,
    pub state: String,
    pub reply_seq: Option<i64>,
    pub changeset_id: Option<String>,
}

/// The turn recorded under `key`.
pub(crate) async fn bot_turn(
    conn: impl sqlx::SqliteExecutor<'_>,
    key: &str,
) -> anyhow::Result<Option<BotTurn>> {
    sqlx::query_as(
        "SELECT conversation_id, state, reply_seq, changeset_id FROM bot_turn WHERE key = ?",
    )
    .bind(key)
    .fetch_optional(conn)
    .await
    .context("reading the bot turn")
}

/// What stood under a key when it was claimed.
pub(crate) enum Claimed {
    /// Nothing: a `running` row stands there now, on this conversation.
    New(String),
    /// Another delivery took it in between.
    Taken,
    Found(BotTurn),
}

/// Finds or claims the row for `key` in one immediate transaction, so two
/// deliveries of one message cannot both claim it. `conversation` names the
/// new row's conversation and is asked only when there is no row.
/// Why here: a chat client's turn is claimed and closed by key, under no record.
pub(crate) async fn claim(
    pool: &SqlitePool,
    key: &str,
    conversation: impl FnOnce() -> String,
    now: &str,
) -> anyhow::Result<Claimed> {
    let mut tx = karb_core::db::begin_write_in(pool)
        .await
        .context("claiming the bot turn")?;
    if let Some(found) = bot_turn(&mut *tx, key).await? {
        tx.commit().await.context("reading the bot turn")?;
        return Ok(Claimed::Found(found));
    }
    let conversation = conversation();
    let claimed = sqlx::query(
        "INSERT INTO bot_turn (key, conversation_id, state, at) VALUES (?, ?, 'running', ?)
         ON CONFLICT (key) DO NOTHING",
    )
    .bind(key)
    .bind(&conversation)
    .bind(now)
    .execute(&mut *tx)
    .await
    .context("claiming the bot turn")?
    .rows_affected();
    tx.commit().await.context("claiming the bot turn")?;
    Ok(if claimed == 1 {
        Claimed::New(conversation)
    } else {
        Claimed::Taken
    })
}

/// Marks the `running` row of `key` done, in the write that stores its
/// messages; an error when there is none.
/// Why here: a chat client's turn is claimed and closed by key, under no record.
pub(crate) async fn finish(
    tx: &mut SqliteConnection,
    key: &str,
    reply_seq: i64,
    changeset_id: Option<&str>,
) -> anyhow::Result<()> {
    let done = sqlx::query(
        "UPDATE bot_turn SET state = 'done', reply_seq = ?, changeset_id = ?
         WHERE key = ? AND state = 'running'",
    )
    .bind(reply_seq)
    .bind(changeset_id)
    .bind(key)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    anyhow::ensure!(done == 1, "bot turn record missing");
    Ok(())
}

/// Deletes the `running` row of `key`; never touches a `done` row.
/// Why here: a chat client's turn is claimed and closed by key, under no record.
pub(crate) async fn drop_running(pool: &SqlitePool, key: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM bot_turn WHERE key = ? AND state = 'running'")
        .bind(key)
        .execute(pool)
        .await
        .map(drop)
}

/// `(conversation_id, last message's time, first typed message)`: `owner`'s
/// newest `limit`, each with every message theirs.
pub(crate) async fn newest(
    pool: &SqlitePool,
    owner: &str,
    limit: i64,
) -> anyhow::Result<Vec<(String, String, Option<String>)>> {
    Ok(sqlx::query_as(
        "SELECT m.conversation_id, MAX(m.at) AS updated_at,
                (SELECT u.content FROM agent_message u
                 WHERE u.conversation_id = m.conversation_id AND u.role = 'user'
                 ORDER BY u.seq LIMIT 1)
         FROM agent_message m
         GROUP BY m.conversation_id
         HAVING MIN(m.owner) = ?1 AND MAX(m.owner) = ?1
         ORDER BY updated_at DESC, m.conversation_id DESC
         LIMIT ?2",
    )
    .bind(owner)
    .bind(limit)
    .fetch_all(pool)
    .await?)
}

/// Why here: the engine's own retention, in the sweep's one transaction.
pub(crate) async fn delete_turns(
    db: impl SqliteExecutor<'_>,
    run_ids: &str,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query("DELETE FROM engine_chat_turn WHERE run_id IN (SELECT value FROM json_each(?))")
        .bind(run_ids)
        .execute(db)
        .await
}

/// Why here: one row per filed chat turn, written with its event in one transaction.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn file_turn(
    db: impl SqliteExecutor<'_>,
    run_id: &str,
    key: Option<&str>,
    conversation_id: &str,
    owner_sub: &str,
    reply_seq: i64,
    changeset_id: Option<&str>,
    proposal_ids: String,
    at: &str,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "INSERT INTO engine_chat_turn
                 (run_id, key, conversation_id, owner_sub, reply_seq, changeset_id,
                  proposal_ids, at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(run_id)
    .bind(key)
    .bind(conversation_id)
    .bind(owner_sub)
    .bind(reply_seq)
    .bind(changeset_id)
    .bind(proposal_ids)
    .bind(at)
    .execute(db)
    .await
}
