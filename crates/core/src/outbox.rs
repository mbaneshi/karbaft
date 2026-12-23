//! Transactional outbox. `enqueue` writes a row inside the caller's
//! transaction, so a message exists if and only if the business change it
//! announces committed. `run_due` delivers due rows with backoff.
//!
//! Delivery bookkeeping (attempt, sent, failed) touches only the outbox row
//! and is not event-logged (ruling S1-R2); the enqueue is, by the caller.
//!
//! A message that fails for good stays `failed`, listed by [`failures`]
//! and put back in the queue by the audited `outbox.retry` (K7, H0-9).
//!
//! Delivery is at-least-once: a send that the provider accepted but whose
//! answer was lost (timeout), or whose `sent` update didn't land, is retried.

use crate::capability::{Capabilities, CapabilityError};
use crate::clock::{Clock, to_db};
use crate::command::{Autonomy, Command, CommandError, FieldErrors};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{SqliteConnection, SqlitePool};
use std::sync::Arc;

/// Channels the outbox can deliver, and the capability each one needs.
const CHANNELS: &[(&str, &str)] = &[("bale", "messenger"), ("sms", "sms")];

/// Wait after failed attempt n (1-based); after `MAX_ATTEMPTS` the row fails.
const BACKOFF_SECS: [i64; 5] = [30, 120, 600, 3600, 21600];
const MAX_ATTEMPTS: i64 = 6;
const LAST_ERROR_CHARS: usize = 300;
/// After the provider rejects our credentials, the next try (a fixed token
/// takes a config change and a restart, so there is no hurry).
const AUTH_WAIT_SECS: i64 = 600;
/// While a row is being sent, it is not due for others (a second worker, a
/// test calling `run_due`). Longer than any provider timeout.
const LEASE_SECS: i64 = 120;

/// Queues `body` for `recipient` on `channel` ("bale" or "sms"). Runs on the caller's
/// transaction; nothing is written if it rolls back.
pub async fn enqueue(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    channel: &str,
    recipient: &str,
    body: &str,
) -> anyhow::Result<String> {
    let id = ctx.ids.new_id();
    insert(tx, ctx, &id, channel, recipient, body).await?;
    Ok(id)
}

async fn insert(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    id: &str,
    channel: &str,
    recipient: &str,
    body: &str,
) -> anyhow::Result<()> {
    if !CHANNELS.iter().any(|(c, _)| *c == channel) {
        anyhow::bail!("unknown outbox channel {channel:?}");
    }
    let now = to_db(ctx.clock.now());
    sqlx::query(
        "INSERT INTO outbox (id, channel, recipient, body, status, attempts, next_at, created_at)
         VALUES (?, ?, ?, ?, 'pending', 0, ?, ?)",
    )
    .bind(id)
    .bind(channel)
    .bind(recipient)
    .bind(body)
    .bind(&now)
    .bind(&now)
    .execute(&mut *tx)
    .await?;
    Ok(())
}

/// What a module says about a queued message right before it is sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Delivery {
    /// Send it now.
    Send,
    /// Not before this time. No attempt is counted.
    Later(DateTime<Utc>),
    /// Never. A deliberate stop, not a failure: the row is listed with this
    /// reason (no personal data), its text is emptied, and it counts toward
    /// no failure and cannot be sent again.
    Drop(String),
}

/// A module's last look at the messages it queued with [`enqueue_checked`],
/// asked before every delivery attempt, retries included. Only the module
/// that queued a message is asked about it. While the check fails with an
/// error, or is missing, the message is not sent: it stays pending, marked
/// [`CHECK_FAILED`].
#[async_trait]
pub trait DeliveryCheck: Send + Sync {
    async fn check(&self, id: &str, now: DateTime<Utc>) -> anyhow::Result<Delivery>;
}

/// The checks by the module that declared them.
pub type DeliveryChecks = Vec<(String, Arc<dyn DeliveryCheck>)>;

