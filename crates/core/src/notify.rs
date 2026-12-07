//! Owner notifications over the platform's Bale bot. The owner links their
//! chat once with a short-lived code; afterwards `owner` queues a message in
//! the caller's own transaction (the outbox delivers it).

use crate::capability::Capabilities;
use crate::clock::{Clock, to_db};
use crate::command::{Autonomy, Command, CommandError};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::events::{Bus, Event};
use crate::ids::UuidV7;
use crate::outbox;
use crate::settings::SettingsGroup;
use crate::settings::site::SiteSettings;
use crate::text::search_key;
use async_trait::async_trait;
use chrono::Duration;
use rand::Rng;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{SqliteConnection, SqlitePool};
use std::sync::Arc;

const CODE_TTL_MINUTES: i64 = 10;
/// Wrong 6-digit guesses a live code absorbs before it is burned.
const MAX_MISSES: i64 = 5;

/// Kernel settings group `notify`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NotifySettings {
    #[schemars(extend("x-label" = "گفتگوی بله", "x-widget" = "bale_link"))]
    pub bale_chat_id: Option<String>,
}

impl SettingsGroup for NotifySettings {
    const GROUP: &'static str = "notify";
    const LABEL: &'static str = "اعلان‌ها";
    // AUDIT_VALUES stays empty: the owner's Bale chat id is personal (K6).
}

/// `notify.link_code`: issues a 6-digit code the owner sends to the bot.
pub struct LinkCode {
    pool: SqlitePool,
}

impl LinkCode {
    pub fn new(pool: SqlitePool) -> LinkCode {
        LinkCode { pool }
    }
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LinkCodeInput {}

#[derive(Debug, Serialize)]
pub struct LinkCodeOutput {
    pub code: String,
    pub expires_at: String,
}

fn new_code() -> String {
    // 32 random bits mod 10^6: the bias (~2e-4 relative) is irrelevant for a
    // 10-minute, single-use code.
    let n = rand::rng().next_u32() % 1_000_000;
    format!("{n:06}")
}

#[async_trait]
impl Command for LinkCode {
    const NAME: &'static str = "notify.link_code";
    const DESCRIPTION: &'static str =
        "Issue a one-time code that links the owner's Bale chat to the site (valid 10 minutes).";
    const PERMISSION: &'static str = "notify:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = LinkCodeInput;
    type Output = LinkCodeOutput;

