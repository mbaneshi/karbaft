//! The outreach guard: the generic entity commands cannot forge or rewind
//! an outreach decision (final S4 review, I5).
//!
//! - A draft is *undecided* while its state is `draft` and it has no
//!   `outbox_id` and no `decided_at`. Through the generic commands a draft
//!   is created only undecided, edited only while it stays undecided (the
//!   founder edits the body in the form) and deleted only while undecided.
//! - The settings row is written only by `crm.outreach.settings_set`: the
//!   hook asks which command the write belongs to.
//!
//! Every other write of a draft belongs to one of the commands in
//! [`DECIDES`]; the kernel gives the hook the name of the command that runs.
//! A command missing there is refused, so a new one that writes drafts is
//! added on purpose.
//!
//! A follow-up draft (its `reason` starts with
//! [`FOLLOWUP_REASON`](crate::pulse::FOLLOWUP_REASON)) is what the pulse's
//! `max_followups` counts, so the generic commands cannot lower the count:
//! they cannot create a draft carrying the marker, change the `reason` of a
//! follow-up (its body stays editable) or delete one. Only the pulse
//! and `crm.outreach.reject` write the marker; `crm.outreach.erase` still
//! removes one. Nor can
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
//! Two side tables hold what a hook can't see. `crm_outreach_draft_guard`:
//! whether the draft was still undecided. A draft with no row counts as
//! decided (fail closed); boot adds the row for drafts written before the guard
//! existed. That backfill is monotone: it moves rows toward decided when the
//! data says decided, and never turns a decided draft back into an open one.
//! `crm_outreach_followup_opportunity`: the pin of a marked draft, which also
//! says that it is marked once the draft itself is gone. Whether a reason is
//! still the same, the hook asks the record as it was before the update.
//!
//! Two tables are only there for the version before: `crm_outreach_seal`,
//! never written now, and `crm_outreach_followup`, a copy of the marked reasons,
//! which that version fills itself when it starts. Rows left in the copy go
//! with their draft.

use crate::OutreachDraft;
use crate::assess::SetNextStep;
use crate::outreach::{
    ApproveOutreach, DraftOutreach, EraseOutreach, MarkSentOutreach, ReconcileOutreach,
    RejectOutreach, SetOutreachSettings,
};
use crate::prospect::{FileProspect, ImportProspects};
use crate::pulse::PulseRun;
use crate::referral::ReferralAsk;
use karb_core::sdk::{Column, Command, Entity, Find, RecordHook, SideTable, Value, anyhow, json};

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

/// Whether a draft was undecided when it was last written. [`SETUP`] makes the
/// table first, here and below.
pub(crate) fn draft_guard() -> SideTable {
    SideTable::new("crm_outreach_draft_guard")
        .key("id", Column::Id)
        .required("undecided", Column::Flag)
        .kept_for_ever(
            "not for ever: the hook of a deleted draft must read the row to refuse, \
             and then drops it; `goes_with` would take it away before",
        )
}

/// The pinned opportunity of a marked draft.
pub(crate) fn pins() -> SideTable {
    SideTable::new("crm_outreach_followup_opportunity")
        .key("id", Column::Id)
        .required("opportunity", Column::Id)
        .kept_for_ever("not for ever: like the guard's row, the hook reads it, then drops it")
}

/// The copies of marked reasons that an earlier version left. Never written:
/// declared so that they go with their draft.
pub(crate) fn old_reasons() -> SideTable {
    SideTable::new("crm_outreach_followup")
        .key("id", Column::Id)
        .required("reason", Column::Word(&[]))
        .goes_with(OutreachDraft::TYPE)
}

/// The commands whose writes of a draft the guard lets through. All of crm's
/// own, and none of the generic ones.
const DECIDES: [&str; 11] = [
    DraftOutreach::NAME,
    ApproveOutreach::NAME,
    RejectOutreach::NAME,
    MarkSentOutreach::NAME,
    EraseOutreach::NAME,
    ReconcileOutreach::NAME,
    PulseRun::NAME,
    ReferralAsk::NAME,
    SetNextStep::NAME,
    FileProspect::NAME,
    ImportProspects::NAME,
];

fn ours(hook: &RecordHook<'_>) -> bool {
    DECIDES.contains(&hook.command())
}

