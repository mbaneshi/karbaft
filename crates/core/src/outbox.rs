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
//! "Sent" means a provider took the message. Whether it reached the phone is
//! the row's `delivery`, which [`AskDue`] asks the provider about for two days
//! and only [`record_reports`] moves on. A message that did not arrive is never
//! sent again by itself.
//!
//! A send without an answer may have arrived: it is not repeated by itself, and
//! its channel pauses. One whose `sent` update didn't land goes out again.

use crate::asked::Asked;
use crate::capability::{Accepted, Capabilities, CapabilityError, Delivery, Report, SmsProvider};
use crate::clock::{Clock, to_db};
use crate::command::{Autonomy, Command, CommandError, FieldErrors};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::module_db::Read;
use crate::policy::{Decision, Policy, RolePolicy};
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{SqliteConnection, SqliteExecutor, SqlitePool};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

/// Channels the outbox can deliver, and the capability each one needs.
const CHANNELS: &[(&str, &str)] = &[("bale", "messenger"), ("sms", "sms")];

/// Wait after failed attempt n (1-based); after `MAX_ATTEMPTS` the row fails.
const BACKOFF_SECS: [i64; 5] = [30, 120, 600, 3600, 21600];
const MAX_ATTEMPTS: i64 = 6;
/// A channel's pause after its nth send in a row without an answer; the last repeats.
const PAUSE_MINUTES: [i64; 6] = [1, 2, 4, 8, 16, 30];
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

/// Takes back messages that wait or failed: a waiting one is removed and a
/// failed one loses its text, so nobody can send it again. A sent one stays.
/// A waiting one that may be in a sender's hands right now (its next turn is
/// within the lease) stays too, or it would leave with no trace; a retry that
/// waits that briefly looks the same and is taken by a later call. One whose
/// sender was killed between sending and noting may have gone already.
/// Returns how many were changed. Which ids are out of date is the caller's
/// to say. The caller's `tx` holds the write lock already.
///
/// It does **not** ask whose an id is: a caller that names another's message
/// takes that one back. The list of its callers is the only guard
/// (`tests/outbox_withdraw.rs`).
pub async fn withdraw(tx: &mut SqliteConnection, ctx: &Ctx, ids: &[String]) -> anyhow::Result<u64> {
    let ids = serde_json::to_string(ids)?;
    let now = ctx.clock.now();
    let removed = sqlx::query(
        "DELETE FROM outbox
         WHERE status = 'pending' AND id IN (SELECT value FROM json_each(?1))
           AND (next_at <= ?2 OR next_at > ?3)",
    )
    .bind(&ids)
    .bind(to_db(now))
    .bind(to_db(now + Duration::seconds(LEASE_SECS)))
    .execute(&mut *tx)
    .await?;
    let blanked = sqlx::query(
        "UPDATE outbox SET body = ''
         WHERE status = 'failed' AND body != '' AND id IN (SELECT value FROM json_each(?))",
    )
    .bind(&ids)
    .execute(&mut *tx)
    .await?;
    Ok(removed.rows_affected() + blanked.rows_affected())
}