    async fn execute(
        &self,
        ctx: &Ctx,
        _input: LinkCodeInput,
    ) -> Result<LinkCodeOutput, CommandError> {
        let code = new_code();
        let expires_at = to_db(ctx.clock.now() + Duration::minutes(CODE_TTL_MINUTES));
        let mut tx = self
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(anyhow::Error::from)?;
        // A new code replaces every earlier one (live, used or expired).
        sqlx::query("DELETE FROM notify_link_codes")
            .execute(&mut *tx)
            .await
            .map_err(anyhow::Error::from)?;
        sqlx::query("INSERT INTO notify_link_codes (code, expires_at) VALUES (?, ?)")
            .bind(&code)
            .bind(&expires_at)
            .execute(&mut *tx)
            .await
            .map_err(anyhow::Error::from)?;
        // The code itself is a secret and never enters the log.
        eventlog::append(
            &mut tx,
            ctx,
            Some(Self::NAME),
            NewEvent {
                entity_type: "notify_link_code",
                entity_id: "link",
                event: "link_code.issued",
                before: None,
                after: Some(json!({ "expires_at": expires_at })),
                changed: None,
            },
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(LinkCodeOutput { code, expires_at })
    }
}

/// True while some code is unused and unexpired (the poller's gate).
pub async fn has_live_code(pool: &SqlitePool, clock: &dyn Clock) -> anyhow::Result<bool> {
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM notify_link_codes WHERE used_at IS NULL AND expires_at > ?",
    )
    .bind(to_db(clock.now()))
    .fetch_one(pool)
    .await?;
    Ok(n > 0)
}

/// Reads bot updates from `*offset`; a message whose text (Persian digits
/// normalised) is a live code links that chat. The offset moves past every
/// update seen. Returns how many chats were linked.
pub async fn poll_links(
    pool: &SqlitePool,
    caps: &Capabilities,
    clock: Arc<dyn Clock>,
    bus: &Bus,
    offset: &mut i64,
) -> anyhow::Result<usize> {
    if !caps.has("messenger") {
        return Ok(0);
    }
    let updates = caps.messenger().updates(*offset).await?;
    let mut linked = 0;
    for u in updates {
        let text = search_key(&u.text);
        let is_code = text.len() == 6 && text.bytes().all(|b| b.is_ascii_digit());
        if is_code && !u.chat_id.is_empty() && link(pool, &clock, &text, &u.chat_id).await? {
            linked += 1;
            bus.emit(Event::SettingsChanged {
                group: NotifySettings::GROUP.to_string(),
            });
        }
        *offset = (*offset).max(u.update_id + 1);
    }
    Ok(linked)
}

async fn link(
    pool: &SqlitePool,
    clock: &Arc<dyn Clock>,
    code: &str,
    chat_id: &str,
) -> anyhow::Result<bool> {
    let ctx = Ctx {
        actor: crate::auth::Actor::system(),
        clock: clock.clone(),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let now = to_db(clock.now());
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let used = sqlx::query(
        "UPDATE notify_link_codes SET used_at = ?
         WHERE code = ? AND used_at IS NULL AND expires_at > ?",
    )
    .bind(&now)
    .bind(code)
    .bind(&now)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if used == 0 {
        // A wrong 6-digit guess counts against the live code; enough misses
        // burn it, so the code cannot be brute-forced.
        sqlx::query(
            "UPDATE notify_link_codes SET misses = misses + 1,
               used_at = CASE WHEN misses + 1 >= ? THEN ? END
             WHERE used_at IS NULL AND expires_at > ?",
        )
        .bind(MAX_MISSES)
        .bind(&now)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        return Ok(false);
    }

    let group = NotifySettings::GROUP;
    let before: Option<(String, i64)> =
        sqlx::query_as(r#"SELECT value, version FROM settings WHERE "group" = ?"#)
            .bind(group)
            .fetch_optional(&mut *tx)
            .await?;
    let value = json!({ "bale_chat_id": chat_id });
    let text = value.to_string();
    let version = before.as_ref().map_or(1, |(_, v)| v + 1);
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
           VALUES (?, ?, ?, ?, ?)
           ON CONFLICT("group") DO UPDATE SET value = excluded.value,
             version = excluded.version, updated_by = excluded.updated_by,
             updated_at = excluded.updated_at"#,
    )
    .bind(group)
    .bind(&text)
    .bind(version)
    .bind(&ctx.actor.sub)
    .bind(&now)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO revisions (id, entity, entity_id, version, value, author, at)
         VALUES (?, 'settings', ?, ?, ?, ?, ?)",
    )
    .bind(ctx.ids.new_id())
    .bind(group)
    .bind(version)
    .bind(&text)
    .bind(&ctx.actor.sub)
    .bind(&now)
    .execute(&mut *tx)
    .await?;
    let before = before
        .map(|(t, _)| serde_json::from_str::<Value>(&t))
        .transpose()?;
    // The writes above hold the write lock, so the chain cannot fork.
    eventlog::append(&mut tx, &ctx, None, {
        let (before, after, changed) =
            eventlog::safe_payload(NotifySettings::AUDIT_VALUES, before, Some(value));
        NewEvent {
            entity_type: "settings",
            entity_id: group,
            event: "linked",
            before,
            after,
            changed,
        }
    })
    .await?;

    let site = read_group::<SiteSettings>(&mut tx)
        .await?
        .unwrap_or_default();
    outbox::enqueue(
        &mut tx,
        &ctx,
        "bale",
        chat_id,
        &format!("گفتگوی بله به سایت {} وصل شد.", site.name),
    )
    .await?;
    tx.commit().await?;
    Ok(true)
}

async fn read_group<G: SettingsGroup>(tx: &mut SqliteConnection) -> anyhow::Result<Option<G>> {
    let row: Option<String> = sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = ?"#)
        .bind(G::GROUP)
        .fetch_optional(&mut *tx)
        .await?;
    Ok(row.map(|t| serde_json::from_str(&t)).transpose()?)
}

/// Queues `text` for the owner's linked chat on the caller's transaction.
/// Returns false (and writes nothing) when no chat is linked.
pub async fn owner(tx: &mut SqliteConnection, ctx: &Ctx, text: &str) -> anyhow::Result<bool> {
    let settings = read_group::<NotifySettings>(tx).await?.unwrap_or_default();
    match settings.bale_chat_id.filter(|c| !c.is_empty()) {
        Some(chat) => {
            outbox::enqueue(tx, ctx, "bale", &chat, text).await?;
            Ok(true)
        }
        None => Ok(false),
    }
}