fn undecided(data: &Value) -> bool {
    matches!(data["state"].as_str(), None | Some("draft"))
        && data["outbox_id"].is_null()
        && data["decided_at"].is_null()
}

async fn was_undecided(hook: &mut RecordHook<'_>, id: &str) -> anyhow::Result<bool> {
    let row = hook.row(&draft_guard(), id).await?;
    Ok(row.is_some_and(|r| r["undecided"] == true))
}

/// The reason of a draft only the pulse writes (a follow-up or a referral ask).
fn marked(data: &Value) -> Option<&str> {
    data["reason"]
        .as_str()
        .filter(|r| crate::pulse::MARKERS.iter().any(|m| r.starts_with(m)))
}

/// Writes down what the next hook of this draft will ask.
async fn remember(hook: &mut RecordHook<'_>, id: &str, data: &Value) -> anyhow::Result<()> {
    if marked(data).is_some()
        && let Some(opportunity) = data["opportunity"].as_str()
    {
        // A pin that is there stays: it never moves.
        let pin = [("opportunity", json!(opportunity))];
        hook.add_row(&pins(), id, &pin).await?;
    }
    let now = [("undecided", json!(undecided(data)))];
    let written = hook.set_row(&draft_guard(), id, &now).await?
        || hook.add_row(&draft_guard(), id, &now).await?;
    anyhow::ensure!(written, "outreach guard: a draft's row was not written");
    Ok(())
}

pub(crate) async fn draft_created(
    hook: &mut RecordHook<'_>,
    id: &str,
    data: &Value,
) -> anyhow::Result<()> {
    if !ours(hook) && !undecided(data) {
        anyhow::bail!(
            "outreach guard: a draft is created only undecided (state draft, no outbox_id, no decided_at)"
        );
    }
    if !ours(hook) && marked(data).is_some() {
        anyhow::bail!("outreach guard: only the pulse writes a follow-up or referral draft");
    }
    remember(hook, id, data).await
}

pub(crate) async fn draft_updated(
    hook: &mut RecordHook<'_>,
    id: &str,
    data: &Value,
) -> anyhow::Result<()> {
    if !ours(hook) {
        if !(was_undecided(hook, id).await? && undecided(data)) {
            anyhow::bail!(
                "outreach guard: only the outreach commands decide a draft, and a decided draft is not edited"
            );
        }
        let Some(before) = hook.before() else {
            anyhow::bail!("outreach guard: an update without the draft as it was");
        };
        let was_marked = marked(before).is_some();
        let same = before["reason"].as_str().unwrap_or("") == data["reason"].as_str().unwrap_or("");
        if (was_marked || marked(data).is_some()) && !same {
            anyhow::bail!("outreach guard: the reason of a follow-up draft is kept");
        }
        if was_marked {
            let pin = hook.row(&pins(), id).await?;
            if pin.is_none_or(|p| p["opportunity"] != data["opportunity"]) {
                anyhow::bail!("outreach guard: the opportunity of a follow-up draft is kept");
            }
        }
    }
    remember(hook, id, data).await
}

pub(crate) async fn draft_deleted(hook: &mut RecordHook<'_>, id: &str) -> anyhow::Result<()> {
    if !ours(hook) {
        if !was_undecided(hook, id).await? {
            anyhow::bail!("outreach guard: a decided draft is kept");
        }
        if hook.row(&pins(), id).await?.is_some() {
            anyhow::bail!("outreach guard: a follow-up draft is kept");
        }
    }
    let own = Find::all().eq("id", id);
    hook.drop_rows(&draft_guard(), &own).await?;
    hook.drop_rows(&pins(), &own).await?;
    Ok(())
}

/// The settings are made, changed and deleted by one command alone.
pub(crate) fn settings_written(hook: &RecordHook<'_>) -> anyhow::Result<()> {
    anyhow::ensure!(
        hook.command() == SetOutreachSettings::NAME,
        "outreach guard: the outreach settings are written only by crm.outreach.settings_set"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_backfill_uses_the_markers() {
        for m in crate::pulse::MARKERS {
            assert_eq!(super::SETUP.matches(&format!("'{m}'")).count(), 1, "{m}");
        }
    }
}
