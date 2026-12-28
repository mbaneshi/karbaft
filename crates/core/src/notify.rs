//! Owner notifications over the platform's Bale bot and, when the owner
//! sets a mobile number, SMS. The owner links their Bale chat once with a
//! short-lived code; afterwards `owner` queues the message on every set-up
//! channel in the caller's own transaction (the outbox delivers it).

use crate::capability::Capabilities;
use crate::clock::to_db;
use crate::command::{Autonomy, Command, CommandError, FieldErrors};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::outbox;
use crate::settings::site::SiteSettings;
use crate::settings::{SettingsGroup, SettingsStore};
use crate::text::search_key;
use crate::types::phone::{Country, local_mobile};
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use rand::Rng;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{SqliteConnection, SqlitePool};

const CODE_TTL_MINUTES: i64 = 10;
/// Wrong 6-digit guesses a live code absorbs before it is burned.
const MAX_MISSES: i64 = 5;
/// `event_log.cause` of the settings change a Bale link makes.
pub const LINK_CAUSE: &str = "notify:link";

/// Kernel settings group `notify`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["bale_chat_id", "sms_phone"]))]
pub struct NotifySettings {
    #[schemars(extend("x-label" = "گفتگوی بله", "x-widget" = "bale_link"))]
    pub bale_chat_id: Option<String>,
    /// The owner's mobile; when set, every owner notification also goes
    /// out by SMS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-label" = "موبایل برای اعلان پیامکی", "x-widget" = "text"))]
    pub sms_phone: Option<String>,
}

impl SettingsGroup for NotifySettings {
    const GROUP: &'static str = "notify";
    const LABEL: &'static str = "اعلان‌ها";
    // AUDIT_VALUES stays empty: the owner's Bale chat id and mobile are
    // personal (K6).

    fn check(&self) -> Result<(), FieldErrors> {
        self.check_in(Country::Ir)
    }

    fn check_in(&self, country: Country) -> Result<(), FieldErrors> {
        match self.sms_phone.as_deref().filter(|p| !p.trim().is_empty()) {
            Some(p) if local_mobile(p, country).is_none() => Err({
                let mut e = FieldErrors::default();
                e.insert(
                    "/sms_phone".into(),
                    "phone".into(),
                    "شمارهٔ موبایل درست نیست.".into(),
                );
                e
            }),
            _ => Ok(()),
        }
    }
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
        let mut tx = crate::db::begin_write_in(&self.pool)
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
pub async fn has_live_code(pool: &SqlitePool, now: DateTime<Utc>) -> anyhow::Result<bool> {
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM notify_link_codes WHERE used_at IS NULL AND expires_at > ?",
    )
    .bind(to_db(now))
    .fetch_one(pool)
    .await?;
    Ok(n > 0)
}

/// Reads bot updates from `*offset`; a message whose text (Persian digits
/// normalised) is a live code links that chat. The offset moves past every
/// update seen. Returns how many chats were linked.
pub async fn poll_links(
    settings: &SettingsStore,
    caps: &Capabilities,
    ctx: &Ctx,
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
        if is_code && !u.chat_id.is_empty() && link(settings, ctx, &text, &u.chat_id).await? {
            linked += 1;
            settings.changed(NotifySettings::GROUP);
        }
        *offset = (*offset).max(u.update_id + 1);
    }
    Ok(linked)
}

async fn link(
    settings: &SettingsStore,
    ctx: &Ctx,
    code: &str,
    chat_id: &str,
) -> anyhow::Result<bool> {
    let ctx = Ctx {
        lang: None,
        actor: crate::auth::Actor::system(),
        cause: Some(LINK_CAUSE.to_owned()),
        ..ctx.clone()
    };
    let now = to_db(ctx.clock.now());
    let mut tx = crate::db::begin_write_in(settings.pool()).await?;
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

    // Through the store (AUDIT S3): the same validation, revision and
    // `settings.updated` event as `settings.update`, on this transaction so
    // the confirmation below is enqueued atomically. The code update above
    // holds the write lock, so the version read here cannot go stale.
    let group = NotifySettings::GROUP;
    let version = settings.version_in_tx(&mut tx, group).await?;
    // Keep the rest of the group (e.g. the SMS number): only the chat changes.
    let mut value = read_group::<NotifySettings>(&mut tx)
        .await?
        .unwrap_or_default();
    value.bale_chat_id = Some(chat_id.to_owned());
    settings
        .put_in_tx(
            &mut tx,
            &ctx,
            None,
            group,
            serde_json::to_value(&value)?,
            version,
        )
        .await
        .map_err(|e| anyhow::anyhow!("linking the Bale chat: {e}"))?;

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

/// Queues `text` for the owner on every set-up channel (the linked Bale
/// chat, the SMS number), on the caller's transaction. Returns false (and
/// writes nothing) when no channel is set up.
pub async fn owner(tx: &mut SqliteConnection, ctx: &Ctx, text: &str) -> anyhow::Result<bool> {
    owner_via(tx, ctx, text, true, true).await
}

impl crate::record_hook::RecordHook<'_> {
    /// Queues the owner's message on the channels asked for ([`owner_via`]).
    pub async fn tell_owner(&mut self, text: &str, bale: bool, sms: bool) -> anyhow::Result<bool> {
        owner_via(self.conn, self.ctx, text, bale, sms).await
    }
}

/// Like [`owner`], limited to the channels asked for (`bale`, `sms`); a
/// channel that is asked for but not set up is skipped.
pub async fn owner_via(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    text: &str,
    bale: bool,
    sms: bool,
) -> anyhow::Result<bool> {
    let settings = read_group::<NotifySettings>(tx).await?.unwrap_or_default();
    let mut queued = false;
    if let Some(chat) = settings.bale_chat_id.filter(|c| bale && !c.is_empty()) {
        outbox::enqueue(tx, ctx, "bale", &chat, text).await?;
        queued = true;
    }
    let phone = match settings.sms_phone.as_deref().filter(|_| sms) {
        Some(p) => crate::settings::mobile_in(tx, p).await?,
        None => None,
    };
    if let Some(phone) = phone {
        outbox::enqueue(tx, ctx, "sms", &phone, text).await?;
        queued = true;
    }
    Ok(queued)
}
