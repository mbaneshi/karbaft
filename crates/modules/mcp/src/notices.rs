//! Signed notices: when a request arrives, the site tells an address its
//! owner chose. A notice holds the event's name and ids, never record data:
//! the receiver reads the record with its own key.
//!
//! A person adds an address (`mcp.notice.create`) and gets its secret once.
//! The kernel's subscriptions queue one delivery per address and event
//! (`mcp.notice.queue`); the server makes the call between `claim` and
//! `finish`, and a failed one is tried again with a longer wait each time.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::Duration;
use karb_core::sdk::{
    ActorKind, Audit, Autonomy, Command, CommandError, Ctx, Db, FieldErrors, SubscriptionDecl,
    Value, anyhow, async_trait, json, sqlx,
};
use rand::Rng;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{EventInput, to_db};

/// What a notice can be about.
pub const EVENTS: [&str; 3] = ["lead.created", "shop_request.created", "booking.created"];
/// Addresses one person may hold.
pub const MAX_NOTICES: i64 = 5;
/// Tries for one delivery before it is given up.
pub const MAX_TRIES: i64 = 6;
/// A delivery that ended is forgotten after this many days.
pub const KEEP_DAYS: i64 = 30;
/// Seconds to wait after the first, second, … failed try.
const WAITS: [i64; 5] = [60, 300, 1800, 7200, 43200];
/// How long a claimed delivery waits for its answer before it may go again.
const CLAIM_SECS: i64 = 120;

const SYSTEM: &str = "mcp:system";

pub(crate) const SETUP: &str = "
CREATE TABLE IF NOT EXISTS mcp_notice (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    url TEXT NOT NULL,
    secret TEXT NOT NULL,
    events TEXT NOT NULL,
    created_at TEXT NOT NULL,
    removed_at TEXT
);
CREATE TABLE IF NOT EXISTS mcp_delivery (
    id TEXT PRIMARY KEY,
    notice_id TEXT NOT NULL,
    event TEXT NOT NULL,
    record_id TEXT NOT NULL,
    at TEXT NOT NULL,
    tries INTEGER NOT NULL,
    next_at TEXT NOT NULL,
    state TEXT NOT NULL,
    UNIQUE (notice_id, event, record_id)
);
";