/// `last_error` of a message its module's check could not answer for.
pub const CHECK_FAILED: &str = "delivery check failed";

/// What `last_error` of a stopped row begins with. A stopped row has the
/// status `failed`; this is what tells the two apart.
pub const STOPPED: &str = "stopped: ";

/// The answer of the module named in `id`; a message no module asked to
/// check goes.
async fn ask(checks: &DeliveryChecks, id: &str, now: DateTime<Utc>) -> anyhow::Result<Delivery> {
    let Some((module, _)) = id.split_once(':') else {
        return Ok(Delivery::Send);
    };
    match checks.iter().find(|(name, _)| name == module) {
        Some((_, check)) => check.check(id, now).await,
        None => anyhow::bail!("no delivery check for module {module}"),
    }
}

/// [`enqueue`], for a module with a [`DeliveryCheck`]: `module` is its id, and
/// its check is asked before the message is sent.
pub async fn enqueue_checked(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    module: &str,
    channel: &str,
    recipient: &str,
    body: &str,
) -> anyhow::Result<String> {
    let id = format!("{module}:{}", ctx.ids.new_id());
    insert(tx, ctx, &id, channel, recipient, body).await?;
    Ok(id)
}

/// Attempts up to `limit` due rows whose channel has a configured
/// capability; returns how many were sent. Rows for a channel without a
/// provider stay pending, untouched.
pub async fn run_due(
    pool: &SqlitePool,
    caps: &Capabilities,
    clock: &dyn Clock,
    limit: u32,
) -> anyhow::Result<usize> {
    run_due_checked(pool, caps, clock, limit, &Vec::new()).await
}