/// Per channel: sends in a row without an answer, and until when nothing more goes
/// out. In memory, so "send again" cannot shorten it; a restart costs one message.
#[derive(Default)]
struct Pauses(Mutex<HashMap<&'static str, (usize, DateTime<Utc>)>>);

impl Pauses {
    fn holds(&self, channel: &str, now: DateTime<Utc>) -> bool {
        let map = self.0.lock().expect("outbox pauses");
        // More than the longest pause left: the clock went back, as in `jobs`.
        let longest = now + Duration::minutes(PAUSE_MINUTES[PAUSE_MINUTES.len() - 1]);
        map.get(channel)
            .is_some_and(|(_, until)| now < *until && *until <= longest)
    }

    /// Any clear answer ends it, a refusal too; no connection leaves the count.
    fn note<T>(&self, channel: &'static str, r: &Result<T, CapabilityError>, now: DateTime<Utc>) {
        let mut map = self.0.lock().expect("outbox pauses");
        match r {
            Err(CapabilityError::Unknown(_)) => {
                let (n, until) = map.entry(channel).or_insert((0, now));
                *until = now + Duration::minutes(PAUSE_MINUTES[(*n).min(PAUSE_MINUTES.len() - 1)]);
                *n += 1;
            }
            Err(CapabilityError::Unavailable(_)) => {}
            _ => drop(map.remove(channel)),
        }
    }
}

/// Attempts up to `limit` due rows whose channel has a configured
/// capability; returns how many were sent. Rows for a channel without a
/// provider stay pending, untouched. Knows of no pause: the job does.
pub async fn run_due(
    pool: &SqlitePool,
    caps: &Capabilities,
    clock: &dyn Clock,
    limit: u32,
) -> anyhow::Result<usize> {
    pass(&SendDue::new(pool.clone(), caps.clone(), limit), clock).await
}

async fn pass(job: &SendDue, clock: &dyn Clock) -> anyhow::Result<usize> {
    let (pool, caps, limit, pauses) = (&job.pool, &job.caps, job.batch, &job.pauses);
    let channels: Vec<&'static str> = CHANNELS
        .iter()
        .filter(|(c, cap)| caps.has(cap) && !pauses.holds(c, clock.now()))
        .map(|(c, _)| *c)
        .collect();
    if channels.is_empty() || limit == 0 {
        return Ok(0);
    }
    let mut sent = 0;
    // Once for the whole pass: a slow channel must not make another's due.
    let due_at = to_db(clock.now());
    for channel in channels {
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
            // The lease runs from here, whatever the send then takes.
            let claimed_at = tokio::time::Instant::now();

            let attempt = attempts + 1;
            let result = match channel {
                "bale" => (caps.messenger().send(&recipient, &body).await).map(|id| Accepted {
                    provider: "bale".to_owned(),
                    id,
                    tracked: false,
                }),
                "sms" => caps.sms().submit(&recipient, &body).await,
                other => unreachable!("channel {other} is listed but not dispatched"),
            };
            // Results are recorded at the time the attempt finished, and only
            // while this run still holds the lease.
            let done = clock.now();
            pauses.note(channel, &result, done);
            let (outcome, stop) = match &result {
                Ok(taken) => (Outcome::Sent(taken), false),
                Err(CapabilityError::InvalidRecipient | CapabilityError::Other(_)) => {
                    (Outcome::Failed, false)
                }
                // A bad or revoked token is the site's fault, not this
                // message's: stop the run, charge no attempt, and keep every
                // row pending until the token is fixed.
                Err(CapabilityError::Auth) => (Outcome::Hold, true),
                // No answer: it may have arrived. Final, not sent again on its
                // own (a person may), and the run stops so that a provider
                // that hangs does not take the whole queue with it.
                Err(CapabilityError::Unknown(_)) => (Outcome::MayHaveArrived, true),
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
            // A provider may quote what it was given: the text is taken out
            // before the error is kept, the rest is redacted when read.
            let error =
                (result.as_ref().err()).map(|e| truncate(&without_text(&e.to_string(), &body)));
            let was_sent = matches!(outcome, Outcome::Sent(_));
            // The provider has the message by now: recording that must not
            // give up on one failed write (a locked database under a burst, a
            // backup), or the row stays pending and goes out again once the
            // lease has passed.
            record(
                pool, claimed_at, &outcome, attempt, done, &error, &id, &lease,
            )
            .await?;
            if was_sent {
                sent += 1;
            }
            if stop {
                break;
            }
        }
    }
    Ok(sent)
}

/// A result is tried again until this long before the row's lease ends: from
/// the moment of the claim (`LEASE_SECS` after it another run may take the
/// same message), whatever the send itself took.
const RECORD_MARGIN_SECS: u64 = 20;

fn retry_until(claimed_at: tokio::time::Instant) -> tokio::time::Instant {
    claimed_at + std::time::Duration::from_secs(LEASE_SECS as u64 - RECORD_MARGIN_SECS)
}

/// Writes what the attempt came to, while this run still holds the lease
/// (`next_at = lease`), trying again with growing pauses until
/// [`retry_until`] when the write fails (once at least, even when that time
/// has passed); logs loudly if it never goes in.
#[allow(clippy::too_many_arguments)]
async fn record(
    pool: &SqlitePool,
    claimed_at: tokio::time::Instant,
    outcome: &Outcome<'_>,
    attempt: i64,
    done: DateTime<Utc>,
    error: &Option<String>,
    id: &str,
    lease: &str,
) -> anyhow::Result<()> {
    let give_up = retry_until(claimed_at);
    let mut pause = std::time::Duration::from_millis(100);
    loop {
        match record_once(pool, outcome, attempt, done, error, id, lease).await {
            Ok(()) => return Ok(()),
            Err(e) if tokio::time::Instant::now() + pause < give_up => {
                tracing::warn!(outbox = %id, error = %e, "recording an attempt failed; trying again");
                tokio::time::sleep(pause).await;
                pause = (pause * 2).min(std::time::Duration::from_secs(5));
            }
            Err(e) => {
                tracing::error!(
                    outbox = %id,
                    error = %e,
                    "an attempt could not be recorded before its lease ended: a message the provider took may go out again"
                );
                return Err(e.into());
            }
        }
    }
}

async fn record_once(
    pool: &SqlitePool,
    outcome: &Outcome<'_>,
    attempt: i64,
    done: DateTime<Utc>,
    error: &Option<String>,
    id: &str,
    lease: &str,
) -> Result<(), sqlx::Error> {
    let q = match outcome {
        Outcome::Sent(taken) => sqlx::query(
            "UPDATE outbox SET status = 'sent', attempts = ?, sent_at = ?,
             last_error = NULL, provider = ?, provider_id = ?, delivery = ?
             WHERE id = ? AND next_at = ?",
        )
        .bind(attempt)
        .bind(to_db(done))
        .bind(&taken.provider)
        .bind(&taken.id)
        .bind(taken.tracked.then_some(Delivery::Awaiting.as_str())),
        Outcome::Failed => sqlx::query(
            "UPDATE outbox SET status = 'failed', attempts = ?, last_error = ?
             WHERE id = ? AND next_at = ?",
        )
        .bind(attempt)
        .bind(error),
        // Failed for the counts and the manual retry, with its delivery
        // unknown, so nothing reads it as "did not arrive".
        Outcome::MayHaveArrived => sqlx::query(
            "UPDATE outbox SET status = 'failed', attempts = ?, last_error = ?, delivery = 'unknown'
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
    q.bind(id).bind(lease).execute(pool).await?;
    Ok(())
}

enum Outcome<'a> {
    Sent(&'a Accepted),
    Failed,
    /// No answer from the provider: final, delivery unknown.
    MayHaveArrived,
    Retry,
    /// Not tried on its merits (credentials rejected): no attempt counted.
    Hold,
}

fn truncate(s: &str) -> String {
    s.chars().take(LAST_ERROR_CHARS).collect()
}

// ------------------------------------------------------------- delivery

/// How long a provider is asked about a message; Kavenegar forgets it then.
const ASK_HOURS: i64 = 48;
/// The first question comes this long after the message was taken.
const ASK_AFTER_SECS: i64 = 60;
/// Between two questions: in the message's first hour, and after it.
const ASK_EVERY_MINUTES: (i64, i64) = (5, 60);

/// Asks each provider that can tell about the messages it took and has not
/// settled, one call per provider; past [`ASK_HOURS`] a message still open is
/// `unknown`. Returns (asked, settled). A provider that does not answer is
/// asked again at the next turn, not at the next run; messages of one turn
/// come in a new order each time, so one that a provider stops at does not
/// keep the same ones behind it.
pub async fn ask_due(
    pool: &SqlitePool,
    caps: &Capabilities,
    clock: &dyn Clock,
) -> anyhow::Result<(usize, u64)> {
    let now = clock.now();
    let ago = |d: Duration| to_db(now - d);
    let (mut asked, mut settled) = (0, 0);
    settled += sqlx::query(
        "UPDATE outbox SET delivery = 'unknown' WHERE delivery = 'awaiting' AND sent_at <= ?",
    )
    .bind(ago(Duration::hours(ASK_HOURS)))
    .execute(pool)
    .await?
    .rows_affected();
    let sms = caps.sms();
    let mut kinds: BTreeMap<&str, Vec<&Arc<dyn SmsProvider>>> = BTreeMap::new();
    for p in sms.reporting() {
        kinds.entry(p.id()).or_default().push(p);
    }
    for (kind, providers) in kinds {
        let batch = providers.iter().map(|p| p.report_batch()).min();
        let ids: Vec<String> = sqlx::query_scalar(
            "SELECT provider_id FROM outbox
             WHERE delivery = 'awaiting' AND provider = ?1 AND sent_at <= ?2
               AND (delivery_asked_at IS NULL OR delivery_asked_at <= ?3
                    OR (sent_at > ?4 AND delivery_asked_at <= ?5))
             ORDER BY delivery_asked_at, random() LIMIT ?6",
        )
        .bind(kind)
        .bind(ago(Duration::seconds(ASK_AFTER_SECS)))
        .bind(ago(Duration::minutes(ASK_EVERY_MINUTES.1)))
        .bind(ago(Duration::hours(1)))
        .bind(ago(Duration::minutes(ASK_EVERY_MINUTES.0)))
        .bind(batch.unwrap_or(0) as i64)
        .fetch_all(pool)
        .await?;
        if ids.is_empty() {
            continue;
        }
        asked += ids.len();
        let reports = ask_kind(&providers, &ids).await;
        let mut tx = crate::db::begin_write_in(pool).await?;
        sqlx::query(
            "UPDATE outbox SET delivery_asked_at = ?1 WHERE delivery = 'awaiting' AND provider = ?2
               AND provider_id IN (SELECT value FROM json_each(?3))",
        )
        .bind(to_db(clock.now()))
        .bind(kind)
        .bind(serde_json::to_string(&ids)?)
        .execute(&mut *tx)
        .await?;
        settled += record_reports(&mut tx, kind, &reports).await?;
        tx.commit().await?;
    }
    Ok((asked, settled))
}

/// What the providers of one kind say about these messages. A row names the
/// kind that took it, not which of two phones: each is asked about what those
/// before it do not know, and `Unknown` stands only when all of them say it.
async fn ask_kind(providers: &[&Arc<dyn SmsProvider>], ids: &[String]) -> Vec<Report> {
    let mut open = ids.to_vec();
    let mut said = Vec::new();
    let mut unknown: Option<HashMap<String, Report>> = None;
    for p in providers {
        if open.is_empty() {
            break;
        }
        let reports = p.reports(&open).await.unwrap_or_else(|e| {
            tracing::warn!(provider = p.id(), error = %e, "no answer about sent messages");
            Vec::new()
        });
        let (not_known, known): (Vec<_>, Vec<_>) =
            (reports.into_iter()).partition(|r| r.state == Delivery::Unknown);
        open.retain(|id| known.iter().all(|r| r.id != *id));
        said.extend(known);
        let not_known = not_known.into_iter().map(|r| (r.id.clone(), r));
        unknown = Some(match unknown {
            None => not_known.collect(),
            Some(before) => not_known
                .filter(|(id, _)| before.contains_key(id))
                .collect(),
        });
    }
    let mut unknown = unknown.unwrap_or_default();
    said.extend(open.iter().filter_map(|id| unknown.remove(id)));
    said
}

/// Writes what `provider` said about messages it took: the one place that
/// moves `delivery` on, never back (`delivered` stays). Returns how many it
/// settled. A row this site did not send through `provider`, or does not
/// track, is not touched.
pub async fn record_reports(
    tx: &mut SqliteConnection,
    provider: &str,
    reports: &[Report],
) -> anyhow::Result<u64> {
    let mut settled = 0;
    for r in reports {
        let below: Vec<&str> = [Delivery::Awaiting, Delivery::Unknown, Delivery::Undelivered]
            .into_iter()
            .filter(|d| *d < r.state || *d == Delivery::Awaiting)
            .map(Delivery::as_str)
            .collect();
        let n = sqlx::query(
            "UPDATE outbox SET delivery = ?1, provider_code = ?2
             WHERE provider = ?3 AND provider_id = ?4 AND status = 'sent'
               AND delivery IN (SELECT value FROM json_each(?5))",
        )
        .bind(r.state.as_str())
        .bind(&r.code)
        .bind(provider)
        .bind(&r.id)
        .bind(serde_json::to_string(&below)?)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if r.state != Delivery::Awaiting {
            settled += n;
        }
    }
    Ok(settled)
}

/// Where a queued message stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Queued,
    /// Given up on: no provider took it.
    Failed,
    /// A provider took it; whether it arrived is not known (yet).
    Sent,
    Delivered,
    Undelivered,
    /// The provider could not say.
    Unknown,
}

/// A queued message as the record that queued it may show it: no text, no
/// recipient.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Progress {
    pub stage: Stage,
    /// Why it did not arrive, as `provider:code`.
    pub why: Option<String>,
}

fn why(provider: Option<&str>, code: Option<&str>) -> Option<String> {
    Some(format!("{}:{}", provider?, code?))
}

/// Where the messages with these ids stand; an id that is gone is left out.
pub async fn progress(
    conn: &mut SqliteConnection,
    ids: &[String],
) -> anyhow::Result<HashMap<String, Progress>> {
    type Row = (
        String,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
    );
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT id, status, delivery, provider, provider_code FROM outbox
         WHERE id IN (SELECT value FROM json_each(?))",
    )
    .bind(serde_json::to_string(ids)?)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, status, delivery, provider, code)| {
            let stage = match (status.as_str(), delivery.as_deref()) {
                ("pending", _) => Stage::Queued,
                ("failed", Some("unknown")) => Stage::Unknown,
                ("failed", _) => Stage::Failed,
                (_, Some("delivered")) => Stage::Delivered,
                (_, Some("undelivered")) => Stage::Undelivered,
                (_, Some("unknown")) => Stage::Unknown,
                _ => Stage::Sent,
            };
            let why = (stage == Stage::Undelivered)
                .then(|| why(provider.as_deref(), code.as_deref()))
                .flatten();
            (id, Progress { stage, why })
        })
        .collect())
}

