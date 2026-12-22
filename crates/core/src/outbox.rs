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
use chrono::Duration;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{SqliteConnection, SqlitePool};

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
    enqueue_for(tx, ctx, channel, recipient, body, None).await
}

/// [`enqueue`] for an outbound envelope: the row names it, and the row's
/// status is that envelope's delivery state.
pub async fn enqueue_for(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    channel: &str,
    recipient: &str,
    body: &str,
    envelope_id: Option<&str>,
) -> anyhow::Result<String> {
    if !CHANNELS.iter().any(|(c, _)| *c == channel) {
        anyhow::bail!("unknown outbox channel {channel:?}");
    }
    let id = ctx.ids.new_id();
    let now = to_db(ctx.clock.now());
    sqlx::query(
        "INSERT INTO outbox (id, channel, recipient, body, status, attempts, next_at, created_at,
                             envelope_id)
         VALUES (?, ?, ?, ?, 'pending', 0, ?, ?, ?)",
    )
    .bind(&id)
    .bind(channel)
    .bind(recipient)
    .bind(body)
    .bind(&now)
    .bind(&now)
    .bind(envelope_id)
    .execute(&mut *tx)
    .await?;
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
            let error = result.as_ref().err().map(|e| truncate(&e.to_string()));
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

/// One message that reached a terminal failure, as shown to the owner.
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
    /// False once retention removed the text: nothing is left to send.
    pub retryable: bool,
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

/// Failed messages, newest failure first, at most `limit`.
pub async fn failures(pool: &SqlitePool, limit: i64) -> anyhow::Result<Vec<Failure>> {
    let rows: Vec<FailureRow> = sqlx::query_as(
        "SELECT id, channel, recipient, created_at, next_at, attempts, last_error,
                    body != ''
             FROM outbox WHERE status = 'failed' ORDER BY next_at DESC, id DESC LIMIT ?",
    )
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(id, channel, recipient, created_at, failed_at, attempts, error, retryable)| Failure {
                id,
                channel,
                error: error.map(|e| redact_error(&e, &recipient)),
                recipient: mask(&recipient),
                created_at,
                failed_at,
                attempts,
                retryable,
            },
        )
        .collect())
}

/// How many messages are failed (waiting for a retry or for nothing).
pub async fn failed_count(pool: &SqlitePool) -> anyhow::Result<i64> {
    Ok(
        sqlx::query_scalar("SELECT COUNT(*) FROM outbox WHERE status = 'failed'")
            .fetch_one(pool)
            .await?,
    )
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
        let row: Option<(String, String, i64, bool)> =
            sqlx::query_as("SELECT status, channel, attempts, body != '' FROM outbox WHERE id = ?")
                .bind(&input.id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(db)?;
        let Some((status, channel, attempts, has_body)) = row else {
            return Err(CommandError::NotFound(format!(
                "outbox message {}",
                input.id
            )));
        };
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
}

impl SendDue {
    pub fn new(pool: SqlitePool, caps: Capabilities, batch: u32) -> SendDue {
        SendDue { pool, caps, batch }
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
        let sent = run_due(&self.pool, &self.caps, ctx.clock.as_ref(), self.batch).await?;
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