/// [`run_due`], asking `checks` about each message before it is sent.
pub async fn run_due_checked(
    pool: &SqlitePool,
    caps: &Capabilities,
    clock: &dyn Clock,
    limit: u32,
    checks: &DeliveryChecks,
) -> anyhow::Result<usize> {
    let channels: Vec<&str> = CHANNELS
        .iter()
        .filter(|(_, cap)| caps.has(cap))
        .map(|(c, _)| *c)
        .collect();
    if channels.is_empty() || limit == 0 {
        return Ok(0);
    }
    let mut sent = 0;
    for channel in channels {
        let due_at = to_db(clock.now());
        let rows: Vec<(String, String, String, i64, String)> = sqlx::query_as(
            "SELECT id, recipient, body, attempts, next_at FROM outbox
             WHERE status = 'pending' AND channel = ? AND next_at <= ?
             ORDER BY next_at, id LIMIT ?",
        )
        .bind(channel)
        .bind(&due_at)
        .bind(i64::from(limit))
        .fetch_all(pool)
        .await?;

        for (id, recipient, body, attempts, next_at) in rows {
            // Claim the row with a lease from *this* moment (a batch can run
            // for minutes); someone else got it first if nothing changed.
            let lease = to_db(clock.now() + Duration::seconds(LEASE_SECS));
            let claimed = sqlx::query(
                "UPDATE outbox SET next_at = ?
                 WHERE id = ? AND status = 'pending' AND next_at = ?",
            )
            .bind(&lease)
            .bind(&id)
            .bind(&next_at)
            .execute(pool)
            .await?
            .rows_affected();
            if claimed != 1 {
                continue;
            }

            match ask(checks, &id, clock.now()).await {
                Ok(Delivery::Send) => {}
                Ok(Delivery::Later(at)) => {
                    sqlx::query(
                        "UPDATE outbox SET next_at = ?, last_error = NULL
                         WHERE id = ? AND next_at = ?",
                    )
                    .bind(to_db(at))
                    .bind(&id)
                    .bind(&lease)
                    .execute(pool)
                    .await?;
                    continue;
                }
                Ok(Delivery::Drop(reason)) => {
                    sqlx::query(
                        "UPDATE outbox SET status = 'failed', last_error = ?, body = ''
                         WHERE id = ? AND next_at = ?",
                    )
                    .bind(truncate(&format!("{STOPPED}{reason}")))
                    .bind(&id)
                    .bind(&lease)
                    .execute(pool)
                    .await?;
                    continue;
                }
                // Asked again when the lease ends.
                Err(e) => {
                    tracing::warn!(outbox = %id, error = %e, "delivery check failed");
                    sqlx::query("UPDATE outbox SET last_error = ? WHERE id = ? AND next_at = ?")
                        .bind(CHECK_FAILED)
                        .bind(&id)
                        .bind(&lease)
                        .execute(pool)
                        .await?;
                    continue;
                }
            }

            let attempt = attempts + 1;
            let result = match channel {
                "bale" => caps.messenger().send(&recipient, &body).await,
                "sms" => caps.sms().send(&recipient, &body).await,
                other => unreachable!("channel {other} is listed but not dispatched"),
            };
            // Results are recorded at the time the attempt finished, and only
            // while this run still holds the lease.
            let done = clock.now();
            let (outcome, stop) = match &result {
                Ok(_) => (Outcome::Sent, false),
                Err(CapabilityError::InvalidRecipient | CapabilityError::Other(_)) => {
                    (Outcome::Failed, false)
                }
                // A bad or revoked token is the site's fault, not this
                // message's: stop the run, charge no attempt, and keep every
                // row pending until the token is fixed.
                Err(CapabilityError::Auth) => (Outcome::Hold, true),
                // The provider is down or out of quota: one wait per run,
                // not one per row. The rest stay due for the next run.
                Err(CapabilityError::Unavailable(_) | CapabilityError::Quota) => {
                    if attempt >= MAX_ATTEMPTS {
                        (Outcome::Failed, true)
                    } else {
                        (Outcome::Retry, true)
                    }
                }
            };
            // A provider's own words never read as a stop.
            let error = result
                .as_ref()
                .err()
                .map(|e| truncate(e.to_string().trim_start_matches(STOPPED)));
            let q = match outcome {
                Outcome::Sent => sqlx::query(
                    "UPDATE outbox SET status = 'sent', attempts = ?, sent_at = ?,
                     last_error = NULL WHERE id = ? AND next_at = ?",
                )
                .bind(attempt)
                .bind(to_db(done)),
                Outcome::Failed => sqlx::query(
                    "UPDATE outbox SET status = 'failed', attempts = ?, last_error = ?
                     WHERE id = ? AND next_at = ?",
                )
                .bind(attempt)
                .bind(error),
                Outcome::Retry => {
                    let wait = BACKOFF_SECS[(attempt as usize - 1).min(BACKOFF_SECS.len() - 1)];
                    sqlx::query(
                        "UPDATE outbox SET attempts = ?, last_error = ?, next_at = ?
                         WHERE id = ? AND next_at = ?",
                    )
                    .bind(attempt)
                    .bind(error)
                    .bind(to_db(done + Duration::seconds(wait)))
                }
                Outcome::Hold => sqlx::query(
                    "UPDATE outbox SET last_error = ?, next_at = ?
                     WHERE id = ? AND next_at = ?",
                )
                .bind(error)
                .bind(to_db(done + Duration::seconds(AUTH_WAIT_SECS))),
            };
            q.bind(&id).bind(&lease).execute(pool).await?;
            if matches!(outcome, Outcome::Sent) {
                sent += 1;
            }
            if stop {
                break;
            }
        }
    }
    Ok(sent)
}

enum Outcome {
    Sent,
    Failed,
    Retry,
    /// Not tried on its merits (credentials rejected): no attempt counted.
    Hold,
}

fn truncate(s: &str) -> String {
    s.chars().take(LAST_ERROR_CHARS).collect()
}

// ------------------------------------------------------------------ K7

/// A failed message keeps its text this long after it was queued, so the
/// owner can retry it (H0-9); the retention sweep empties it afterwards.
pub const RETRY_DAYS: i64 = 7;

