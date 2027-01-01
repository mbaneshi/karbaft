//! Access keys for the MCP door (#459). An outside agent (a desktop
//! assistant, a phone app, another site's agent) reaches a site through
//! `POST /v1/mcp` with `Authorization: Bearer <key>`. This module owns the
//! keys and speaks the protocol ([`door`]).
//!
//! A key belongs to the person who made it and acts as that person's agent:
//! it never holds more than they do, and it is offered only what records
//! opted in to (generated reads and proposable changes). Only a person makes
//! a key, and the key is shown once: the table keeps its SHA-256 hash.
//!
//! A key ends when it is revoked, after [`KEY_TTL_DAYS`] days, when its
//! person is deleted, when their password changes, when they are switched
//! off and when they get a new sign-in link (subscriptions on those events,
//! ADR 0049).

use chrono::{DateTime, Duration, Utc};
use karb_core::sdk::to_db;
use karb_core::sdk::{
    ActorKind, Audit, Autonomy, Column, Command, CommandError, Ctx, Db, FieldErrors, Find, JobDecl,
    Lane, Module, ModuleBuilder, Read, Secret, SideTable, SubscriptionDecl, Value, anyhow,
    async_trait, json, sqlx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

mod door;
mod http;
mod screen;

pub use http::{API_VERSION, Grantable, ORIGIN as API_ORIGIN, also as api_also, surface};
#[cfg(test)]
mod tests;

/// How long a key works after it is made.
pub const KEY_TTL_DAYS: i64 = 90;
/// Active keys one person may hold.
pub const MAX_KEYS: i64 = 10;
/// Record types one key may be limited to.
pub const MAX_TYPES: usize = 50;
/// The longest label, in characters.
pub const MAX_LABEL_CHARS: usize = 60;
/// Every key starts with this, so a leaked one is recognisable.
pub const KEY_PREFIX: &str = "karb_mcp_";
/// How long an `Idempotency-Key` is remembered.
pub const REPLAY_HOURS: i64 = 24;
/// A use is written at most this often.
const TOUCH_AFTER_MINUTES: i64 = 60;

/// Module-owned DDL, idempotent, run at every boot.
const SETUP: &str = "
CREATE TABLE IF NOT EXISTS mcp_key (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    label TEXT NOT NULL,
    token_hash TEXT NOT NULL UNIQUE,
    created_at TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    last_used_at TEXT,
    revoked_at TEXT,
    types TEXT
);
CREATE INDEX IF NOT EXISTS mcp_key_user ON mcp_key (user_id);
";

/// The keys whose maker chose to show them unpublished records too. A key
/// without a row here sees published records only.
fn unpublished_table() -> SideTable {
    SideTable::new("mcp_key_unpublished")
        .key("key_id", Column::Id)
        .kept_for_ever("a key is revoked, never deleted")
}

/// The commands a key for programs may call.
fn grant_table() -> SideTable {
    SideTable::new("mcp_api_grant")
        .key("key_id", Column::Id)
        .key("name", Column::Id)
        .kept_for_ever("a key is revoked, never deleted")
}

/// Which key filed which proposal; the server's HTTP door writes and reads it.
fn request_table() -> SideTable {
    SideTable::new("mcp_api_request")
        .key("proposal_id", Column::Id)
        .required("key_id", Column::Id)
        .required("command", Column::Id)
        .unlogged("The proposal itself has its own event.")
        .kept_for_ever("a key asks after its proposals")
}

/// When each key was last used. A key without a row was last used when the
/// column `mcp_key.last_used_at` says.
fn used_table() -> SideTable {
    SideTable::new("mcp_key_used")
        .key("key_id", Column::Id)
        .required("at", Column::Moment)
        .unlogged("The last use: once an hour a key; what the key does has its own events.")
        .kept_for_ever("asked after a key is revoked; a key is never deleted")
}

/// Each `Idempotency-Key` a key sent. The HTTP door claims and settles them;
/// the sweep forgets the old.
fn repeat_table() -> SideTable {
    let sent = Column::Machine {
        max: 200,
        made_by: "The calling program sends it.",
    };
    SideTable::new("mcp_api_idempotency")
        .key("key_id", Column::Id)
        .key("idempotency_key", sent)
        .required("request_hash", Column::Hash)
        .optional("proposal_id", Column::Id)
        .required("created_at", Column::Moment)
        .unlogged("The proposal itself has its own event.")
        .kept_for_ever("the sweep forgets each after a day")
}

fn token_hash(token: &str) -> String {
    Secret::hash_of(token)
}

fn new_token() -> String {
    format!("{KEY_PREFIX}{}", Secret::generate().text)
}

fn other(e: impl Into<anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

/// `id, user_id, label, last_used_at, types, unpublished` of one key.
type KeyRow = (String, String, String, Option<String>, Option<String>);
/// `id, label, created_at, expires_at, last_used_at, types` of
/// one key.
type ListRow = (
    String,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
);

/// An active key: which one, whose it is, and what its person called it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyOwner {
    pub key_id: String,
    pub user_id: String,
    pub label: String,
    /// The record types the key is limited to; `None` for every type the
    /// site offers agents.
    pub types: Option<Vec<String>>,
    /// Whether its maker chose to show it unpublished records.
    pub unpublished: bool,
    /// The commands the key may call over plain HTTP; empty for an MCP key.
    pub api: Vec<String>,
}

/// The key's commands, by name.
async fn grants(read: &mut Read, key_id: &str) -> Result<Vec<String>, CommandError> {
    let of = Find::all().eq("key_id", key_id);
    let rows = read.rows(&grant_table(), &of).await?;
    let name = |row: &Value| row["name"].as_str().map(str::to_owned);
    Ok(rows.iter().filter_map(name).collect())
}

/// The stored list of record types: `Ok(None)` when the key has no limit,
/// `Err` when a list is stored and cannot be read. A limit is never dropped.
fn stored_types(json: Option<String>) -> Result<Option<Vec<String>>, serde_json::Error> {
    json.map(|t| serde_json::from_str(&t)).transpose()
}

/// The key behind `token`, when it is active, and when it was last used.
/// Unknown, expired or revoked: `None`.
async fn lookup(
    read: &mut Read,
    now: DateTime<Utc>,
    token: &str,
) -> anyhow::Result<Option<(KeyOwner, Option<String>)>> {
    if !token.starts_with(KEY_PREFIX) {
        return Ok(None);
    }
    let row: Option<KeyRow> = sqlx::query_as(
        "SELECT id, user_id, label, last_used_at, types FROM mcp_key \
         WHERE token_hash = ? AND revoked_at IS NULL AND expires_at > ?",
    )
    .bind(token_hash(token))
    .bind(to_db(now))
    .fetch_optional(read.conn())
    .await?;
    let Some((key_id, user_id, label, old, types)) = row else {
        return Ok(None);
    };
    let Ok(types) = stored_types(types) else {
        return Ok(None);
    };
    let unpublished = read.row(&unpublished_table(), &key_id).await?.is_some();
    let api = grants(read, &key_id).await?;
    let used = newer(read, &key_id, old).await?;
    let owner = KeyOwner {
        api,
        key_id,
        user_id,
        label,
        types,
        unpublished,
    };
    Ok(Some((owner, used)))
}

/// The newer of the key's row of last use and the column that held it before,
/// which is no longer written.
async fn newer(
    read: &mut Read,
    key_id: &str,
    old: Option<String>,
) -> Result<Option<String>, CommandError> {
    let row = read.row(&used_table(), key_id).await?;
    let at = row.and_then(|r| r["at"].as_str().map(str::to_owned));
    Ok(at.max(old))
}

/// The facts of an active key. Writes nothing: a use is noted as the key
/// comes in.
pub async fn resolve(
    now: DateTime<Utc>,
    token: &str,
    read: impl Future<Output = Result<Read, CommandError>> + Send,
) -> anyhow::Result<Option<KeyOwner>> {
    if !token.starts_with(KEY_PREFIX) {
        return Ok(None);
    }
    let mut read = read.await?;
    Ok(lookup(&mut read, now, token).await?.map(|found| found.0))
}

/// Which key `token` is, and what its person called it: for a call already
/// let in.
async fn named(read: &mut Read, token: &str) -> Result<(String, String), CommandError> {
    let found = sqlx::query_as("SELECT id, label FROM mcp_key WHERE token_hash = ?")
        .bind(token_hash(token))
        .fetch_one(read.conn())
        .await;
    found.map_err(other)
}

/// Notes that a checked key was used, at most once an hour. Of two calls at
/// the same moment one writes.
async fn used(db: &Db, now: DateTime<Utc>, key_id: &str) -> Result<(), CommandError> {
    let at = [("at", json!(to_db(now)))];
    let mut tx = db.write("mcp.key.use").await?;
    if !tx.add_row(&used_table(), key_id, &at).await? {
        let stale = to_db(now - Duration::minutes(TOUCH_AFTER_MINUTES));
        let old = Find::all().eq("key_id", key_id).lt("at", stale);
        tx.set_rows(&used_table(), &old, &at).await?;
    }
    tx.commit().await
}

/// What a call with `token` is let in as; its use is noted.
pub(crate) async fn let_in(
    db: &Db,
    now: DateTime<Utc>,
    token: &str,
) -> Result<Option<(KeyOwner, Option<String>)>, CommandError> {
    let mut read = db.read().await?;
    let found = lookup(&mut read, now, token).await.map_err(other)?;
    drop(read);
    let stale = to_db(now - Duration::minutes(TOUCH_AFTER_MINUTES));
    if let Some((key, last)) = &found
        && last.as_ref().is_none_or(|t| *t < stale)
    {
        // A busy database is no reason to turn a right key away.
        if let Err(e) = used(db, now, &key.key_id).await {
            tracing::warn!(error = %e, "a key's last use was not noted");
        }
    }
    Ok(found)
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateInput {
    /// What will use the key, for example "desktop assistant".
    #[schemars(length(min = 1, max = 60))]
    pub label: String,
    /// Limit the key to these record types (for example `["shop_product"]`).
    /// Left out: every type the site offers agents.
    #[serde(default)]
    #[schemars(length(min = 1, max = 50))]
    pub types: Option<Vec<String>>,
    /// Also show this key what is not published. Left out: it sees published
    /// records only.
    #[serde(default)]
    pub unpublished: bool,
    /// Make a key for programs that call the site over plain HTTP: exactly
    /// these commands and nothing else. Never with `types`, never empty.
    #[serde(default)]
    #[schemars(length(min = 1, max = 50))]
    pub api: Option<Vec<String>>,
}

/// A command's name: `<something>.<verb>`, lower case.
fn checked_api(names: Option<Vec<String>>) -> Result<Option<Vec<String>>, CommandError> {
    let Some(mut names) = names else {
        return Ok(None);
    };
    names.sort();
    names.dedup();
    let named = |n: &String| {
        (3..=96).contains(&n.len())
            && n.contains('.')
            && n.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._".contains(&b))
    };
    if names.is_empty() || names.len() > MAX_TYPES || !names.iter().all(named) {
        return Err(invalid(
            "/api",
            "mcp.api",
            format!("api must be 1 to {MAX_TYPES} command names"),
        ));
    }
    Ok(Some(names))
}

fn invalid(pointer: &str, code: &str, message: String) -> CommandError {
    let mut errors = FieldErrors::default();
    errors.insert(pointer.to_owned(), code.to_owned(), message);
    CommandError::Invalid(errors)
}

/// The limit as it is stored: sorted, without repeats. A type is a record
/// type's name, so lower-case letters, digits and `_`.
fn checked_types(types: Option<Vec<String>>) -> Result<Option<Vec<String>>, CommandError> {
    let Some(mut types) = types else {
        return Ok(None);
    };
    types.sort();
    types.dedup();
    let named = |t: &String| {
        (1..=64).contains(&t.len())
            && t.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    };
    if types.is_empty() || types.len() > MAX_TYPES || !types.iter().all(named) {
        return Err(invalid(
            "/types",
            "mcp.types",
            format!("types must be 1 to {MAX_TYPES} record type names"),
        ));
    }
    Ok(Some(types))
}

#[derive(Serialize, JsonSchema)]
pub struct Created {
    pub id: String,
    /// The key itself. Returned here once and never again.
    pub key: String,
    pub expires_at: String,
}

pub struct CreateKey {
    db: Db,
}

#[async_trait]
impl Command for CreateKey {
    const NAME: &'static str = "mcp.key.create";
    const DESCRIPTION: &'static str = "Make an access key that lets an outside agent reach this site as the caller's agent. The key is returned once. People only.";
    const PERMISSION: &'static str = "mcp:manage";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = CreateInput;
    type Output = Created;

    async fn execute(&self, ctx: &Ctx, input: CreateInput) -> Result<Created, CommandError> {
        // A key acts for a person: nothing else may hold one.
        if ctx.actor.kind != ActorKind::Human {
            return Err(CommandError::Forbidden {
                reason: "only a signed-in person makes an access key".to_owned(),
            });
        }
        // A type with no public rule is read only by a key that also sees
        // what is not published: refused as the key is made, and at the call.
        let never = |name: &String| {
            name.split_once('.')
                .filter(|(_, verb)| matches!(*verb, "read" | "find"))
                .is_some_and(|(type_, _)| self.db.agent().published(type_) == Some(false))
        };
        if !input.unpublished && input.api.iter().flatten().any(never) {
            return Err(invalid(
                "/api",
                "mcp.api_unpublished",
                "a read of a record type with no published state needs unpublished".to_owned(),
            ));
        }
        let label = input.label.trim();
        if label.is_empty() || label.chars().count() > MAX_LABEL_CHARS {
            return Err(invalid(
                "/label",
                "length",
                format!("label must be 1 to {MAX_LABEL_CHARS} characters"),
            ));
        }
        let api = checked_api(input.api)?;
        let mut types = checked_types(input.types)?;
        if api.is_some() {
            if types.is_some() {
                return Err(invalid(
                    "/types",
                    "mcp.types",
                    "a key for programs is limited by its command list only".to_owned(),
                ));
            }
            // No record type for the MCP door: such a key reaches only what
            // its own list says.
            types = Some(Vec::new());
        }
        let stored = types
            .as_ref()
            .map(|t| serde_json::to_string(t).map_err(other))
            .transpose()?;
        let now = ctx.clock.now();
        let at = to_db(now);
        let mut tx = self.db.write(Self::NAME).await?;
        let active: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM mcp_key \
             WHERE user_id = ? AND revoked_at IS NULL AND expires_at > ?",
        )
        .bind(&ctx.actor.sub)
        .bind(&at)
        .fetch_one(tx.conn())
        .await
        .map_err(other)?;
        if active >= MAX_KEYS {
            return Err(CommandError::Invalid(FieldErrors::root(
                "mcp.too_many_keys",
                format!("at most {MAX_KEYS} active keys; revoke one first"),
            )));
        }
        let id = ctx.ids.new_id();
        let key = new_token();
        let expires_at = to_db(now + Duration::days(KEY_TTL_DAYS));
        sqlx::query(
            "INSERT INTO mcp_key (id, user_id, label, token_hash, created_at, expires_at, types) \
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(&ctx.actor.sub)
        .bind(label)
        .bind(token_hash(&key))
        .bind(&at)
        .bind(&expires_at)
        .bind(&stored)
        .execute(tx.conn())
        .await
        .map_err(other)?;
        if input.unpublished {
            tx.add_row(&unpublished_table(), &id, &[]).await?;
        }
        for name in api.iter().flatten() {
            let name = [("name", json!(name))];
            tx.add_row(&grant_table(), &id, &name).await?;
        }
        tx.audit(
            ctx,
            Audit {
                entity_type: "mcp_key",
                entity_id: &id,
                event: "mcp_key.created",
                changed: &["label", "expires_at", "types", "unpublished", "api"],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(Created {
            id,
            key,
            expires_at,
        })
    }
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListInput {}

/// A key as its person sees it: never the key or its hash.
#[derive(Debug, PartialEq, Eq, Serialize, JsonSchema)]
pub struct KeyInfo {
    pub id: String,
    pub label: String,
    pub created_at: String,
    pub expires_at: String,
    pub last_used_at: Option<String>,
    /// The record types the key is limited to; absent for no limit.
    pub types: Option<Vec<String>>,
    /// Whether it also sees what is not published.
    pub unpublished: bool,
    /// The commands a key for programs may call; absent for an MCP key.
    pub api: Option<Vec<String>>,
}

#[derive(Serialize, JsonSchema)]
pub struct Keys {
    pub keys: Vec<KeyInfo>,
}

/// The keys `user` holds that are neither revoked nor past their end, newest
/// first.
pub(crate) async fn own_keys(
    read: &mut Read,
    user: &str,
    now: chrono::DateTime<chrono::Utc>,
) -> Result<Vec<KeyInfo>, CommandError> {
    let rows: Vec<ListRow> = sqlx::query_as(
        "SELECT id, label, created_at, expires_at, last_used_at, types \
         FROM mcp_key WHERE user_id = ? AND revoked_at IS NULL AND expires_at > ? \
         ORDER BY created_at DESC, id DESC",
    )
    .bind(user)
    .bind(to_db(now))
    .fetch_all(read.conn())
    .await
    .map_err(other)?;
    let mut unpublished = Vec::new();
    let mut api_of = HashMap::new();
    for row in &rows {
        if read.row(&unpublished_table(), &row.0).await?.is_some() {
            unpublished.push(row.0.clone());
        }
        let names = grants(read, &row.0).await?;
        if !names.is_empty() {
            api_of.insert(row.0.clone(), names);
        }
    }
    let mut last = HashMap::new();
    for row in &rows {
        if let Some(at) = newer(read, &row.0, row.4.clone()).await? {
            last.insert(row.0.clone(), at);
        }
    }
    let keys = rows
        .into_iter()
        .map(|(id, label, created_at, expires_at, _, types)| KeyInfo {
            api: api_of.remove(&id),
            unpublished: unpublished.contains(&id),
            last_used_at: last.remove(&id),
            id,
            label,
            created_at,
            expires_at,
            // Unreadable: the key is refused, so it reaches
            // nothing. Listed all the same, to be revoked.
            types: stored_types(types).unwrap_or_else(|_| Some(Vec::new())),
        })
        .collect();
    Ok(keys)
}

pub struct ListKeys {
    db: Db,
}

#[async_trait]
impl Command for ListKeys {
    const NAME: &'static str = "mcp.key.list";
    const DESCRIPTION: &'static str =
        "List the caller's own active access keys, newest first. Never shows a key. People only.";
    const PERMISSION: &'static str = "mcp:manage";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ListInput;
    type Output = Keys;

    async fn execute(&self, ctx: &Ctx, _input: ListInput) -> Result<Keys, CommandError> {
        let mut read = self.db.read().await?;
        let keys = own_keys(&mut read, &ctx.actor.sub, ctx.clock.now()).await?;
        Ok(Keys { keys })
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RevokeInput {
    pub id: String,
}

#[derive(Serialize, JsonSchema)]
pub struct Revoked {
    pub revoked: bool,
}

pub struct RevokeKey {
    db: Db,
}

#[async_trait]
impl Command for RevokeKey {
    const NAME: &'static str = "mcp.key.revoke";
    const DESCRIPTION: &'static str =
        "Revoke one of the caller's own access keys; it stops working at once. People only.";
    const PERMISSION: &'static str = "mcp:manage";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = RevokeInput;
    type Output = Revoked;

    async fn execute(&self, ctx: &Ctx, input: RevokeInput) -> Result<Revoked, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let n = sqlx::query(
            "UPDATE mcp_key SET revoked_at = ? \
             WHERE id = ? AND user_id = ? AND revoked_at IS NULL",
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
                entity_type: "mcp_key",
                entity_id: &input.id,
                event: "mcp_key.revoked",
                changed: &["revoked_at"],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(Revoked { revoked: true })
    }
}

/// What a subscription hands its command (ADR 0049).
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EventInput {
    pub entity_type: String,
    pub entity_id: String,
    pub event: String,
    pub at: String,
}

#[derive(Serialize, JsonSchema)]
pub struct RevokedAll {
    pub revoked: u64,
}

pub struct RevokeForUser {
    db: Db,
}

#[async_trait]
impl Command for RevokeForUser {
    const NAME: &'static str = "mcp.key.revoke_for_user";
    const CALLERS: &'static [karb_core::sdk::Caller] = karb_core::sdk::Caller::JOBS;
    const DESCRIPTION: &'static str = "Revoke every access key of a person whose password changed, who was switched off or who got a new sign-in link. Run by subscriptions. System only.";
    const PERMISSION: &'static str = "mcp:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = EventInput;
    type Output = RevokedAll;

    /// Safe to run twice: the second run finds nothing to revoke and writes
    /// nothing. Only keys made before the event go, so a key made after a
    /// password change survives a late run.
    async fn execute(&self, ctx: &Ctx, input: EventInput) -> Result<RevokedAll, CommandError> {
        if input.entity_type != "user" {
            return Ok(RevokedAll { revoked: 0 });
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let revoked = sqlx::query(
            "UPDATE mcp_key SET revoked_at = ? \
             WHERE user_id = ? AND revoked_at IS NULL AND created_at <= ?",
        )
        .bind(to_db(ctx.clock.now()))
        .bind(&input.entity_id)
        .bind(&input.at)
        .execute(tx.conn())
        .await
        .map_err(other)?
        .rows_affected();
        if revoked > 0 {
            tx.audit(
                ctx,
                Audit {
                    entity_type: "user",
                    entity_id: &input.entity_id,
                    event: "mcp_key.revoked_all",
                    changed: &["revoked_at"],
                },
            )
            .await?;
        }
        tx.commit().await?;
        Ok(RevokedAll { revoked })
    }
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SweepInput {}

#[derive(Serialize, JsonSchema)]
pub struct Swept {
    pub removed: u64,
}

pub struct SweepRepeats {
    db: Db,
}

#[async_trait]
impl Command for SweepRepeats {
    const NAME: &'static str = "mcp.api.sweep";
    const CALLERS: &'static [karb_core::sdk::Caller] = karb_core::sdk::Caller::JOBS;
    const DESCRIPTION: &'static str =
        "System only: forget each Idempotency-Key older than it is remembered for.";
    const PERMISSION: &'static str = "mcp:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SweepInput;
    type Output = Swept;

    async fn execute(&self, ctx: &Ctx, _input: SweepInput) -> Result<Swept, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let old = to_db(ctx.clock.now() - Duration::hours(REPLAY_HOURS));
        let old = Find::all().lt("created_at", old);
        let removed = tx.drop_rows(&repeat_table(), &old).await?;
        if removed > 0 {
            tx.audit(
                ctx,
                Audit {
                    entity_type: "mcp_key",
                    entity_id: "",
                    event: "mcp_key.repeats_forgotten",
                    changed: &[],
                },
            )
            .await?;
        }
        tx.commit().await?;
        Ok(Swept { removed })
    }
}

pub struct Mcp;

impl Module for Mcp {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.setup(SETUP);
        m.setup(unpublished_table());
        m.setup(grant_table());
        m.setup(request_table());
        m.setup(repeat_table());
        m.setup(used_table());
        door::register(m);
        m.command_with(|db| CreateKey { db });
        m.command_with(|db| ListKeys { db });
        m.command_with(|db| RevokeKey { db });
        m.command_with(|db| RevokeForUser { db });
        m.command_with(|db| SweepRepeats { db });
        m.job(JobDecl {
            name: "mcp.api_sweep",
            command: SweepRepeats::NAME,
            every: std::time::Duration::from_secs(3_600),
            perms: &["mcp:system"],
            lane: Lane::Default,
        });
        for (name, event) in [
            ("mcp.password_changed", "user.password_changed"),
            ("mcp.user_switched_off", "user.switched_off"),
            ("mcp.user_link_issued", "user.link_issued"),
        ] {
            m.on(SubscriptionDecl {
                name,
                event,
                command: RevokeForUser::NAME,
                delay: std::time::Duration::ZERO,
                perms: &["mcp:system"],
            });
        }
    }
}
