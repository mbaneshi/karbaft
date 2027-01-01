//! Proposals: a request to run a command that waits for a person's decision.
//! A proposal pins a hash of the exact command and input; whoever decides
//! sees that content and nothing else can be run under it. Events carry
//! names, ids and hashes only, never the input or the summary.

use crate::clock::{Clock, to_db};
use crate::command::{Command as _, CommandError, Commands, FieldErrors};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::inbox_item::{Call, InboxItem, InboxSource};
use chrono::Duration;
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::{Row as _, SqliteConnection, SqlitePool};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, Weak};

mod asker;
mod decide;
mod sweep;

pub use decide::{ApproveGuard, EXPIRED, refused};
pub use sweep::{BLANK_AFTER_DAYS, SWEEP_BATCH};

/// The default wait for a decision.
pub const DEFAULT_TTL_HOURS: i64 = 24;
/// The default cap on pending proposals from one origin.
pub const DEFAULT_MAX_PENDING: u32 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provenance {
    Trusted,
    Internal,
    Untrusted,
}

impl Provenance {
    pub fn as_str(self) -> &'static str {
        match self {
            Provenance::Trusted => "trusted",
            Provenance::Internal => "internal",
            Provenance::Untrusted => "untrusted",
        }
    }

    pub fn parse(s: &str) -> anyhow::Result<Provenance> {
        Ok(match s {
            "trusted" => Provenance::Trusted,
            "internal" => Provenance::Internal,
            "untrusted" => Provenance::Untrusted,
            other => anyhow::bail!("unknown provenance {other:?}"),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProposalStatus {
    Pending,
    Approved,
    Rejected,
    Expired,
}

#[derive(Debug, thiserror::Error)]
pub enum ProposalError {
    #[error("too many proposals are waiting for a decision")]
    QueueFull,
}

pub struct NewProposal<'a> {
    /// Who files it: "engine", "assistant", or a module's name.
    pub origin: &'a str,
    /// The proposer's own key for this request.
    pub key: &'a str,
    pub command: &'a str,
    pub input: &'a Value,
    /// What the person reads; stays on the row.
    pub summary: &'a str,
    pub provenance: Provenance,
    /// The cause the approved command runs under; default `proposal:<id>`.
    pub effect_key: Option<&'a str>,
    /// Default `DEFAULT_TTL_HOURS`.
    pub ttl: Option<Duration>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Proposal {
    pub id: String,
    pub origin: String,
    pub key: String,
    pub command: String,
    pub input: Value,
    pub content_hash: String,
    pub summary: String,
    pub provenance: String,
    pub proposed_by: String,
    pub created_at: String,
    pub expires_at: String,
}

/// Canonical JSON: object keys sorted at every depth, no whitespace.
fn canonical(v: &Value, out: &mut String) {
    match v {
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            out.push('{');
            for (i, k) in keys.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&Value::String(k.clone()).to_string());
                out.push(':');
                canonical(&m[k], out);
            }
            out.push('}');
        }
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                canonical(x, out);
            }
            out.push(']');
        }
        other => out.push_str(&other.to_string()),
    }
}

/// SHA-256 hex of the canonical JSON of `v`.
pub fn canonical_hash(v: &Value) -> String {
    let mut s = String::new();
    canonical(v, &mut s);
    crate::hash::sha256_hex(s.as_bytes())
}

/// What [`Proposals::submit`] did with a non-human's request.
#[derive(Debug, Clone, PartialEq)]
pub enum Submitted {
    /// The caller may run the command itself: it ran, and this is its answer.
    Ran(Value),
    /// The command needs a person: a proposal with this id waits.
    Proposed(String),
}

/// Why a non-human asks: who files it, its own key for the request, and what
/// the person reads.
pub struct Why<'a> {
    pub origin: &'a str,
    pub key: &'a str,
    pub summary: &'a str,
    pub provenance: Provenance,
}

/// The hash a proposal pins: the command and its exact input.
pub fn content_hash(command: &str, input: &Value) -> String {
    canonical_hash(&json!({"tool": command, "input": input}))
}