/// One message that reached a terminal failure, or was stopped, as shown to
/// the owner.
/// Never the message text (it can name a lead, K6): only metadata, the
/// recipient masked and the error with phone numbers, emails and cards
/// replaced.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Failure {
    pub id: String,
    pub channel: String,
    /// The last three characters only, e.g. `…777`.
    pub recipient: String,
    pub created_at: String,
    /// When the last attempt ended (the row's lease time).
    pub failed_at: String,
    pub attempts: i64,
    pub error: Option<String>,
    /// False once the text is gone: nothing is left to send.
    pub retryable: bool,
    /// Stopped on purpose by a delivery check: `error` is the reason.
    pub stopped: bool,
}

fn mask(recipient: &str) -> String {
    let tail: String = {
        let chars: Vec<char> = recipient.chars().collect();
        chars[chars.len().saturating_sub(3)..].iter().collect()
    };
    if recipient.chars().count() <= 3 {
        "…".to_owned()
    } else {
        format!("…{tail}")
    }
}

/// `error` with the recipient and any phone number, email or card number
/// replaced by a placeholder.
fn redact_error(error: &str, recipient: &str) -> String {
    let e = if recipient.is_empty() {
        error.to_owned()
    } else {
        error.replace(recipient, "[RECIPIENT]")
    };
    crate::capability::Redactor::default().redact(&e)
}

/// id, channel, recipient, created_at, failed_at, attempts, error, has body.
type FailureRow = (
    String,
    String,
    String,
    String,
    String,
    i64,
    Option<String>,
    bool,
);

/// Failed messages, newest failure first, then stopped ones, at most `limit`.
pub async fn failures(pool: &SqlitePool, limit: i64) -> anyhow::Result<Vec<Failure>> {
    let rows: Vec<FailureRow> = sqlx::query_as(
        "SELECT id, channel, recipient, created_at, next_at, attempts, last_error,
                    body != ''
             FROM outbox WHERE status = 'failed'
             ORDER BY instr(COALESCE(last_error, ''), ?) = 1, next_at DESC, id DESC LIMIT ?",
    )
    .bind(STOPPED)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(id, channel, recipient, created_at, failed_at, attempts, error, retryable)| {
                let stopped = error.as_deref().is_some_and(|e| e.starts_with(STOPPED));
                Failure {
                    id,
                    channel,
                    error: error.map(|e| redact_error(e.trim_start_matches(STOPPED), &recipient)),
                    recipient: mask(&recipient),
                    created_at,
                    failed_at,
                    attempts,
                    retryable,
                    stopped,
                }
            },
        )
        .collect())
}

/// How many messages are failed (waiting for a retry or for nothing); a
/// stopped one is not.
pub async fn failed_count(pool: &SqlitePool) -> anyhow::Result<i64> {
    Ok(sqlx::query_scalar(
        "SELECT COUNT(*) FROM outbox
         WHERE status = 'failed' AND instr(COALESCE(last_error, ''), ?) != 1",
    )
    .bind(STOPPED)
    .fetch_one(pool)
    .await?)
}

/// `outbox.retry`: puts one failed message back in the queue (K7). Audited;
/// owner only (`outbox:retry`), never an agent.
pub struct Retry {
    pool: SqlitePool,
}

