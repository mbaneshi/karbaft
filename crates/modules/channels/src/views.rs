//! Reading: the list of threads, one thread with its messages, and marking a
//! thread read. An outbound message shows its real stage, read from the
//! kernel's outbox (`sdk::outbox::progress`); nothing here shows an address
//! in full, and only `channels.thread` returns bodies.

use crate::guard;
use crate::records::Thread;
use crate::send::update;
use karb_core::sdk::outbox::{Progress, progress};
use karb_core::sdk::{Autonomy, Command, CommandError, Ctx, Db, Entity, anyhow, async_trait, sqlx};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const DEFAULT_LIMIT: u32 = 50;
const MAX_LIMIT: u32 = 200;
const MESSAGE_LIMIT: i64 = 200;
const PERMISSION: &str = "channels:read";

/// First 4 and last 2 characters of an address (`0912…67`); a short one is
/// fully hidden.
fn mask(address: &str) -> String {
    let chars: Vec<char> = address.chars().collect();
    if chars.len() <= 6 {
        return "…".to_owned();
    }
    let head: String = chars[..4].iter().collect();
    let tail: String = chars[chars.len() - 2..].iter().collect();
    format!("{head}…{tail}")
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct ThreadItem {
    pub id: String,
    pub channel: String,
    pub contact_id: Option<String>,
    pub contact_name: Option<String>,
    pub address_masked: String,
    pub state: String,
    pub unread: u32,
    pub last_at: Option<String>,
    /// The refusal code or the stage word of the last message; never its text.
    pub last_preview_masked: Option<String>,
}

type ThreadRow = (String, String, String);

fn thread_item(
    (id, data, created_at): ThreadRow,
    names: &mut HashMap<String, Option<String>>,
) -> Option<ThreadItem> {
    let t: Thread = serde_json::from_str(&data).ok()?;
    let contact_name = t
        .contact_id
        .as_ref()
        .and_then(|c| names.get(c).cloned().flatten());
    let last_at = [t.last_in_at.clone(), t.last_out_at.clone()]
        .into_iter()
        .flatten()
        .max()
        .or(Some(created_at));
    Some(ThreadItem {
        id,
        channel: t.channel,
        contact_id: t.contact_id,
        contact_name,
        address_masked: mask(&t.address),
        state: t.state,
        unread: t.unread,
        last_at,
        last_preview_masked: None,
    })
}

async fn contact_name(
    conn: &mut karb_core::sdk::SqliteConnection,
    id: &str,
) -> anyhow::Result<Option<String>> {
    let row: Option<(Option<String>,)> =
        sqlx::query_as("SELECT json_extract(data, '$.name') FROM crm_crm_contact WHERE id = ?")
            .bind(id)
            .fetch_optional(conn)
            .await
            // The CRM may be off or not installed: no table, no name.
            .unwrap_or(None);
    Ok(row.and_then(|r| r.0))
}

// ---- channels.threads ------------------------------------------------

pub(crate) struct Threads {
    pub(crate) db: Db,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ThreadsInput {
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default)]
    pub channel: Option<String>,
    #[serde(default)]
    pub limit: Option<u32>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct ThreadsOutput {
    pub items: Vec<ThreadItem>,
}

#[async_trait]
impl Command for Threads {
    const NAME: &'static str = "channels.threads";
    const DESCRIPTION: &'static str =
        "Lists conversations, newest first, with masked addresses and no message text.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ThreadsInput;
    type Output = ThreadsOutput;

    async fn execute(&self, _ctx: &Ctx, i: ThreadsInput) -> Result<ThreadsOutput, CommandError> {
        let limit = i.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
        let mut read = self.db.read().await?;
        let rows: Vec<ThreadRow> = sqlx::query_as(
            "SELECT id, data, created_at FROM channels_channels_thread
             WHERE (?1 IS NULL OR json_extract(data, '$.state') = ?1)
               AND (?2 IS NULL OR json_extract(data, '$.channel') = ?2)
             ORDER BY MAX(COALESCE(json_extract(data, '$.last_in_at'), ''),
                          COALESCE(json_extract(data, '$.last_out_at'), ''), created_at) DESC,
                      id DESC
             LIMIT ?3",
        )
        .bind(i.state)
        .bind(i.channel)
        .bind(i64::from(limit))
        .fetch_all(read.conn())
        .await
        .map_err(anyhow::Error::from)?;
        let mut names: HashMap<String, Option<String>> = HashMap::new();
        for (_, data, _) in &rows {
            if let Some(c) = serde_json::from_str::<Thread>(data)
                .ok()
                .and_then(|t| t.contact_id)
                && !names.contains_key(&c)
            {
                let n = contact_name(read.conn(), &c).await?;
                names.insert(c, n);
            }
        }
        let mut items: Vec<ThreadItem> = rows
            .into_iter()
            .filter_map(|r| thread_item(r, &mut names))
            .collect();
        // The last message of each thread: its refusal code or stage word.
        let mut last: Vec<(usize, Option<String>, Option<String>, Option<String>)> = Vec::new();
        for (n, item) in items.iter().enumerate() {
            let row: Option<(String, Option<String>, Option<String>)> = sqlx::query_as(
                "SELECT json_extract(data, '$.direction'), json_extract(data, '$.outbox_id'),
                        json_extract(data, '$.refused')
                 FROM channels_channels_message WHERE json_extract(data, '$.thread_id') = ?
                 ORDER BY created_at DESC, rowid DESC LIMIT 1",
            )
            .bind(&item.id)
            .fetch_optional(read.conn())
            .await
            .map_err(anyhow::Error::from)?;
            if let Some((dir, outbox, refused)) = row {
                last.push((n, Some(dir), outbox, refused));
            }
        }
        let ids: Vec<String> = last.iter().filter_map(|l| l.2.clone()).collect();
        let stages = progress(read.conn(), &ids).await?;
        for (n, dir, outbox, refused) in last {
            items[n].last_preview_masked = Some(match (dir.as_deref(), refused, outbox) {
                (_, Some(code), _) => code,
                (Some("in"), _, _) => "received".to_owned(),
                (_, _, Some(o)) => stage_word(stages.get(&o)),
                _ => "unknown".to_owned(),
            });
        }
        Ok(ThreadsOutput { items })
    }
}

fn stage_word(p: Option<&Progress>) -> String {
    match p {
        Some(p) => serde_json::to_value(p.stage)
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_else(|| "unknown".to_owned()),
        None => "unknown".to_owned(),
    }
}

// ---- channels.thread -------------------------------------------------

pub(crate) struct ThreadView {
    pub(crate) db: Db,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ThreadInput {
    pub thread_id: String,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct ContactRef {
    pub id: String,
    pub name: Option<String>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct MessageItem {
    pub id: String,
    pub direction: String,
    pub origin: String,
    pub body: String,
    pub at: String,
    /// The outbox stage of an outbound message; `unknown` when the row is
    /// gone, `refused` when the send was refused, null for inbound.
    pub stage: Option<String>,
    pub why: Option<String>,
    pub refused: Option<String>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct ThreadDetail {
    pub id: String,
    pub channel: String,
    /// The address masked as in the list; the full number or chat id is
    /// never sent to the screen.
    pub address_masked: String,
    pub state: String,
    pub unread: u32,
    pub last_in_at: Option<String>,
    pub last_out_at: Option<String>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct ThreadOutput {
    pub thread: ThreadDetail,
    pub contact: Option<ContactRef>,
    pub messages: Vec<MessageItem>,
}

#[async_trait]
impl Command for ThreadView {
    const NAME: &'static str = "channels.thread";
    const DESCRIPTION: &'static str =
        "One conversation with its messages (oldest first) and the real stage of each sent one.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ThreadInput;
    type Output = ThreadOutput;

    async fn execute(&self, _ctx: &Ctx, i: ThreadInput) -> Result<ThreadOutput, CommandError> {
        let mut read = self.db.read().await?;
        let row: Option<(String,)> =
            sqlx::query_as("SELECT data FROM channels_channels_thread WHERE id = ?")
                .bind(&i.thread_id)
                .fetch_optional(read.conn())
                .await
                .map_err(anyhow::Error::from)?;
        let Some((data,)) = row else {
            return Err(CommandError::EntityNotFound);
        };
        let t: Thread = serde_json::from_str(&data).map_err(anyhow::Error::from)?;
        let contact = match t.contact_id.as_deref() {
            None => None,
            Some(c) => {
                let name = contact_name(read.conn(), c).await?;
                // A contact that is gone is null, not a dangling id.
                let exists: Option<(i64,)> =
                    sqlx::query_as("SELECT 1 FROM crm_crm_contact WHERE id = ?")
                        .bind(c)
                        .fetch_optional(read.conn())
                        .await
                        .unwrap_or(None);
                exists.map(|_| ContactRef {
                    id: c.to_owned(),
                    name,
                })
            }
        };
        let mut rows: Vec<(String, String, String)> = sqlx::query_as(
            "SELECT id, data, created_at FROM channels_channels_message
             WHERE json_extract(data, '$.thread_id') = ?
             ORDER BY created_at DESC, rowid DESC LIMIT ?",
        )
        .bind(&i.thread_id)
        .bind(MESSAGE_LIMIT)
        .fetch_all(read.conn())
        .await
        .map_err(anyhow::Error::from)?;
        rows.reverse();
        let mut parsed = Vec::with_capacity(rows.len());
        for (id, data, at) in rows {
            if let Ok(m) = serde_json::from_str::<crate::records::Message>(&data) {
                parsed.push((id, m, at));
            }
        }
        let ids: Vec<String> = parsed
            .iter()
            .filter_map(|(_, m, _)| m.outbox_id.clone())
            .collect();
        let stages = progress(read.conn(), &ids).await?;
        let messages = parsed
            .into_iter()
            .map(|(id, m, at)| {
                let (stage, why) = if m.refused.is_some() {
                    (Some("refused".to_owned()), None)
                } else if m.direction == "in" {
                    (None, None)
                } else if let Some(o) = &m.outbox_id {
                    let p = stages.get(o);
                    (Some(stage_word(p)), p.and_then(|p| p.why.clone()))
                } else {
                    (Some("unknown".to_owned()), None)
                };
                MessageItem {
                    id,
                    direction: m.direction,
                    origin: m.origin,
                    body: m.body,
                    at,
                    stage,
                    why,
                    refused: m.refused,
                }
            })
            .collect();
        Ok(ThreadOutput {
            thread: ThreadDetail {
                id: i.thread_id,
                channel: t.channel,
                address_masked: mask(&t.address),
                state: t.state,
                unread: t.unread,
                last_in_at: t.last_in_at,
                last_out_at: t.last_out_at,
            },
            contact,
            messages,
        })
    }
}

// ---- channels.mark_read ----------------------------------------------

pub(crate) struct MarkRead {
    pub(crate) db: Db,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MarkReadInput {
    pub thread_id: String,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct MarkReadOutput {
    pub thread_id: String,
    pub unread: u32,
}

#[async_trait]
impl Command for MarkRead {
    const NAME: &'static str = "channels.mark_read";
    const DESCRIPTION: &'static str = "Marks a conversation as read.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = MarkReadInput;
    type Output = MarkReadOutput;

    async fn execute(&self, ctx: &Ctx, i: MarkReadInput) -> Result<MarkReadOutput, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let row: Option<(String, i64)> =
            sqlx::query_as("SELECT data, version FROM channels_channels_thread WHERE id = ?")
                .bind(&i.thread_id)
                .fetch_optional(tx.conn())
                .await
                .map_err(anyhow::Error::from)?;
        let Some((data, version)) = row else {
            return Err(CommandError::EntityNotFound);
        };
        let mut t: Thread = serde_json::from_str(&data).map_err(anyhow::Error::from)?;
        if t.unread != 0 {
            t.unread = 0;
            update(&mut tx, ctx, Thread::TYPE, &i.thread_id, &t, version).await?;
        }
        guard::check_consumed(tx.conn()).await?;
        tx.commit().await?;
        Ok(MarkReadOutput {
            thread_id: i.thread_id,
            unread: 0,
        })
    }
}
