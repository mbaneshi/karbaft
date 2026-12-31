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
//! A follow-up draft (its `reason` starts with
//! [`FOLLOWUP_REASON`](crate::pulse::FOLLOWUP_REASON)) is what the pulse's
//! `max_followups` counts, so the generic commands cannot lower the count:
//! they cannot create a draft carrying the marker, change the `reason` of a
//! follow-up (its body stays editable) or delete one. Only the pulse
//! (sealed create) and `crm.outreach.reject` (sealed update) write the
//! marker; `crm.outreach.erase` (sealed delete) still removes one. Nor can
//! they move a follow-up to another opportunity, which would lower the first
//! one's count: its opportunity is pinned in `crm_outreach_followup_opportunity`
//! when it is written (and by the boot backfill, which only adds pins and never
//! moves one). A follow-up with no pin is not edited (fail closed) until boot
//! fills it. Its contact and channel are not pinned: they do not change any
//! opportunity's count.
//!
//! A referral ask (S6; its `reason` starts with
//! [`REFERRAL_REASON`](crate::pulse::REFERRAL_REASON)) is a pulse draft too,
//! so it gets the same treatment through the same side tables (they hold
//! every *marked* draft, not only follow-ups): the generic commands cannot
//! create one, turn a draft into one, change its reason, move it or delete
//! it. It is never counted toward `max_followups` (that count reads the
//! follow-up marker only); one ask per opportunity is held by the referral
//! draft itself, which this guard keeps from being deleted, retagged or
//! moved (the pulse refuses with `already_asked` when one exists, in any
//! state). The opportunity's `referral_asked_at` is only a fast filter.
//!
//! What a draft was before an update is kept in a module-owned side table
//! (`crm_outreach_draft_guard`), because an update hook sees only the new
//! data. A draft with no guard row counts as decided (fail closed); boot
//! backfills the row for drafts written before the guard existed. The
//! backfill is monotone: it adds rows and moves rows toward decided when the
//! data says decided, and never turns a decided draft back into an open one.

use crate::OutreachDraft;
use karb_core::sdk::{
    Column, CommandError, Entity, SideTable, SqliteConnection, Value, anyhow, sqlx,
};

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
        ON CONFLICT(id) DO UPDATE SET undecided = undecided AND excluded.undecided;
    CREATE TABLE IF NOT EXISTS crm_outreach_followup (
        id TEXT PRIMARY KEY,
        reason TEXT NOT NULL
    );
    INSERT INTO crm_outreach_followup (id, reason)
        SELECT id, json_extract(data, '$.reason') FROM crm_crm_outreach_draft
        WHERE instr(COALESCE(json_extract(data, '$.reason'), ''), 'پیگیری خودکار') = 1
           OR instr(COALESCE(json_extract(data, '$.reason'), ''), 'درخواست معرفی') = 1
        ON CONFLICT(id) DO UPDATE SET reason = excluded.reason;
    CREATE TABLE IF NOT EXISTS crm_outreach_followup_opportunity (
        id TEXT PRIMARY KEY,
        opportunity TEXT NOT NULL
    );
    INSERT INTO crm_outreach_followup_opportunity (id, opportunity)
        SELECT id, json_extract(data, '$.opportunity') FROM crm_crm_outreach_draft
        WHERE (instr(COALESCE(json_extract(data, '$.reason'), ''), 'پیگیری خودکار') = 1
               OR instr(COALESCE(json_extract(data, '$.reason'), ''), 'درخواست معرفی') = 1)
          AND json_extract(data, '$.opportunity') IS NOT NULL
        ON CONFLICT(id) DO NOTHING;";

/// The pinned opportunity of a marked draft. [`SETUP`] makes the table first.
pub(crate) fn followup_opportunity_table() -> SideTable {
    SideTable::new("crm_outreach_followup_opportunity")
        .key("id", Column::Id)
        .required("opportunity", Column::Id)
        .goes_with(OutreachDraft::TYPE)
}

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

/// The reason of a draft only the pulse writes (a follow-up or a referral ask).
fn marked(data: &Value) -> Option<&str> {
    data["reason"]
        .as_str()
        .filter(|r| crate::pulse::MARKERS.iter().any(|m| r.starts_with(m)))
}

