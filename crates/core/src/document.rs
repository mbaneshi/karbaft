//! Versioned documents (stage 7, #725): one row per version of a page or the
//! theme, kept beside its owner's row, which stays the head. A document's
//! version number is its owner's own version counter, so a version is
//! written in the owner's transaction through the `*_in` functions below.
//! Every query is in `document/sqlite.rs`; nothing here is in `sdk`.

use crate::clock::{Clock, to_db};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use chrono::{DateTime, Duration, Utc};
use serde::Serialize;
use serde_json::Value;
use sqlx::{SqliteConnection, SqlitePool};
use std::sync::Arc;

pub mod commands;
mod sqlite;

/// The most versions one `history` call returns.
pub const MAX_HISTORY: u32 = 100;
/// The longest pin label, in characters.
pub const MAX_LABEL: usize = 60;
/// Retention (S7-6): the newest this many versions of a document are kept.
pub const KEEP_NEWEST: i64 = 20;
/// Retention (S7-6): versions younger than this many days are kept.
pub const KEEP_DAYS: i64 = 90;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pin {
    pub label: Option<String>,
    pub pinned_by: String,
    /// The pinner's username (an agent's: its owner's); `None` when the user is gone.
    pub pinned_by_name: Option<String>,
    pub at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VersionMeta {
    pub version: i64,
    pub hash: String,
    pub author: String,
    /// `human`, `agent`, `system` or `visitor`, read from the author's sub.
    pub author_kind: &'static str,
    /// The author's username (an agent's: its owner's); `None` for the system, visitors
    /// and a user who is gone.
    pub author_name: Option<String>,
    pub at: String,
    pub has_ops: bool,
    pub pinned: Option<Pin>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DocVersion {
    pub meta: VersionMeta,
    pub body: Value,
}

/// One version to record.
pub struct DocWrite<'a> {
    pub kind: &'a str,
    pub id: &'a str,
    pub version: i64,
    pub body: &'a Value,
    /// The change's ops, when the change was made of ops.
    pub ops: Option<&'a Value>,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum DocError {
    /// The version is not past the head (`version <= head`), or is below 1
    /// for a new document.
    #[error("document {kind}/{id}: version {version} does not follow head {head:?}")]
    OutOfOrder {
        kind: String,
        id: String,
        head: Option<i64>,
        version: i64,
    },
    #[error("document {kind}/{id} has no version {version}")]
    NoSuchVersion {
        kind: String,
        id: String,
        version: i64,
    },
    #[error("a pin label is at most {MAX_LABEL} characters")]
    LabelTooLong,
}

/// Records one version and moves `head` to it. A new document may start at
/// any version from 1 (the boot backfill starts at the owner's current
/// version); after that any version above `head` is accepted, normally
/// `head + 1`. A gap means the owner's row moved without a version (an
/// operator's edit, or saves on an older binary): the save still succeeds,
/// and the head follows the owner's counter. The caller already
/// holds the write lock (its own owner write in the same transaction).
/// A [`DocError`] is returned before anything is written. Any other error
/// (a database failure) may leave part of the write in the transaction:
/// the caller must then roll back, not commit.
/// Kernel-internal: not re-exported through `sdk`.
pub async fn record_in(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    w: DocWrite<'_>,
) -> anyhow::Result<()> {
    let head = sqlite::head(&mut *conn, w.kind, w.id).await?;
    let follows = match head {
        None => w.version >= 1,
        Some(h) => w.version > h,
    };
    if !follows {
        return Err(DocError::OutOfOrder {
            kind: w.kind.to_owned(),
            id: w.id.to_owned(),
            head,
            version: w.version,
        }
        .into());
    }
    let at = to_db(ctx.clock.now());
    let row = sqlite::NewVersion {
        kind: w.kind,
        id: w.id,
        version: w.version,
        body: serde_json::to_string(w.body)?,
        ops: w.ops.map(serde_json::to_string).transpose()?,
        hash: crate::proposal::canonical_hash(w.body),
        author: &ctx.actor.sub,
        cause: ctx.cause.as_deref(),
        at: &at,
    };
    sqlite::insert_version(conn, head, &row).await
}

/// Deletes a document, its versions and its pins; returns the number of
/// versions deleted. Runs in the transaction that deletes the owner.
pub async fn erase_in(conn: &mut SqliteConnection, kind: &str, id: &str) -> anyhow::Result<u64> {
    sqlite::erase(conn, kind, id).await
}

/// Marks a stored version "keep this": retention never deletes it. Pinning
/// a pinned version replaces its label. A [`DocError`] is returned before
/// anything is written; after any other error the caller must roll back.
pub async fn pin_in(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    kind: &str,
    id: &str,
    version: i64,
    label: Option<&str>,
) -> anyhow::Result<()> {
    if label.is_some_and(|l| l.chars().count() > MAX_LABEL) {
        return Err(DocError::LabelTooLong.into());
    }
    if !sqlite::has_version(&mut *conn, kind, id, version).await? {
        return Err(DocError::NoSuchVersion {
            kind: kind.to_owned(),
            id: id.to_owned(),
            version,
        }
        .into());
    }
    let at = to_db(ctx.clock.now());
    sqlite::pin(conn, kind, id, version, label, &ctx.actor.sub, &at).await
}

/// Removes a pin; returns whether there was one.
pub async fn unpin_in(
    conn: &mut SqliteConnection,
    kind: &str,
    id: &str,
    version: i64,
) -> anyhow::Result<bool> {
    sqlite::unpin(conn, kind, id, version).await
}

/// Retention (S7-6): deletes every version that is not pinned, not among
/// within the last [`KEEP_NEWEST`] version numbers of its document, and at
/// least [`KEEP_DAYS`] old at `now`. Without gaps that is the newest
/// [`KEEP_NEWEST`] versions; after a gap it may be fewer. Returns the number
/// deleted. `head` is never touched: the newest version is always kept.
pub async fn prune(conn: &mut SqliteConnection, now: DateTime<Utc>) -> anyhow::Result<u64> {
    let cutoff = to_db(now - Duration::days(KEEP_DAYS));
    sqlite::prune(conn, &cutoff, KEEP_NEWEST).await
}

/// The document kind of a page: the page entity's type.
pub const PAGE: &str = "page";
/// The document kind of the theme settings group (its id is `"theme"`).
pub const THEME: &str = "settings:theme";

/// A document kind and the permissions its owner already checks: the
/// document commands use these, never a blanket `document:*`.
pub struct KindAccess {
    pub kind: &'static str,
    pub read: &'static str,
    pub write: &'static str,
}

/// Every kind the kernel knows. The theme's are the settings group's own
/// (`GET /api/settings/theme` checks `settings:read`; `settings.update`
/// and the theme routes check `settings:write`).
pub const KINDS: &[KindAccess] = &[
    KindAccess {
        kind: PAGE,
        read: "page:read",
        write: "page:write",
    },
    KindAccess {
        kind: THEME,
        read: "settings:read",
        write: "settings:write",
    },
];

/// The permissions of `kind`, or `None` for a kind the kernel does not know.
pub fn access(kind: &str) -> Option<&'static KindAccess> {
    KINDS.iter().find(|k| k.kind == kind)
}