/// `outbox.delivery`: one pass of [`ask_due`]. Run by the kernel's job of the
/// same name. Writes only outbox rows, no event (S1-R2).
pub struct AskDue {
    pool: SqlitePool,
    caps: Capabilities,
}

impl AskDue {
    pub fn new(pool: SqlitePool, caps: Capabilities) -> AskDue {
        AskDue { pool, caps }
    }
}

#[async_trait]
impl Command for AskDue {
    const NAME: &'static str = "outbox.delivery";
    const DESCRIPTION: &'static str =
        "Ask the SMS providers whether the messages they took arrived.";
    const PERMISSION: &'static str = "outbox:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SendDueInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _input: SendDueInput) -> Result<Value, CommandError> {
        let (asked, settled) = ask_due(&self.pool, &self.caps, ctx.clock.as_ref()).await?;
        Ok(json!({ "asked": asked, "settled": settled }))
    }
}

// ------------------------------------------------------------------ K7

/// A failed message keeps its text this long after it was queued, so the
/// owner can retry it (H0-9); the retention sweep empties it afterwards.
pub const RETRY_DAYS: i64 = 7;

/// Rows [`forget_recipients`] empties in one write.
const FORGET_PAGE: i64 = 200;

/// Empties the recipient of finished messages older than [`RETRY_DAYS`]:
/// sent ones counted from when they were sent, failed ones from when they
/// were queued. Their text is already gone by then (the sweep empties a
/// sent one's at once, a failed one's at the same age). The stored error is redacted in the same
/// write, since redacting it when read needs the recipient. A page of rows
/// per write, so the lock is short however many rows wait.
pub(crate) async fn forget_recipients(
    pool: &SqlitePool,
    now: DateTime<Utc>,
) -> anyhow::Result<u64> {
    let cutoff = to_db(now - Duration::days(RETRY_DAYS));
    let mut done = 0;
    loop {
        let mut tx = crate::db::begin_write_in(pool).await?;
        let rows: Vec<(String, String, Option<String>)> = sqlx::query_as(
            "SELECT id, recipient, last_error FROM outbox
             WHERE recipient != ''
               AND ((status = 'sent' AND COALESCE(sent_at, created_at) < ?1)
                 OR (status = 'failed' AND created_at < ?1))
             LIMIT ?2",
        )
        .bind(&cutoff)
        .bind(FORGET_PAGE)
        .fetch_all(&mut *tx)
        .await?;
        let n = rows.len();
        for (id, recipient, error) in rows {
            sqlx::query("UPDATE outbox SET recipient = '', last_error = ? WHERE id = ?")
                .bind(error.map(|e| redact_error(&e, &recipient)))
                .bind(&id)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        done += n as u64;
        if (n as i64) < FORGET_PAGE {
            return Ok(done);
        }
    }
}

/// How long a message that was sent and did not arrive stays listed.
const UNDELIVERED_DAYS: i64 = 7;

/// One message that reached a terminal failure, or was sent and did not
/// arrive (`undelivered`), as shown to the owner.
/// Never the message text (it can name a lead, K6): only metadata, the
/// recipient masked and the error with phone numbers, emails and cards
/// replaced.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Failure {
    pub id: String,
    pub channel: String,
    /// The last three characters only, e.g. `…777`; `—` once retention
    /// emptied it.
    pub recipient: String,
    pub created_at: String,
    /// When the last attempt ended (the row's lease time), or when the
    /// provider said it did not arrive.
    pub failed_at: String,
    pub attempts: i64,
    pub error: Option<String>,
    /// False once retention removed the text: nothing is left to send.
    /// Always false for `undelivered`: a provider did send it.
    pub retryable: bool,
    /// A provider took it and it did not reach the phone.
    pub undelivered: bool,
    /// The provider gave no answer: it may have arrived.
    pub unknown: bool,
    /// Why, as `provider:code`.
    pub why: Option<String>,
}