#[derive(Clone)]
pub struct Proposals {
    pool: SqlitePool,
    clock: Arc<dyn Clock>,
    /// Per-origin caps, shared by every clone.
    caps: Arc<Mutex<HashMap<String, u32>>>,
    /// Caps on what one proposer of an origin may have waiting, under the
    /// origin's own cap.
    each: Arc<Mutex<HashMap<String, u32>>>,
    /// The registry approved commands run through, late-bound and weak,
    /// shared by every clone.
    commands: Arc<OnceLock<Weak<Commands>>>,
    /// Serializes decisions in this process, so no approved command runs
    /// twice. In-process only: the design assumes one server process per
    /// database. With two processes on one database, each has its own lock,
    /// so two simultaneous approvals of the same row could both pass the
    /// "effect applied" check and both run the same approved command.
    decide_lock: Arc<tokio::sync::Mutex<()>>,
    /// What an origin's proposals must pass before they are approved.
    guards: Arc<Mutex<HashMap<String, Arc<dyn ApproveGuard>>>>,
}

impl Proposals {
    pub fn new(pool: SqlitePool, clock: Arc<dyn Clock>) -> Proposals {
        Proposals {
            pool,
            clock,
            caps: Arc::new(Mutex::new(HashMap::new())),
            each: Arc::new(Mutex::new(HashMap::new())),
            commands: Arc::new(OnceLock::new()),
            decide_lock: Arc::new(tokio::sync::Mutex::new(())),
            guards: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Sets the cap on pending proposals for one origin.
    pub fn limit(&self, origin: &str, max_pending: u32) {
        self.caps
            .lock()
            .expect("caps lock")
            .insert(origin.to_owned(), max_pending);
    }

    /// Sets the cap on what one proposer (an actor's `sub`) of `origin` may
    /// have waiting. [`Proposals::limit`] stays the cap of them all.
    pub fn limit_each(&self, origin: &str, max_pending: u32) {
        self.each
            .lock()
            .expect("caps lock")
            .insert(origin.to_owned(), max_pending);
    }

    fn cap_each(&self, origin: &str) -> u32 {
        let each = self.each.lock().expect("caps lock");
        each.get(origin).copied().unwrap_or(u32::MAX)
    }

    fn cap(&self, origin: &str) -> u32 {
        self.caps
            .lock()
            .expect("caps lock")
            .get(origin)
            .copied()
            .unwrap_or(DEFAULT_MAX_PENDING)
    }

    /// What a person did last with a proposal of `origin`, at `since` or
    /// later: `true` approved it, `false` rejected it.
    pub async fn last_decided(
        &self,
        origin: &str,
        since: chrono::DateTime<chrono::Utc>,
    ) -> anyhow::Result<Option<bool>> {
        let status: Option<String> = sqlx::query_scalar(
            "SELECT status FROM proposal
             WHERE origin = ? AND status IN ('approved', 'rejected') AND decided_at >= ?
             ORDER BY decided_at DESC LIMIT 1",
        )
        .bind(origin)
        .bind(crate::clock::to_db(since))
        .fetch_optional(&self.pool)
        .await?;
        Ok(status.map(|s| s == "approved"))
    }

    /// Whether a proposal of `command` on the record `input_id` was ever
    /// filed, in any state, by another origin than `not_from`.
    pub async fn had(&self, command: &str, input_id: &str, not_from: &str) -> anyhow::Result<bool> {
        let found: Option<i64> = sqlx::query_scalar(
            "SELECT 1 FROM proposal
             WHERE command = ?2 AND origin != ?3
               AND json_extract(input, '$.id') = ?1
             LIMIT 1",
        )
        .bind(input_id)
        .bind(command)
        .bind(not_from)
        .fetch_optional(&self.pool)
        .await?;
        Ok(found.is_some())
    }

    /// How many more proposals of `origin` may wait from `proposer` before
    /// its own cap or the origin's is reached.
    pub async fn room_for(&self, origin: &str, proposer: &str) -> anyhow::Result<u32> {
        let mut conn = self.pool.acquire().await?;
        self.room_on(&mut conn, origin, proposer).await
    }

    async fn room_on(
        &self,
        conn: &mut SqliteConnection,
        origin: &str,
        proposer: &str,
    ) -> anyhow::Result<u32> {
        let (all, own): (i64, i64) = sqlx::query_as(
            "SELECT COUNT(*), COALESCE(SUM(proposed_by = ?), 0)
             FROM proposal WHERE origin = ? AND status = 'pending'",
        )
        .bind(proposer)
        .bind(origin)
        .fetch_one(conn)
        .await?;
        let left = |cap: u32, n: i64| cap.saturating_sub(u32::try_from(n).unwrap_or(u32::MAX));
        Ok(left(self.cap(origin), all).min(left(self.cap_each(origin), own)))
    }

    /// Queues a proposal and returns its id. Idempotent while pending: the
    /// same origin, key and content again gets the pending proposal's id and
    /// writes nothing. The lookup, the cap check and the insert share one
    /// write transaction, so neither can be raced past.
    pub async fn propose(&self, ctx: &Ctx, new: NewProposal<'_>) -> anyhow::Result<String> {
        let hash = content_hash(new.command, new.input);
        let now = self.clock.now();
        let ttl = new
            .ttl
            .unwrap_or_else(|| Duration::hours(DEFAULT_TTL_HOURS));
        let mut tx = crate::db::begin_write_in(&self.pool).await?;
        let existing: Option<String> = sqlx::query_scalar(
            "SELECT id FROM proposal
             WHERE origin = ? AND key = ? AND content_hash = ? AND status = 'pending'
             ORDER BY created_at, id LIMIT 1",
        )
        .bind(new.origin)
        .bind(new.key)
        .bind(&hash)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(id) = existing {
            tx.commit().await?;
            return Ok(id);
        }
        if self.room_on(&mut tx, new.origin, &ctx.actor.sub).await? == 0 {
            return Err(ProposalError::QueueFull.into());
        }
        let id = ctx.ids.new_id();
        let effect_key = new
            .effect_key
            .map_or_else(|| format!("proposal:{id}"), str::to_owned);
        sqlx::query(
            "INSERT INTO proposal
             (id, origin, key, command, input, content_hash, summary, provenance, effect_key,
              proposed_by, status, created_at, expires_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'pending', ?, ?)",
        )
        .bind(&id)
        .bind(new.origin)
        .bind(new.key)
        .bind(new.command)
        .bind(serde_json::to_string(new.input)?)
        .bind(&hash)
        .bind(new.summary)
        .bind(new.provenance.as_str())
        .bind(&effect_key)
        .bind(&ctx.actor.sub)
        .bind(to_db(now))
        .bind(to_db(now + ttl))
        .execute(&mut *tx)
        .await?;
        eventlog::append(
            &mut tx,
            ctx,
            None,
            NewEvent {
                entity_type: "proposal",
                entity_id: &id,
                event: "proposal.proposed",
                before: None,
                after: Some(json!({
                    "command": new.command, "origin": new.origin, "key": new.key,
                    "content_hash": hash, "status": "pending",
                })),
                changed: None,
            },
        )
        .await?;
        tx.commit().await?;
        Ok(id)
    }

    /// The door for a non-human. A command the caller may run runs, and the
    /// answer is `Ran`. An `Ask` command the caller holds the permission for
    /// becomes a proposal a person decides, and the answer is `Proposed`,
    /// but only when the command offers a dry run: nothing is approved
    /// unseen. The dry run is called first, so an input the command would
    /// refuse is refused here with the command's own errors and nothing is
    /// filed. Every other refusal (unknown command, no permission, a `Never`
    /// command) is returned as the registry gives it.
    pub async fn submit(
        &self,
        ctx: &Ctx,
        command: &str,
        input: Value,
        why: Why<'_>,
    ) -> Result<Submitted, CommandError> {
        let registry = self.registry()?;
        match registry.authorize(ctx, command) {
            Ok(_) => return Ok(Submitted::Ran(registry.run(ctx, command, input).await?)),
            Err(CommandError::NeedsApproval) => {}
            Err(e) => return Err(e),
        }
        if registry
            .dry_run(ctx, command, input.clone())
            .await?
            .is_none()
        {
            return Err(CommandError::Forbidden {
                reason: format!("{command} cannot be proposed: it offers no dry run"),
            });
        }
        let new = NewProposal {
            origin: why.origin,
            key: why.key,
            command,
            input: &input,
            summary: why.summary,
            provenance: why.provenance,
            effect_key: None,
            ttl: None,
        };
        match self.propose(ctx, new).await {
            Ok(id) => Ok(Submitted::Proposed(id)),
            Err(e) if e.downcast_ref::<ProposalError>().is_some() => Err(CommandError::Invalid(
                FieldErrors::root("approval.queue_full", e.to_string()),
            )),
            Err(e) => Err(e.into()),
        }
    }

    /// The filer's key of a proposal, when there is one of this id.
    pub(crate) async fn key_of(&self, id: &str) -> sqlx::Result<Option<String>> {
        sqlx::query_scalar("SELECT key FROM proposal WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
    }

    /// A pending proposal past its expiry reports `Expired`, though its row
    /// still says `pending` until something settles it.
    pub async fn status(&self, id: &str) -> anyhow::Result<ProposalStatus> {
        let row: Option<(String, String)> =
            sqlx::query_as("SELECT status, expires_at FROM proposal WHERE id = ?")
                .bind(id)
                .fetch_optional(&self.pool)
                .await?;
        let now = to_db(self.clock.now());
        match row.as_ref().map(|(s, e)| (s.as_str(), e.as_str())) {
            Some(("pending", expires_at)) if expires_at <= now.as_str() => {
                Ok(ProposalStatus::Expired)
            }
            Some(("pending", _)) => Ok(ProposalStatus::Pending),
            Some(("expired", _)) => Ok(ProposalStatus::Expired),
            Some(("approved", _)) => Ok(ProposalStatus::Approved),
            Some(("rejected", _)) => Ok(ProposalStatus::Rejected),
            Some((other, _)) => anyhow::bail!("unknown proposal status {other:?}"),
            None => anyhow::bail!("unknown proposal {id}"),
        }
    }

    /// Whether `command` and `input` are exactly what the proposal pinned.
    pub async fn check_unchanged(
        &self,
        id: &str,
        command: &str,
        input: &Value,
    ) -> anyhow::Result<bool> {
        let pinned: Option<String> =
            sqlx::query_scalar("SELECT content_hash FROM proposal WHERE id = ?")
                .bind(id)
                .fetch_optional(&self.pool)
                .await?;
        let Some(pinned) = pinned else {
            anyhow::bail!("unknown proposal {id}");
        };
        Ok(pinned == content_hash(command, input))
    }

    /// The origin of a proposal in any status; `None` for an unknown id.
    pub async fn origin(&self, id: &str) -> anyhow::Result<Option<String>> {
        Ok(
            sqlx::query_scalar("SELECT origin FROM proposal WHERE id = ?")
                .bind(id)
                .fetch_optional(&self.pool)
                .await?,
        )
    }

    /// The oldest proposal of `origin` filed under `key`, in any status.
    pub async fn filed(&self, origin: &str, key: &str) -> anyhow::Result<Option<String>> {
        Ok(sqlx::query_scalar(
            "SELECT id FROM proposal WHERE origin = ? AND key = ?
             ORDER BY created_at, id LIMIT 1",
        )
        .bind(origin)
        .bind(key)
        .fetch_optional(&self.pool)
        .await?)
    }

    /// Removes the decided proposals of `origin` whose key begins with one
    /// of `prefixes`, each ending at its key's first `:`, and says how many.
    /// A pending one is never removed. No event: the rows are swept with the
    /// records they came from.
    pub async fn forget_decided(
        conn: &mut SqliteConnection,
        origin: &str,
        prefixes: &[String],
    ) -> anyhow::Result<u64> {
        let done = sqlx::query(
            "DELETE FROM proposal
             WHERE origin = ? AND status != 'pending'
               AND substr(key, 1, instr(key, ':')) IN (SELECT value FROM json_each(?))",
        )
        .bind(origin)
        .bind(serde_json::to_string(prefixes)?)
        .execute(conn)
        .await?;
        Ok(done.rows_affected())
    }

    /// The proposals of `origin` whose key starts with `prefix`, in any
    /// status, in the order of the number that ends each key. A proposer
    /// that keys its requests `<its own id>:<n>` finds them again with it.
    pub async fn ids_by_key_prefix(
        &self,
        origin: &str,
        prefix: &str,
    ) -> anyhow::Result<Vec<String>> {
        let rows: Vec<(String, String)> = sqlx::query_as(
            "SELECT key, id FROM proposal
             WHERE origin = ?1 AND substr(key, 1, length(?2)) = ?2",
        )
        .bind(origin)
        .bind(prefix)
        .fetch_all(&self.pool)
        .await?;
        let mut rows: Vec<(u64, String)> = rows
            .into_iter()
            .filter_map(|(key, id)| {
                let n = &key[prefix.len()..];
                // Digits only: `<prefix>x:0` is another proposer's key.
                let plain = !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
                Some((plain.then(|| n.parse().ok())??, id))
            })
            .collect();
        rows.sort();
        Ok(rows.into_iter().map(|(_, id)| id).collect())
    }

    /// What the approved command returned, when something is stored.
    pub async fn result(&self, id: &str) -> anyhow::Result<Option<Value>> {
        let row: Option<Option<String>> =
            sqlx::query_scalar("SELECT result FROM proposal WHERE id = ?")
                .bind(id)
                .fetch_optional(&self.pool)
                .await?;
        match row.flatten() {
            Some(text) => Ok(Some(serde_json::from_str(&text)?)),
            None => Ok(None),
        }
    }

    /// Proposals still waiting for a decision, oldest first, optionally for
    /// one origin. Rows past their expiry are left out.
    pub async fn pending(&self, origin: Option<&str>) -> anyhow::Result<Vec<Proposal>> {
        let now = to_db(self.clock.now());
        let rows = sqlx::query(
            "SELECT id, origin, key, command, input, content_hash, summary, provenance,
                    proposed_by, created_at, expires_at
             FROM proposal
             WHERE status = 'pending' AND expires_at > ? AND (? IS NULL OR origin = ?)
             ORDER BY created_at, id",
        )
        .bind(&now)
        .bind(origin)
        .bind(origin)
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|r| {
                // A pending row always has its input and summary; a later job
                // blanks them only once the row is settled.
                let input: String = r.try_get("input")?;
                Ok(Proposal {
                    id: r.try_get("id")?,
                    origin: r.try_get("origin")?,
                    key: r.try_get("key")?,
                    command: r.try_get("command")?,
                    input: serde_json::from_str(&input)?,
                    content_hash: r.try_get("content_hash")?,
                    summary: r.try_get("summary")?,
                    provenance: r.try_get("provenance")?,
                    proposed_by: r.try_get("proposed_by")?,
                    created_at: r.try_get("created_at")?,
                    expires_at: r.try_get("expires_at")?,
                })
            })
            .collect()
    }
}

#[async_trait::async_trait]
impl InboxSource for Proposals {
    fn name(&self) -> &'static str {
        "proposal"
    }

    async fn waiting(&self, ctx: &Ctx, limit: u32) -> anyhow::Result<Vec<InboxItem>> {
        if !ctx.actor.can("proposal:read") {
            return Ok(Vec::new());
        }
        // Calls only for a reader who may decide.
        let may_decide = ctx.actor.can(decide::DecideProposal::PERMISSION);
        let decide = |id: &str, approve: bool| {
            may_decide.then(|| Call {
                command: decide::DecideProposal::NAME.to_owned(),
                input: json!({"id": id, "approve": approve}),
            })
        };
        // The input only for a reader the registry would let run the command
        // themselves; an unbound registry or an unknown command shows none.
        let registry = self.registry().ok();
        let may_see = |command: &str| {
            registry
                .as_ref()
                .is_some_and(|r| r.authorize(ctx, command).is_ok())
        };
        let mut items = Vec::new();
        for p in self.pending(None).await?.into_iter().take(limit as usize) {
            let mut detail = json!({
                "command": p.command, "origin": p.origin, "provenance": p.provenance,
            });
            if let Some(name) = asker::asked_by(&self.pool, &p.origin, &p.proposed_by).await? {
                detail["asked_by"] = name.into();
            }
            if may_see(&p.command) {
                // What approving would do, from the command's dry run as this
                // reader. No `preview` key: the command offers no dry run.
                // `null`: it cannot be shown now (the input no longer
                // validates, or the record it changes has moved on).
                if let Some(r) = &registry {
                    match r.dry_run(ctx, &p.command, p.input.clone()).await {
                        Ok(Some(preview)) => detail["preview"] = preview,
                        Ok(None) => {}
                        Err(_) => detail["preview"] = Value::Null,
                    }
                }
                detail["input"] = p.input;
            }
            items.push(InboxItem {
                source: "proposal",
                approve: decide(&p.id, true),
                reject: decide(&p.id, false),
                detail,
                id: p.id,
                summary: p.summary,
                created_at: p.created_at,
                expires_at: Some(p.expires_at),
                href: "/inbox",
            });
        }
        Ok(items)
    }

    async fn count(&self) -> anyhow::Result<u64> {
        let now = to_db(self.clock.now());
        let n: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM proposal WHERE status = 'pending' AND expires_at > ?",
        )
        .bind(now)
        .fetch_one(&self.pool)
        .await?;
        Ok(u64::try_from(n)?)
    }
}