/// The document kind of a settings group that keeps versions, or `None`.
/// Only the theme does; every other group is unversioned.
pub fn settings_kind(group: &str) -> Option<&'static str> {
    (group == "theme").then_some(THEME)
}

/// One starting version for every page and for the theme group that have a
/// row but no document yet (rows saved before stage 7): numbered with the
/// row's current version, body the stored value as it is. Idempotent: a
/// second run finds nothing to do. Runs once at boot, in one transaction,
/// as `ctx`'s actor. A row whose stored JSON does not parse is logged by
/// kind and id and skipped. Returns the number of versions written.
pub async fn backfill(pool: &SqlitePool, ctx: &Ctx) -> anyhow::Result<u64> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let mut rows = sqlite::unversioned_pages(&mut tx).await?;
    rows.extend(sqlite::unversioned_theme(&mut tx).await?);
    let mut n = 0;
    for (kind, id, version, text) in rows {
        // A row that does not parse is skipped (named, never shown): the
        // boot goes on, and its first good save starts its history.
        let Ok(body) = serde_json::from_str::<Value>(&text) else {
            tracing::warn!(kind, id = %id, "stored value does not parse; no starting version");
            continue;
        };
        let w = DocWrite {
            kind,
            id: &id,
            version,
            body: &body,
            ops: None,
        };
        record_in(&mut tx, ctx, w).await?;
        // The owner row predates document versioning, so there is no owner
        // event to cover this write. Keep the document row and its audit
        // evidence in this same transaction (K1), without copying the body.
        let hash = crate::proposal::canonical_hash(&body);
        let entity_id = format!("{kind}:{id}");
        eventlog::append(
            &mut tx,
            ctx,
            Some("document.backfill"),
            NewEvent {
                entity_type: "document",
                entity_id: &entity_id,
                event: "document.backfilled",
                before: None,
                after: Some(serde_json::json!({
                    "kind": kind,
                    "id": id,
                    "version": version,
                    "hash": hash,
                })),
                changed: None,
            },
        )
        .await?;
        n += 1;
    }
    tx.commit().await?;
    Ok(n)
}

/// Reads over the store. Writes go through the `*_in` functions only.
#[derive(Clone)]
pub struct Documents {
    pool: SqlitePool,
    #[allow(
        dead_code,
        reason = "kept for the retention sweep and the commands of later stage 7 tasks"
    )]
    clock: Arc<dyn Clock>,
}

impl Documents {
    pub fn new(pool: SqlitePool, clock: Arc<dyn Clock>) -> Documents {
        Documents { pool, clock }
    }

    /// The document's newest version, or `None` when it has none.
    pub async fn head(&self, kind: &str, id: &str) -> anyhow::Result<Option<i64>> {
        sqlite::head(&self.pool, kind, id).await
    }

    /// Versions newest first, older than `before` when given; at most
    /// [`MAX_HISTORY`].
    pub async fn history(
        &self,
        kind: &str,
        id: &str,
        before: Option<i64>,
        limit: u32,
    ) -> anyhow::Result<Vec<VersionMeta>> {
        sqlite::history(&self.pool, kind, id, before, limit.min(MAX_HISTORY)).await
    }

    /// One version with its body.
    pub async fn version(
        &self,
        kind: &str,
        id: &str,
        v: i64,
    ) -> anyhow::Result<Option<DocVersion>> {
        sqlite::version(&self.pool, kind, id, v).await
    }
}