fn other(e: impl Into<anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

fn invalid(pointer: &str, code: &str, message: &str) -> CommandError {
    let mut errors = FieldErrors::default();
    errors.insert(pointer.to_owned(), code.to_owned(), message.to_owned());
    CommandError::Invalid(errors)
}

/// An `https` address with a host name and no user in it. Where the name
/// leads is checked at every delivery.
fn checked_url(url: &str) -> Result<&str, CommandError> {
    let url = url.trim();
    let host = url
        .strip_prefix("https://")
        .and_then(|rest| rest.split(['/', '?', '#']).next())
        .unwrap_or_default();
    let plain = url.len() <= 500
        && !host.is_empty()
        && !host.contains('@')
        && !url.chars().any(|c| c.is_whitespace() || c.is_control());
    if !plain {
        return Err(invalid(
            "/url",
            "mcp.notice_url",
            "the address must start with https:// and hold no user name",
        ));
    }
    Ok(url)
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateInput {
    #[schemars(length(min = 9, max = 500))]
    pub url: String,
    /// Which events: any of `lead.created`, `shop_request.created`,
    /// `booking.created`.
    #[schemars(length(min = 1, max = 3))]
    pub events: Vec<String>,
}

#[derive(Serialize, JsonSchema)]
pub struct Created {
    pub id: String,
    /// The signing secret. Returned here once and never again.
    pub secret: String,
}

pub struct Create {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Create {
    const NAME: &'static str = "mcp.notice.create";
    const DESCRIPTION: &'static str = "Add an address the site tells, with a signed message, when a request arrives. The secret is returned once. People only.";
    const PERMISSION: &'static str = "mcp:manage";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = CreateInput;
    type Output = Created;

    async fn execute(&self, ctx: &Ctx, input: CreateInput) -> Result<Created, CommandError> {
        if ctx.actor.kind != ActorKind::Human {
            return Err(CommandError::Forbidden {
                reason: "only a signed-in person adds an address".to_owned(),
            });
        }
        let url = checked_url(&input.url)?;
        let mut events = input.events;
        events.sort();
        events.dedup();
        if events.is_empty() || !events.iter().all(|e| EVENTS.contains(&e.as_str())) {
            return Err(invalid("/events", "mcp.notice_events", "unknown event"));
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let held: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM mcp_notice WHERE user_id = ? AND removed_at IS NULL",
        )
        .bind(&ctx.actor.sub)
        .fetch_one(tx.conn())
        .await
        .map_err(other)?;
        if held >= MAX_NOTICES {
            return Err(CommandError::Invalid(FieldErrors::root(
                "mcp.too_many_notices",
                format!("at most {MAX_NOTICES} addresses; remove one first"),
            )));
        }
        let id = ctx.ids.new_id();
        let mut bytes = [0u8; 32];
        rand::rng().fill_bytes(&mut bytes);
        let secret = URL_SAFE_NO_PAD.encode(bytes);
        sqlx::query(
            "INSERT INTO mcp_notice (id, user_id, url, secret, events, created_at) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(&ctx.actor.sub)
        .bind(url)
        .bind(&secret)
        .bind(serde_json::to_string(&events).map_err(other)?)
        .bind(to_db(ctx.clock.now()))
        .execute(tx.conn())
        .await
        .map_err(other)?;
        tx.audit(
            ctx,
            Audit {
                entity_type: "mcp_notice",
                entity_id: &id,
                event: "mcp_notice.created",
                changed: &["url", "events"],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(Created { id, secret })
    }
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListInput {}

/// An address as its person sees it: never the secret.
#[derive(Serialize, JsonSchema)]
pub struct Info {
    pub id: String,
    pub url: String,
    pub events: Vec<String>,
    pub created_at: String,
    /// Deliveries given up after the last try.
    pub failed: i64,
}

#[derive(Serialize, JsonSchema)]
pub struct Notices {
    pub notices: Vec<Info>,
}

pub struct List {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for List {
    const NAME: &'static str = "mcp.notice.list";
    const DESCRIPTION: &'static str =
        "List the caller's own notice addresses. Never shows a secret. People only.";
    const PERMISSION: &'static str = "mcp:manage";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ListInput;
    type Output = Notices;

    async fn execute(&self, ctx: &Ctx, _input: ListInput) -> Result<Notices, CommandError> {
        let mut read = self.db.read().await?;
        let rows: Vec<(String, String, String, String, i64)> = sqlx::query_as(
            "SELECT n.id, n.url, n.events, n.created_at, \
             (SELECT COUNT(*) FROM mcp_delivery d WHERE d.notice_id = n.id AND d.state = 'failed') \
             FROM mcp_notice n WHERE n.user_id = ? AND n.removed_at IS NULL \
             ORDER BY n.created_at DESC, n.id DESC",
        )
        .bind(&ctx.actor.sub)
        .fetch_all(read.conn())
        .await
        .map_err(other)?;
        let notices = rows
            .into_iter()
            .map(|(id, url, events, created_at, failed)| Info {
                id,
                url,
                events: serde_json::from_str(&events).unwrap_or_default(),
                created_at,
                failed,
            })
            .collect();
        Ok(Notices { notices })
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemoveInput {
    pub id: String,
}

#[derive(Serialize, JsonSchema)]
pub struct Removed {
    pub removed: bool,
}

pub struct Remove {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Remove {
    const NAME: &'static str = "mcp.notice.remove";
    const DESCRIPTION: &'static str =
        "Remove one of the caller's own notice addresses; nothing more is sent to it. People only.";
    const PERMISSION: &'static str = "mcp:manage";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = RemoveInput;
    type Output = Removed;

    async fn execute(&self, ctx: &Ctx, input: RemoveInput) -> Result<Removed, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let n = sqlx::query(
            "UPDATE mcp_notice SET removed_at = ?, secret = '' \
             WHERE id = ? AND user_id = ? AND removed_at IS NULL",
        )
        .bind(to_db(ctx.clock.now()))
        .bind(&input.id)
        .bind(&ctx.actor.sub)
        .execute(tx.conn())
        .await
        .map_err(other)?
        .rows_affected();
        if n == 0 {
            return Err(CommandError::EntityNotFound);
        }
        tx.audit(
            ctx,
            Audit {
                entity_type: "mcp_notice",
                entity_id: &input.id,
                event: "mcp_notice.removed",
                changed: &["removed_at"],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(Removed { removed: true })
    }
}

#[derive(Serialize, JsonSchema)]
pub struct Queued {
    pub queued: u64,
}

pub struct Queue {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Queue {
    const NAME: &'static str = "mcp.notice.queue";
    const DESCRIPTION: &'static str =
        "System only: queue one delivery for each address that asked for this event.";
    const PERMISSION: &'static str = SYSTEM;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = EventInput;
    type Output = Queued;

    /// Safe to run twice: an address gets one delivery per event and record.
    async fn execute(&self, ctx: &Ctx, input: EventInput) -> Result<Queued, CommandError> {
        let now = to_db(ctx.clock.now());
        let mut tx = self.db.write(Self::NAME).await?;
        let notices: Vec<String> = sqlx::query_scalar(
            "SELECT id FROM mcp_notice WHERE removed_at IS NULL AND created_at <= ?1 \
             AND EXISTS (SELECT 1 FROM json_each(events) WHERE value = ?2)",
        )
        .bind(&input.at)
        .bind(&input.event)
        .fetch_all(tx.conn())
        .await
        .map_err(other)?;
        let mut queued = 0;
        for notice in notices {
            let id = ctx.ids.new_id();
            let added = sqlx::query(
                "INSERT OR IGNORE INTO mcp_delivery \
                 (id, notice_id, event, record_id, at, tries, next_at, state) \
                 VALUES (?, ?, ?, ?, ?, 0, ?, 'queued')",
            )
            .bind(&id)
            .bind(&notice)
            .bind(&input.event)
            .bind(&input.entity_id)
            .bind(&input.at)
            .bind(&now)
            .execute(tx.conn())
            .await
            .map_err(other)?
            .rows_affected();
            if added == 1 {
                tx.audit(
                    ctx,
                    Audit {
                        entity_type: "mcp_delivery",
                        entity_id: &id,
                        event: "mcp_delivery.queued",
                        changed: &["event", "record_id"],
                    },
                )
                .await?;
                queued += 1;
            }
        }
        tx.commit().await?;
        Ok(Queued { queued })
    }
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClaimInput {}

/// `id, url, secret, event, record_id, at` of the delivery to make.
type Due = (String, String, String, String, String, String);

pub struct Claim {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Claim {
    const NAME: &'static str = "mcp.notice.claim";
    const DESCRIPTION: &'static str = "System only: take the next delivery that is due.";
    const PERMISSION: &'static str = SYSTEM;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ClaimInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _input: ClaimInput) -> Result<Value, CommandError> {
        let now = ctx.clock.now();
        let mut tx = self.db.write(Self::NAME).await?;
        let due: Option<Due> = sqlx::query_as(
            "SELECT d.id, n.url, n.secret, d.event, d.record_id, d.at FROM mcp_delivery d \
             JOIN mcp_notice n ON n.id = d.notice_id AND n.removed_at IS NULL \
             WHERE d.state = 'queued' AND d.next_at <= ? ORDER BY d.next_at, d.id LIMIT 1",
        )
        .bind(to_db(now))
        .fetch_optional(tx.conn())
        .await
        .map_err(other)?;
        let Some((id, url, secret, event, record_id, at)) = due else {
            tx.commit().await?;
            return Ok(json!({"next": null}));
        };
        // Held: not taken again while the call is out.
        sqlx::query("UPDATE mcp_delivery SET next_at = ? WHERE id = ?")
            .bind(to_db(now + Duration::seconds(CLAIM_SECS)))
            .bind(&id)
            .execute(tx.conn())
            .await
            .map_err(other)?;
        tx.audit(
            ctx,
            Audit {
                entity_type: "mcp_delivery",
                entity_id: &id,
                event: "mcp_delivery.claimed",
                changed: &["next_at"],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(
            json!({"next": {"id": id, "url": url, "secret": secret, "event": event,
            "record_id": record_id, "at": at}}),
        )
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FinishInput {
    pub id: String,
    /// Whether the address answered with success.
    pub taken: bool,
}

pub struct Finish {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Finish {
    const NAME: &'static str = "mcp.notice.finish";
    const DESCRIPTION: &'static str = "System only: record how a delivery ended.";
    const PERMISSION: &'static str = SYSTEM;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = FinishInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: FinishInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let tries: Option<i64> =
            sqlx::query_scalar("SELECT tries FROM mcp_delivery WHERE id = ? AND state = 'queued'")
                .bind(&input.id)
                .fetch_optional(tx.conn())
                .await
                .map_err(other)?;
        let Some(tries) = tries else {
            tx.commit().await?;
            return Ok(json!({"done": false}));
        };
        let tries = tries + 1;
        let state = if input.taken {
            "sent"
        } else if tries >= MAX_TRIES {
            "failed"
        } else {
            "queued"
        };
        let wait = usize::try_from(tries - 1)
            .ok()
            .and_then(|i| WAITS.get(i))
            .copied()
            .unwrap_or(0);
        sqlx::query("UPDATE mcp_delivery SET tries = ?, state = ?, next_at = ? WHERE id = ?")
            .bind(tries)
            .bind(state)
            .bind(to_db(ctx.clock.now() + Duration::seconds(wait)))
            .bind(&input.id)
            .execute(tx.conn())
            .await
            .map_err(other)?;
        tx.audit(
            ctx,
            Audit {
                entity_type: "mcp_delivery",
                entity_id: &input.id,
                event: "mcp_delivery.tried",
                changed: &["tries", "state", "next_at"],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(json!({"done": true, "state": state}))
    }
}

pub(crate) fn subscriptions() -> [SubscriptionDecl; 3] {
    let on = |name, event| SubscriptionDecl {
        name,
        event,
        command: Queue::NAME,
        delay: std::time::Duration::ZERO,
        perms: &[SYSTEM],
    };
    [
        on("mcp.notice.lead", EVENTS[0]),
        on("mcp.notice.shop_request", EVENTS[1]),
        on("mcp.notice.booking", EVENTS[2]),
    ]
}