fn mask(recipient: &str) -> String {
    // Emptied by retention: nothing is left to show.
    if recipient.is_empty() {
        return "—".to_owned();
    }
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

/// `error` without the message's text. A text of under 8 characters stays:
/// it would be found inside ordinary words.
fn without_text(error: &str, body: &str) -> String {
    match body.chars().count() {
        0..8 => error.to_owned(),
        _ => error.replace(body, "[TEXT]"),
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

#[derive(sqlx::FromRow)]
struct FailureRow {
    id: String,
    channel: String,
    recipient: String,
    created_at: String,
    ended_at: String,
    attempts: i64,
    last_error: Option<String>,
    has_body: bool,
    undelivered: bool,
    unknown: bool,
    provider: Option<String>,
    provider_code: Option<String>,
}

/// Failed messages, and those of the last [`UNDELIVERED_DAYS`] days that did
/// not arrive; newest first, at most `limit`.
pub async fn failures(
    db: impl SqliteExecutor<'_>,
    now: DateTime<Utc>,
    limit: i64,
) -> anyhow::Result<Vec<Failure>> {
    let rows: Vec<FailureRow> = sqlx::query_as(
        "SELECT id, channel, recipient, created_at, attempts, last_error, body != '' AS has_body,
                status = 'sent' AS undelivered, delivery IS 'unknown' AS unknown,
                provider, provider_code,
                CASE status WHEN 'sent' THEN COALESCE(delivery_asked_at, sent_at)
                            ELSE next_at END AS ended_at
         FROM outbox
         WHERE status = 'failed' OR (delivery = 'undelivered' AND sent_at > ?)
         ORDER BY ended_at DESC, id DESC LIMIT ?",
    )
    .bind(to_db(now - Duration::days(UNDELIVERED_DAYS)))
    .bind(limit)
    .fetch_all(db)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| Failure {
            id: r.id,
            channel: r.channel,
            error: r.last_error.map(|e| redact_error(&e, &r.recipient)),
            recipient: mask(&r.recipient),
            created_at: r.created_at,
            failed_at: r.ended_at,
            attempts: r.attempts,
            retryable: r.has_body && !r.undelivered,
            undelivered: r.undelivered,
            unknown: r.unknown,
            why: (r.undelivered)
                .then(|| why(r.provider.as_deref(), r.provider_code.as_deref()))
                .flatten(),
        })
        .collect())
}

/// How many messages of the last [`UNDELIVERED_DAYS`] days did not arrive.
pub async fn undelivered_count(
    db: impl SqliteExecutor<'_>,
    now: DateTime<Utc>,
) -> anyhow::Result<i64> {
    Ok(sqlx::query_scalar(
        "SELECT COUNT(*) FROM outbox WHERE delivery = 'undelivered' AND sent_at > ?",
    )
    .bind(to_db(now - Duration::days(UNDELIVERED_DAYS)))
    .fetch_one(db)
    .await?)
}

/// How many messages are failed (waiting for a retry or for nothing).
pub async fn failed_count(db: impl SqliteExecutor<'_>) -> anyhow::Result<i64> {
    Ok(
        sqlx::query_scalar("SELECT COUNT(*) FROM outbox WHERE status = 'failed'")
            .fetch_one(db)
            .await?,
    )
}

/// Messages still waiting to be sent: how many, and when the oldest was queued.
pub async fn waiting(db: impl SqliteExecutor<'_>) -> sqlx::Result<(i64, Option<String>)> {
    sqlx::query_as("SELECT COUNT(*), MIN(created_at) FROM outbox WHERE status = 'pending'")
        .fetch_one(db)
        .await
}

/// What did not go out, as the owner is shown it.
#[derive(Serialize)]
pub struct NotGoneOut {
    /// [`failures`], newest first.
    pub items: Vec<Failure>,
    pub total: i64,
    pub undelivered: i64,
    pub waiting: i64,
    pub waiting_since: Option<String>,
}

/// The owner's read of what did not go out, of ALL modules (a message does not
/// keep which module queued it): it asks for `outbox:retry`. No message text.
pub async fn not_gone_out(
    asker: &impl Asked,
    read: &mut Read,
    limit: i64,
) -> Result<NotGoneOut, CommandError> {
    let ctx = asker.asked();
    if let Decision::Deny { reason } = RolePolicy.check(&ctx.actor, Retry::PERMISSION) {
        return Err(CommandError::Forbidden { reason });
    }
    let (conn, now) = (read.conn(), ctx.clock.now());
    let items = failures(&mut *conn, now, limit.clamp(1, 200)).await?;
    let total = failed_count(&mut *conn).await?;
    let undelivered = undelivered_count(&mut *conn, now).await?;
    let (waiting, waiting_since) = waiting(&mut *conn).await.map_err(anyhow::Error::from)?;
    Ok(NotGoneOut {
        items,
        total,
        undelivered,
        waiting,
        waiting_since,
    })
}

/// Why the message with this id may not be sent again, as a code; `None`: it may.
/// The host asks each module's read `<module>.ask_again`: this file knows no
/// module.
#[async_trait]
pub trait AskAgain: Send + Sync {
    async fn why_not(&self, id: &str) -> Result<Option<String>, CommandError>;
}

/// `outbox.retry`: puts one failed message back in the queue (K7). Audited;
/// owner only (`outbox:retry`), never an agent.
pub struct Retry {
    pool: SqlitePool,
    ask: Option<Arc<dyn AskAgain>>,
}

impl Retry {
    pub fn new(pool: SqlitePool) -> Retry {
        Retry { pool, ask: None }
    }

    /// Asks before it sends again; an error refuses too.
    pub fn asking(self, ask: Arc<dyn AskAgain>) -> Retry {
        let ask = Some(ask);
        Retry { ask, ..self }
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
        let mut tx = crate::db::begin_write_in(&self.pool).await.map_err(db)?;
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
        // The order matters: this write holds the lock (BEGIN IMMEDIATE), so
        // nobody can write a "no" until it is done, and the read, a snapshot of
        // its own, sees every "no" there is. Asked before the lock, one could
        // come in between.
        let why = match &self.ask {
            Some(ask) => ask.why_not(&input.id).await?,
            None => None,
        };
        if let Some(why) = why {
            return Err(CommandError::Invalid(FieldErrors::root(
                &why,
                "whoever it is for may not be written to".into(),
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
            "UPDATE outbox SET status = 'pending', attempts = 0, last_error = NULL, next_at = ?,
                               delivery = NULL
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

/// `outbox.send`: one delivery pass over up to `batch` rows per channel. Run by
/// the kernel's `outbox.send` job; it alone knows the channels' pauses. Writes
/// only outbox rows, no event (S1-R2).
pub struct SendDue {
    pool: SqlitePool,
    caps: Capabilities,
    batch: u32,
    pauses: Pauses,
}

impl SendDue {
    pub fn new(pool: SqlitePool, caps: Capabilities, batch: u32) -> SendDue {
        SendDue {
            pool,
            caps,
            batch,
            pauses: Pauses::default(),
        }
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
        let sent = pass(self, ctx.clock.as_ref()).await?;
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
        // Emptied by retention.
        assert_eq!(mask(""), "—");
    }

    #[test]
    fn errors_lose_the_recipient_and_phone_numbers() {
        let e = redact_error("chat 5551234777 blocked; call 0912 123 4567", "5551234777");
        assert!(!e.contains("5551234777") && !e.contains("4567"), "{e}");
        assert!(e.contains("[RECIPIENT]") && e.contains("[PHONE_1]"), "{e}");
    }
}

#[cfg(test)]
mod record_deadline {
    use super::*;

    #[test]
    fn the_retry_window_counts_from_the_claim_not_from_the_end_of_the_send() {
        // A provider that took 30 s to answer: 70 s are left of the 100 s, not 100.
        let now = tokio::time::Instant::now();
        let claimed_at = now - std::time::Duration::from_secs(30);
        let left = retry_until(claimed_at) - now;
        assert_eq!(left, std::time::Duration::from_secs(70));
        // A send that outlasted the window: nothing is left, and `record`
        // still makes its one try (the loop tries before it asks).
        let late = now - std::time::Duration::from_secs(110);
        assert!(retry_until(late) < now);
    }
}
