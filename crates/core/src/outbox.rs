//! Transactional outbox. `enqueue` writes a row inside the caller's
//! transaction, so a message exists if and only if the business change it
//! announces committed. `run_due` delivers due rows with backoff.
//!
//! Delivery bookkeeping (attempt, sent, failed) touches only the outbox row
//! and is not event-logged (ruling S1-R2); the enqueue is, by the caller.
//!
//! Delivery is at-least-once: a send that the provider accepted but whose
//! answer was lost (timeout), or whose `sent` update didn't land, is retried.

use crate::capability::{Capabilities, CapabilityError};
use crate::clock::{Clock, to_db};
use crate::ctx::Ctx;
use chrono::Duration;
use sqlx::{SqliteConnection, SqlitePool};

/// Channels the outbox can deliver, and the capability each one needs.
const CHANNELS: &[(&str, &str)] = &[("bale", "messenger")];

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

/// Queues `body` for `recipient` on `channel` ("bale"). Runs on the caller's
/// transaction; nothing is written if it rolls back.
pub async fn enqueue(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    channel: &str,
    recipient: &str,
    body: &str,
) -> anyhow::Result<String> {
    if !CHANNELS.iter().any(|(c, _)| *c == channel) {
        anyhow::bail!("unknown outbox channel {channel:?}");
    }
    let id = ctx.ids.new_id();
    let now = to_db(ctx.clock.now());
    sqlx::query(
        "INSERT INTO outbox (id, channel, recipient, body, status, attempts, next_at, created_at)
         VALUES (?, ?, ?, ?, 'pending', 0, ?, ?)",
    )
    .bind(&id)
    .bind(channel)
    .bind(recipient)
    .bind(body)
    .bind(&now)
    .bind(&now)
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