impl Retry {
    pub fn new(pool: SqlitePool) -> Retry {
        Retry { pool }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RetryInput {
    pub id: String,
}

#[async_trait]
impl Command for Retry {
    const NAME: &'static str = "outbox.retry";
    const DESCRIPTION: &'static str =
        "Queue a failed outgoing message again; it is delivered by the next outbox run.";
    const PERMISSION: &'static str = "outbox:retry";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = RetryInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: RetryInput) -> Result<Value, CommandError> {
        let db = |e: sqlx::Error| CommandError::Other(e.into());
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await.map_err(db)?;
        let row: Option<(String, String, i64, bool, bool)> = sqlx::query_as(
            "SELECT status, channel, attempts, body != '',
                    instr(COALESCE(last_error, ''), ?) = 1
             FROM outbox WHERE id = ?",
        )
        .bind(STOPPED)
        .bind(&input.id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db)?;
        let Some((status, channel, attempts, has_body, stopped)) = row else {
            return Err(CommandError::NotFound(format!(
                "outbox message {}",
                input.id
            )));
        };
        if stopped {
            return Err(CommandError::Invalid(FieldErrors::root(
                "outbox.stopped",
                "the message was stopped on purpose and is not sent".into(),
            )));
        }
        if status != "failed" {
            return Err(CommandError::Invalid(FieldErrors::root(
                "outbox.not_failed",
                format!("the message is {status}, not failed"),
            )));
        }
        if !has_body {
            return Err(CommandError::Invalid(FieldErrors::root(
                "outbox.body_removed",
                "the message text was removed by retention; nothing is left to send".into(),
            )));
        }
        let now = to_db(ctx.clock.now());
        sqlx::query(
            "UPDATE outbox SET status = 'pending', attempts = 0, last_error = NULL, next_at = ?
             WHERE id = ? AND status = 'failed'",
        )
        .bind(&now)
        .bind(&input.id)
        .execute(&mut *tx)
        .await
        .map_err(db)?;
        // The update above holds the write lock, so the chain cannot fork.
        eventlog::append(
            &mut tx,
            ctx,
            Some(Self::NAME),
            NewEvent {
                entity_type: "outbox",
                entity_id: &input.id,
                event: "outbox.retried",
                before: Some(json!({ "status": "failed", "attempts": attempts })),
                after: Some(json!({ "status": "pending", "channel": channel })),
                changed: None,
            },
        )
        .await?;
        tx.commit().await.map_err(db)?;
        Ok(json!({ "id": input.id, "status": "pending" }))
    }
}

/// `outbox.send`: one delivery pass, [`run_due`] over up to `batch` rows per
/// channel. Run by the kernel's `outbox.send` job; the per-message lease and
/// back-off stay in [`run_due`]. Writes only outbox rows, no event (S1-R2).
pub struct SendDue {
    pool: SqlitePool,
    caps: Capabilities,
    batch: u32,
    checks: DeliveryChecks,
}

impl SendDue {
    pub fn new(pool: SqlitePool, caps: Capabilities, batch: u32) -> SendDue {
        SendDue {
            pool,
            caps,
            batch,
            checks: Vec::new(),
        }
    }

    /// The modules' delivery checks.
    pub fn with_checks(mut self, checks: DeliveryChecks) -> SendDue {
        self.checks = checks;
        self
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SendDueInput {}

#[async_trait]
impl Command for SendDue {
    const NAME: &'static str = "outbox.send";
    const DESCRIPTION: &'static str = "Deliver the outgoing messages that are due.";
    const PERMISSION: &'static str = "outbox:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SendDueInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _input: SendDueInput) -> Result<Value, CommandError> {
        let clock = ctx.clock.as_ref();
        let sent = run_due_checked(&self.pool, &self.caps, clock, self.batch, &self.checks).await?;
        Ok(json!({ "sent": sent }))
    }
}

#[cfg(test)]
mod tests {
    use super::{mask, redact_error};

    #[test]
    fn masks_all_but_the_last_three() {
        assert_eq!(mask("5551234777"), "…777");
        assert_eq!(mask("۱۲۳۴۵"), "…۳۴۵");
        assert_eq!(mask("777"), "…");
        assert_eq!(mask(""), "…");
    }

    #[test]
    fn errors_lose_the_recipient_and_phone_numbers() {
        let e = redact_error("chat 5551234777 blocked; call 0912 123 4567", "5551234777");
        assert!(!e.contains("5551234777") && !e.contains("4567"), "{e}");
        assert!(e.contains("[RECIPIENT]") && e.contains("[PHONE_1]"), "{e}");
    }
}
