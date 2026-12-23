//! Tells the owner, in his own Telegram chat, that a message arrived on one of his own channels
//! (Instagram, WhatsApp through the bridge). It does not reply and does not keep the text: the
//! stored event already holds the body for its short retention, and the alert carries only a
//! short, cleaned excerpt.
//!
//! Safe to run twice (the processing job may): a message is announced once, recorded in the event
//! log under `inbound_alert` as the proof. A failed send is an error, so the job retries it.
//! A burst is capped: after [`CAP`] alerts in [`WINDOW_MINUTES`] one line says that more arrived,
//! and the rest are counted in the log only.
//!
//! The Telegram channel itself is never announced here: a message the owner writes to his own bot
//! is not news, and announcing it to the same chat would loop.

use crate::inbound_work::{Delivery, InboundHandler};
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use karb_core::capability::MessengerProvider;
use karb_core::capability::inbound::Inbound;
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_provider_telegram::Telegram;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::collections::VecDeque;
use std::sync::Mutex;

const ENTITY: &str = "inbound_alert";
const EVENT: &str = "inbound_alert.sent";
/// Alerts allowed in one window.
pub const CAP: usize = 20;
pub const WINDOW_MINUTES: i64 = 10;
/// Characters of the message shown in the alert.
pub const EXCERPT_CHARS: usize = 200;

pub struct TelegramAlert {
    telegram: Telegram,
    chat_id: String,
    pool: SqlitePool,
    sent: Mutex<VecDeque<DateTime<Utc>>>,
    /// The window in which the "more arrived" line was already sent.
    capped_at: Mutex<Option<DateTime<Utc>>>,
}

enum Room {
    Yes,
    /// The cap was just reached: send the one summary line.
    Summary,
    No,
}

impl TelegramAlert {
    pub fn new(telegram: Telegram, chat_id: String, pool: SqlitePool) -> TelegramAlert {
        TelegramAlert {
            telegram,
            chat_id,
            pool,
            sent: Mutex::default(),
            capped_at: Mutex::default(),
        }
    }

    fn room(&self, now: DateTime<Utc>) -> Room {
        let mut sent = self.sent.lock().unwrap_or_else(|p| p.into_inner());
        while sent
            .front()
            .is_some_and(|t| now - *t >= Duration::minutes(WINDOW_MINUTES))
        {
            sent.pop_front();
        }
        if sent.len() < CAP {
            return Room::Yes;
        }
        let mut capped = self.capped_at.lock().unwrap_or_else(|p| p.into_inner());
        let fresh = capped.is_none_or(|t| now - t >= Duration::minutes(WINDOW_MINUTES));
        if fresh {
            *capped = Some(now);
            Room::Summary
        } else {
            Room::No
        }
    }

    fn used(&self, now: DateTime<Utc>) {
        self.sent
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push_back(now);
    }
}

fn label(provider: &str) -> &str {
    match provider {
        "instagram" => "Instagram",
        "gowa" => "WhatsApp",
        other => other,
    }
}

/// Control characters become spaces, runs of spaces collapse, and the text is cut to `max`
/// characters. Telegram gets plain text (no parse mode), so nothing in it is interpreted.
fn excerpt(s: &str, max: usize) -> String {
    let cleaned = s
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>();
    let cleaned = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    if cleaned.chars().count() <= max {
        return cleaned;
    }
    let mut cut: String = cleaned.chars().take(max).collect();
    cut.push('…');
    cut
}

fn str_of<'a>(p: &'a Value, key: &str) -> &'a str {
    p[key].as_str().unwrap_or("")
}

/// The alert text for one message, or `None` when it is not worth one (a group chat).
fn describe(provider: &str, p: &Value) -> Option<String> {
    let (who, group) = match provider {
        "instagram" => (str_of(p, "igsid"), false),
        "gowa" => {
            let name = str_of(p, "from_name");
            let who = if name.is_empty() {
                str_of(p, "from")
            } else {
                name
            };
            (who, p["is_group"].as_bool() == Some(true))
        }
        _ => (str_of(p, "from_id"), false),
    };
    if group {
        return None;
    }
    let who = excerpt(who, 60);
    let who = if who.is_empty() {
        "someone".to_owned()
    } else {
        who
    };
    let text = excerpt(str_of(p, "text"), EXCERPT_CHARS);
    let body = if !text.is_empty() {
        text
    } else {
        let kinds: Vec<&str> = p["attachments"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        if kinds.is_empty() {
            "(no text)".to_owned()
        } else {
            format!("(no text: {})", kinds.join(", "))
        }
    };
    Some(format!("{} from {who}:\n{body}", label(provider)))
}

#[async_trait]
impl InboundHandler for TelegramAlert {
    async fn handle(&self, ctx: &Ctx, delivery: &Delivery, event: &Inbound) -> anyhow::Result<()> {
        let provider = delivery.provider.as_str();
        if provider == "telegram" {
            return Ok(());
        }
        let Some(text) = describe(provider, &event.payload) else {
            tracing::info!(provider, "inbound alert skipped: a group chat");
            return Ok(());
        };
        let message_id = str_of(&event.payload, "message_id");
        let key = format!("{provider}:{}:{message_id}", delivery.account);
        if !message_id.is_empty() {
            let seen: Option<i64> = sqlx::query_scalar(
                "SELECT 1 FROM event_log WHERE entity_type = ?1 AND entity_id = ?2 LIMIT 1",
            )
            .bind(ENTITY)
            .bind(&key)
            .fetch_optional(&self.pool)
            .await?;
            if seen.is_some() {
                return Ok(());
            }
        }
        let now = ctx.clock.now();
        let text = match self.room(now) {
            Room::Yes => text,
            Room::Summary => format!(
                "More than {CAP} messages arrived in {WINDOW_MINUTES} minutes; the rest are not shown here."
            ),
            Room::No => {
                tracing::warn!(provider, "inbound alert dropped: the burst cap is reached");
                return Ok(());
            }
        };
        self.telegram
            .send(&self.chat_id, &text)
            .await
            .map_err(|e| anyhow::anyhow!("telegram alert: {e}"))?;
        self.used(now);
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        eventlog::append(
            &mut tx,
            ctx,
            None,
            NewEvent {
                entity_type: ENTITY,
                entity_id: &key,
                event: EVENT,
                before: None,
                after: Some(json!({ "provider": provider })),
                changed: None,
            },
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }
}
