//! The outreach guard: the generic entity commands cannot forge or rewind
//! an outreach decision (final S4 review, I5).
//!
//! - A draft is *undecided* while its state is `draft` and it has no
//!   `outbox_id` and no `decided_at`. Through the generic commands a draft
//!   is created only undecided, edited only while it stays undecided (the
//!   founder edits the body in the form) and deleted only while undecided.
//! - The settings row is written only by `crm.outreach.settings_set`.
//!
//! The outreach commands may do more: right before their own `tx.create` or
//! `tx.update` they write a *seal* row ([`sealed`]), and the entity hook of
//! that same write consumes it. The seal table is not an entity and has no
//! command, so nothing outside these commands can write one. A seal lives
//! and dies inside one transaction: [`sealed`] fails the command if its
//! write left the seal unconsumed, and a rolled-back transaction takes the
//! seal with it.
//!
//! What a draft was before an update is kept in a module-owned side table
//! (`crm_outreach_draft_guard`), because an update hook sees only the new
//! data. A draft with no guard row counts as decided (fail closed); boot
//! backfills the row for drafts written before the guard existed. The
//! backfill is monotone: it adds rows and moves rows toward decided when the
//! data says decided, and never turns a decided draft back into an open one.

use karb_core::sdk::{CommandError, SqliteConnection, Value, anyhow, sqlx};

pub const SETUP: &str = "
    CREATE TABLE IF NOT EXISTS crm_outreach_seal (kind TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS crm_outreach_draft_guard (
        id TEXT PRIMARY KEY,
        undecided INTEGER NOT NULL
    );
    DELETE FROM crm_outreach_seal;
    INSERT INTO crm_outreach_draft_guard (id, undecided)
        SELECT id,
               COALESCE(json_extract(data, '$.state'), 'draft') = 'draft'
               AND json_extract(data, '$.outbox_id') IS NULL
               AND json_extract(data, '$.decided_at') IS NULL
        FROM crm_crm_outreach_draft WHERE true
        ON CONFLICT(id) DO UPDATE SET undecided = undecided AND excluded.undecided;";

/// What a seal lets through.
#[derive(Clone, Copy)]
pub(crate) enum Seal {
    Draft,
    Settings,
}

impl Seal {
    fn kind(self) -> &'static str {
        match self {
            Seal::Draft => "draft",
            Seal::Settings => "settings",
        }
    }
}

/// Writes a seal for the one `tx.create` / `tx.update` that follows; call
/// [`SealGuard::done`] after that write, which fails if it left the seal.
pub(crate) async fn sealed(
    conn: &mut SqliteConnection,
    seal: Seal,
) -> Result<SealGuard, CommandError> {
    sqlx::query("INSERT INTO crm_outreach_seal (kind) VALUES (?)")
        .bind(seal.kind())
        .execute(&mut *conn)
        .await
        .map_err(anyhow::Error::from)?;
    Ok(SealGuard)
}

/// Returned by [`sealed`]; [`SealGuard::done`] checks the seal was used.
#[must_use]
pub(crate) struct SealGuard;

impl SealGuard {
    pub(crate) async fn done(self, conn: &mut SqliteConnection) -> Result<(), CommandError> {
        let (left,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM crm_outreach_seal")
            .fetch_one(conn)
            .await
            .map_err(anyhow::Error::from)?;
        if left != 0 {
            return Err(CommandError::Other(anyhow::anyhow!(
                "outreach guard: a seal was left unused"
            )));
        }
        Ok(())
    }
}

/// Consumes one seal of `seal`'s kind; whether there was one.
async fn consume(conn: &mut SqliteConnection, seal: Seal) -> anyhow::Result<bool> {
    let n = sqlx::query(
        "DELETE FROM crm_outreach_seal WHERE rowid =
             (SELECT rowid FROM crm_outreach_seal WHERE kind = ? LIMIT 1)",
    )
    .bind(seal.kind())
    .execute(conn)
    .await?
    .rows_affected();
    Ok(n == 1)
}

fn undecided(data: &Value) -> bool {
    matches!(data["state"].as_str(), None | Some("draft"))
        && data["outbox_id"].is_null()
        && data["decided_at"].is_null()
}

async fn was_undecided(conn: &mut SqliteConnection, id: &str) -> anyhow::Result<bool> {
    let row: Option<(bool,)> =
        sqlx::query_as("SELECT undecided FROM crm_outreach_draft_guard WHERE id = ?")
            .bind(id)
            .fetch_optional(conn)
            .await?;
    Ok(row.is_some_and(|(u,)| u))
}

async fn remember(conn: &mut SqliteConnection, id: &str, data: &Value) -> anyhow::Result<()> {
    sqlx::query(
        "INSERT INTO crm_outreach_draft_guard (id, undecided) VALUES (?, ?)
         ON CONFLICT(id) DO UPDATE SET undecided = excluded.undecided",
    )
    .bind(id)
    .bind(undecided(data))
    .execute(conn)
    .await?;
    Ok(())
}

pub(crate) async fn draft_created(
    conn: &mut SqliteConnection,
    id: &str,
    data: &Value,
) -> anyhow::Result<()> {
    if !consume(conn, Seal::Draft).await? && !undecided(data) {
        anyhow::bail!(
            "outreach guard: a draft is created only undecided (state draft, no outbox_id, no decided_at)"
        );
    }
    remember(conn, id, data).await
}

pub(crate) async fn draft_updated(
    conn: &mut SqliteConnection,
    id: &str,
    data: &Value,
) -> anyhow::Result<()> {
    if !consume(conn, Seal::Draft).await? && !(was_undecided(conn, id).await? && undecided(data)) {
        anyhow::bail!(
            "outreach guard: only the outreach commands decide a draft, and a decided draft is not edited"
        );
    }
    remember(conn, id, data).await
}

pub(crate) async fn draft_deleted(conn: &mut SqliteConnection, id: &str) -> anyhow::Result<()> {
    if !consume(conn, Seal::Draft).await? && !was_undecided(conn, id).await? {
        anyhow::bail!("outreach guard: a decided draft is kept");
    }
    sqlx::query("DELETE FROM crm_outreach_draft_guard WHERE id = ?")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

pub(crate) async fn settings_written(conn: &mut SqliteConnection) -> anyhow::Result<()> {
    if !consume(conn, Seal::Settings).await? {
        anyhow::bail!(
            "outreach guard: the outreach settings are written only by crm.outreach.settings_set"
        );
    }
    Ok(())
}