/// The stored reason of a marked draft; `None` for any other draft.
async fn followup_reason(conn: &mut SqliteConnection, id: &str) -> anyhow::Result<Option<String>> {
    Ok(
        sqlx::query_as::<_, (String,)>("SELECT reason FROM crm_outreach_followup WHERE id = ?")
            .bind(id)
            .fetch_optional(conn)
            .await?
            .map(|(r,)| r),
    )
}

async fn remember_followup(
    conn: &mut SqliteConnection,
    id: &str,
    data: &Value,
) -> anyhow::Result<()> {
    if let Some(reason) = marked(data) {
        sqlx::query(
            "INSERT INTO crm_outreach_followup (id, reason) VALUES (?, ?)
             ON CONFLICT(id) DO UPDATE SET reason = excluded.reason",
        )
        .bind(id)
        .bind(reason)
        .execute(&mut *conn)
        .await?;
        if let Some(opportunity) = data["opportunity"].as_str() {
            sqlx::query(
                "INSERT INTO crm_outreach_followup_opportunity (id, opportunity) VALUES (?, ?)
                 ON CONFLICT(id) DO NOTHING",
            )
            .bind(id)
            .bind(opportunity)
            .execute(conn)
            .await?;
        }
    }
    Ok(())
}

/// The pinned opportunity of a follow-up draft, if it has one.
async fn followup_opportunity(
    conn: &mut SqliteConnection,
    id: &str,
) -> anyhow::Result<Option<String>> {
    Ok(sqlx::query_as::<_, (String,)>(
        "SELECT opportunity FROM crm_outreach_followup_opportunity WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(conn)
    .await?
    .map(|(o,)| o))
}

pub(crate) async fn draft_created(
    conn: &mut SqliteConnection,
    id: &str,
    data: &Value,
) -> anyhow::Result<()> {
    let sealed = consume(conn, Seal::Draft).await?;
    if !sealed && !undecided(data) {
        anyhow::bail!(
            "outreach guard: a draft is created only undecided (state draft, no outbox_id, no decided_at)"
        );
    }
    if !sealed && marked(data).is_some() {
        anyhow::bail!("outreach guard: only the pulse writes a follow-up or referral draft");
    }
    remember_followup(conn, id, data).await?;
    remember(conn, id, data).await
}

pub(crate) async fn draft_updated(
    conn: &mut SqliteConnection,
    id: &str,
    data: &Value,
) -> anyhow::Result<()> {
    let sealed = consume(conn, Seal::Draft).await?;
    if !sealed && !(was_undecided(conn, id).await? && undecided(data)) {
        anyhow::bail!(
            "outreach guard: only the outreach commands decide a draft, and a decided draft is not edited"
        );
    }
    if !sealed {
        let stored = followup_reason(conn, id).await?;
        let given = data["reason"].as_str().unwrap_or("");
        let changed = stored.as_deref().is_some_and(|r| r != given);
        if changed || (stored.is_none() && marked(data).is_some()) {
            anyhow::bail!("outreach guard: the reason of a follow-up draft is kept");
        }
        if stored.is_some() {
            let pinned = followup_opportunity(conn, id).await?;
            if pinned.as_deref() != Some(data["opportunity"].as_str().unwrap_or("")) {
                anyhow::bail!("outreach guard: the opportunity of a follow-up draft is kept");
            }
        }
    }
    remember_followup(conn, id, data).await?;
    remember(conn, id, data).await
}

pub(crate) async fn draft_deleted(conn: &mut SqliteConnection, id: &str) -> anyhow::Result<()> {
    let sealed = consume(conn, Seal::Draft).await?;
    if !sealed && !was_undecided(conn, id).await? {
        anyhow::bail!("outreach guard: a decided draft is kept");
    }
    if !sealed && followup_reason(conn, id).await?.is_some() {
        anyhow::bail!("outreach guard: a follow-up draft is kept");
    }
    // By hand, not by `goes_with`: the kernel takes side rows away before this
    // hook runs, and the two refusals above read these two tables.
    for sql in [
        "DELETE FROM crm_outreach_draft_guard WHERE id = ?",
        "DELETE FROM crm_outreach_followup WHERE id = ?",
    ] {
        sqlx::query(sql).bind(id).execute(&mut *conn).await?;
    }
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

#[cfg(test)]
mod tests {
    #[test]
    fn the_backfill_uses_the_markers() {
        for m in crate::pulse::MARKERS {
            assert_eq!(super::SETUP.matches(&format!("'{m}'")).count(), 2, "{m}");
        }
    }
}
