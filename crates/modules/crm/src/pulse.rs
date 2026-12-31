//! `crm.pulse.run` (S5, spec §5.3 and §5.4): the periodic system task that
//! keeps the sales pipeline moving. It never sends and never approves: a due
//! follow-up becomes a `draft` that waits in the queue for the founder, and
//! an open opportunity with no recent activity is flagged `stale`.
//!
//! Everything happens in one write transaction. A follow-up is drafted on
//! the channel and contact of the opportunity's latest decided outreach, from
//! the one shared follow-up asset, and the opportunity's `next_follow_up`
//! moves `recontact_days` (at least one day) past the tick. A skipped
//! opportunity is not moved: it is retried on the next tick and stays in
//! today's follow-up list. Sender limits are not checked here; they apply at
//! approval. The log line carries counts only, never a name, number or body.
//!
//! The referral ask of a won deal (S6) is not part of the tick: it runs
//! from a subscription on the opportunity's events (`referral.rs`) and
//! shares [`draft_one`] with the follow-ups here.
//!
//! One bad row does not stop the tick (#566): a row whose opportunity,
//! business, contact or last outreach is gone or cannot be read, or whose
//! write-back the schema refuses, is skipped as `unreadable_row` and the
//! rest still run. An opportunity whose stored data is not JSON at all is
//! no candidate and is counted once per tick, also as
//! `unreadable_row` (#582). Each row's writes sit in a savepoint, so a row skipped
//! halfway (a draft made, then its stamp refused) leaves nothing behind. A
//! database error still fails, and rolls back, the whole tick.

use crate::outreach::{create_draft, no_visitors, other, usable_asset};
use crate::rows::{self, text_or};
use crate::said_no::business_said_no;
use crate::{
    Activity, Business, Channel, Contact, Opportunity, OutreachDraft, OutreachSettings,
    load_settings,
};
use chrono::{DateTime, Duration, Utc};
use karb_core::sdk::to_db;
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Entity, Find, Records, Tx, Value, async_trait,
    country_in, json, sqlx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The `reason` of a draft the pulse writes; `max_followups` counts the
/// drafts whose reason starts with it.
pub const FOLLOWUP_REASON: &str = "پیگیری خودکار";
/// The `reason` of a referral ask the pulse writes on a won deal; at most
/// one per opportunity (`referral_asked_at`), never counted as a follow-up.
pub const REFERRAL_REASON: &str = "درخواست معرفی";
/// The reasons only the pulse writes (and reject keeps as a prefix).
pub(crate) const MARKERS: [&str; 2] = [FOLLOWUP_REASON, REFERRAL_REASON];
/// Follow-up drafts written per tick; the rest wait for the next tick.
const BATCH: u32 = 20;
/// Opportunities read per tick: a bound on one tick's work, not a rule.
const SCAN: usize = 5000;
/// Stages still worked on; a paid or lost deal is never followed up.
const OPEN: [&str; 10] = crate::OPEN_STAGES;

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PulseInput {}

#[derive(Debug, Default, Serialize, JsonSchema)]
pub struct PulseOut {
    /// False when the pulse is off (`pulse_enabled`): nothing was read or written.
    pub ran: bool,
    /// Follow-up drafts written by this tick.
    pub drafted: u32,
    /// Due opportunities not drafted, rows the stale pass could not write
    /// back and opportunities whose stored data is not JSON
    /// (`unreadable_row`), by reason.
    pub skipped: BTreeMap<String, u32>,
    pub stale_marked: u32,
    pub stale_cleared: u32,
}

pub struct PulseRun {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for PulseRun {
    const NAME: &'static str = "crm.pulse.run";
    const DESCRIPTION: &'static str = "System only: drafts the due follow-ups of open sales opportunities (never sends; each draft waits for the founder's approval), drafts one referral ask per won deal once the wait after closing has passed, and flags opportunities with no recent activity as stale. Does nothing while the pulse is off in the outreach settings.";
    const PERMISSION: &'static str = "crm:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = PulseInput;
    type Output = PulseOut;

    async fn execute(&self, ctx: &Ctx, _input: PulseInput) -> Result<PulseOut, CommandError> {
        no_visitors(ctx, Self::NAME)?;
        let now = ctx.clock.now();
        let mut tx = self.db.write(Self::NAME).await?;
        let settings = load_settings(tx.conn()).await?;
        if !settings.pulse_enabled {
            // Dropped, not committed: an off pulse writes nothing.
            return Ok(PulseOut::default());
        }
        let mut out = PulseOut {
            ran: true,
            ..PulseOut::default()
        };
        let mut all = deals(&mut tx).await?;
        follow_ups(&mut tx, ctx, &settings, now, &all, &mut out).await?;
        // Only a draft moves its deal.
        if out.drafted > 0 {
            all = deals(&mut tx).await?;
        }
        stale(&mut tx, ctx, &settings, now, all, &mut out).await?;
        // A tick that kept no write is dropped, not committed: there is
        // nothing to keep. Committing it would trip the kernel's
        // no-unlogged-change check (K1) when a rolled-back row had inserted
        // a seal but its create was refused, since `total_changes()` still
        // counts that insert and no event was counted.
        if out.drafted + out.stale_marked + out.stale_cleared > 0 {
            tx.commit().await?;
            tracing::info!(
                drafted = out.drafted,
                skipped = ?out.skipped,
                stale_marked = out.stale_marked,
                stale_cleared = out.stale_cleared,
                "crm pulse"
            );
        }
        // The one signal that a row needs a person (#566): counts only, and
        // never for the ordinary skip codes.
        if let Some(n) = out.skipped.get(UNREADABLE).copied().filter(|n| *n > 0) {
            tracing::warn!(unreadable_row = n, "crm pulse skipped unreadable rows");
        }
        Ok(out)
    }
}

/// Every opportunity by id, whole rows. Filtered here and not by `Find`: a
/// condition on a field reads each row with `json_extract`, which raises an
/// error on a row that is not JSON and would fail the whole tick (#582).
/// Such a row comes with `data: null`.
async fn deals(tx: &mut Tx) -> Result<Vec<Value>, CommandError> {
    let by_id = Find::all().order_by("id");
    tx.records().find(Opportunity::TYPE, &by_id).await
}

/// Whether a deal's stage is still worked on.
fn is_open(deal: &Value) -> bool {
    match &deal["stage"] {
        Value::Null => true, // `discovered`
        stage => stage.as_str().is_some_and(|s| OPEN.contains(&s)),
    }
}

/// Drafts the due follow-ups, oldest due first, at most [`BATCH`], and counts
/// the opportunities whose stored data is not JSON at all (#582), once per
/// tick, as `unreadable_row`: they are no candidates, the count keeps them
/// visible.
async fn follow_ups(
    tx: &mut Tx,
    ctx: &Ctx,
    settings: &OutreachSettings,
    now: DateTime<Utc>,
    all: &[Value],
    out: &mut PulseOut,
) -> Result<(), CommandError> {
    let mut waiting = Vec::new();
    for row in all {
        let deal = &row["data"];
        if deal.is_null() {
            skip(out, UNREADABLE);
        } else if is_open(deal) {
            let at = text_or(&deal["next_follow_up"], "")?;
            if !at.is_empty() {
                let id = row["id"].as_str().unwrap_or_default();
                waiting.push((id.to_owned(), at));
            }
        }
    }
    // "Due" is decided on parsed instants, never on the stored strings.
    let mut due = Vec::new();
    for (id, at) in waiting.into_iter().take(SCAN) {
        match at.parse::<DateTime<Utc>>() {
            Ok(at) if at <= now => due.push((at, id)),
            Ok(_) => {}
            Err(_) => skip(out, "unreadable_date"),
        }
    }
    due.sort();
    for (_, id) in due {
        if out.drafted >= BATCH {
            break;
        }
        savepoint(tx).await?;
        let row = follow_up_row(tx, ctx, settings, now, &id).await;
        match settle(tx, row).await? {
            Ok(()) => out.drafted += 1,
            Err(code) => skip(out, &code),
        }
    }
    Ok(())
}

/// One due follow-up: the draft, then `next_follow_up` moved
/// `recontact_days` (at least one day) past the tick.
async fn follow_up_row(
    tx: &mut Tx,
    ctx: &Ctx,
    settings: &OutreachSettings,
    now: DateTime<Utc>,
    id: &str,
) -> Result<(), RowErr> {
    draft_one(tx, ctx, settings, id, Kind::FollowUp).await?;
    let (mut opp, version) = row(&mut tx.records(), Opportunity::TYPE, id).await?;
    let days = i64::from(settings.recontact_days.max(1));
    opp["next_follow_up"] = json!(to_db(now + Duration::days(days)));
    tx.update(ctx, Opportunity::TYPE, id, opp, version)
        .await
        .map_err(refused_write)?;
    Ok(())
}

/// The skip code of a row the pulse cannot read or write back.
pub(crate) const UNREADABLE: &str = "unreadable_row";

/// Why one row is not done: a skip code (the tick goes on), or a failure
/// that fails the whole tick (a database error).
pub(crate) enum RowErr {
    Skip(String),
    Fail(CommandError),
}

impl From<CommandError> for RowErr {
    fn from(e: CommandError) -> Self {
        RowErr::Fail(e)
    }
}

fn unreadable<E>(_: E) -> RowErr {
    RowErr::Skip(UNREADABLE.to_owned())
}

/// A write the row itself made impossible (the schema or a reference
/// refuses it, the row is gone) skips the row; anything else fails the tick.
pub(crate) fn refused_write(e: CommandError) -> RowErr {
    match e {
        CommandError::Invalid(_)
        | CommandError::EntityNotFound
        | CommandError::EntityReferenced { .. } => unreadable(()),
        e => RowErr::Fail(e),
    }
}

/// One row's `(data, version)` by id, `None` when it is gone. Stored data
/// that is not JSON is `unreadable_row`; a database error fails the tick.
pub(crate) async fn row_opt(
    records: &mut Records<'_>,
    type_: &str,
    id: &str,
) -> Result<Option<(Value, i64)>, RowErr> {
    let Some(mut row) = records.get(type_, id).await? else {
        return Ok(None);
    };
    let version = row["version"].as_i64().unwrap_or_default();
    let data = rows::data(&mut row).map_err(unreadable)?;
    Ok(Some((data, version)))
}

/// [`row_opt`] for a row that should be there: gone is `unreadable_row`.
pub(crate) async fn row(
    records: &mut Records<'_>,
    type_: &str,
    id: &str,
) -> Result<(Value, i64), RowErr> {
    let found = row_opt(records, type_, id).await?;
    found.ok_or_else(|| unreadable(()))
}

/// Stored data as `T`, else `unreadable_row`.
fn read<T: serde::de::DeserializeOwned>(data: &Value) -> Result<T, RowErr> {
    serde_json::from_value(data.clone()).map_err(unreadable)
}

/// Opens the savepoint that holds one row's writes; [`settle`] closes it.
pub(crate) async fn savepoint(tx: &mut Tx) -> Result<(), CommandError> {
    exec(tx, "SAVEPOINT crm_pulse_row").await
}

/// Closes the row's savepoint: kept when the row went through, rolled back
/// when it was skipped, so a skipped row leaves nothing. A failure returns
/// at once: the caller drops the `Tx`, which rolls back the whole tick.
/// A rolled-back create still leaves its in-memory `Tx` `emitted` entry (a
/// bus event after commit); nothing in production subscribes, and dropping
/// it would need a kernel change.
pub(crate) async fn settle(
    tx: &mut Tx,
    row: Result<(), RowErr>,
) -> Result<Result<(), String>, CommandError> {
    match row {
        Ok(()) => {
            exec(tx, "RELEASE crm_pulse_row").await?;
            Ok(Ok(()))
        }
        Err(RowErr::Skip(code)) => {
            exec(tx, "ROLLBACK TO crm_pulse_row").await?;
            exec(tx, "RELEASE crm_pulse_row").await?;
            Ok(Err(code))
        }
        Err(RowErr::Fail(e)) => Err(e),
    }
}

async fn exec(tx: &mut Tx, sql: &'static str) -> Result<(), CommandError> {
    sqlx::query(sql).execute(tx.conn()).await.map_err(other)?;
    Ok(())
}

/// `OutreachDraft.reason`'s schema maximum, in characters.
const MAX_REASON_CHARS: usize = 300;

/// The reason a rejected draft keeps: a follow-up or referral ask stays
/// marked (the founder's reason after the marker, cut to fit), so
/// `max_followups` still counts a follow-up and the guard still keeps both.
pub(crate) fn keep_followup_marker(before: &str, given: String) -> String {
    let Some(marker) = MARKERS.into_iter().find(|m| before.starts_with(m)) else {
        return given;
    };
    let given = given.trim();
    if given.is_empty() {
        return marker.to_owned();
    }
    let prefix = format!("{marker}: ");
    let room = MAX_REASON_CHARS - prefix.chars().count();
    format!("{prefix}{}", given.chars().take(room).collect::<String>())
}

fn skip(out: &mut PulseOut, reason: &str) {
    *out.skipped.entry(reason.to_owned()).or_default() += 1;
}

/// What [`draft_one`] writes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    FollowUp,
    Referral,
}

/// What the pulse asks of every draft of a deal.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Drafted {
    state: Value,
    reason: Value,
}

async fn drafts_of(
    records: &mut Records<'_>,
    opportunity: &str,
) -> Result<Vec<Drafted>, CommandError> {
    let of_deal = Find::all().eq("opportunity", opportunity);
    rows::typed(records, OutreachDraft::TYPE, &of_deal).await
}

/// How many of the deal's drafts, in any state, have a reason starting with `tag`.
async fn drafts_tagged(tx: &mut Tx, opportunity: &str, tag: &str) -> Result<usize, RowErr> {
    let drafts = drafts_of(&mut tx.records(), opportunity).await?;
    let tagged = |d: &&Drafted| d.reason.as_str().is_some_and(|r| r.starts_with(tag));
    Ok(drafts.iter().filter(tagged).count())
}

/// One due opportunity: a follow-up or referral draft, or the reason there
/// is none. Both inherit the channel and contact of the latest decided
/// outreach; only a follow-up is held to `max_followups`.
pub(crate) async fn draft_one(
    tx: &mut Tx,
    ctx: &Ctx,
    settings: &OutreachSettings,
    id: &str,
    kind: Kind,
) -> Result<(), RowErr> {
    let no = |code: &str| Err(RowErr::Skip(code.to_owned()));
    // One ask per opportunity. `referral_asked_at` is only a fast filter: a
    // generic edit or a revision restore can empty it. The referral draft
    // itself (any state; reject keeps the marker first) cannot be deleted,
    // moved or retagged by a generic write, so it is the record.
    if kind == Kind::Referral {
        let asked = drafts_tagged(tx, id, REFERRAL_REASON).await?;
        if asked > 0 {
            return no("already_asked");
        }
    }
    let (opp, _) = row(&mut tx.records(), Opportunity::TYPE, id).await?;
    let biz_id = opp["business"].as_str().unwrap_or("");
    // An unreadable business is reported as such, before anything else.
    read::<Business>(&row(&mut tx.records(), Business::TYPE, biz_id).await?.0)?;
    if business_said_no(tx.conn(), biz_id).await? {
        return no("dnc");
    }
    if open_draft(&mut tx.records(), id).await? {
        return no("open_draft");
    }
    // The channel and contact of the latest decided outreach: a follow-up
    // never opens a cold channel.
    let newest = Find::all()
        .eq("opportunity", id)
        .order_by("decided_at")
        .descending();
    let drafts = tx
        .records()
        .find_as::<Value>(OutreachDraft::TYPE, &newest)
        .await?;
    let decided = |d: &Value| {
        let state = d["state"].as_str();
        state.is_some_and(|s| ["sent", "sent_manual", "approved", "queued"].contains(&s))
    };
    let mut latest = None;
    for draft in drafts {
        let draft = draft.map_err(unreadable)?;
        if decided(&draft) {
            latest = Some(draft);
            break;
        }
    }
    let Some(latest) = latest else {
        return no("no_prior_outreach");
    };
    let latest: OutreachDraft = read(&latest)?;
    // Rejected follow-ups count too (reject keeps the marker first): the
    // cap is on nagging, not on sends. Referral asks are not counted, and a
    // referral ask is not held to it.
    if kind == Kind::FollowUp {
        let sent = drafts_tagged(tx, id, FOLLOWUP_REASON).await?;
        if sent >= settings.max_followups as usize {
            return no("max_followups");
        }
    }
    let contact: Option<Contact> = match &latest.contact {
        Some(cid) => match row_opt(&mut tx.records(), Contact::TYPE, cid).await? {
            Some((c, _)) => Some(read(&c)?),
            None => return no("contact_missing"),
        },
        None => None,
    };
    if contact.as_ref().is_some_and(|c| c.do_not_contact) {
        return no("dnc");
    }
    let (tag, missing, reason) = match kind {
        Kind::FollowUp => (
            settings.followup_asset_tag.trim(),
            "followup_asset_missing",
            FOLLOWUP_REASON,
        ),
        Kind::Referral => (
            settings.referral_asset_tag.trim(),
            "referral_asset_missing",
            REFERRAL_REASON,
        ),
    };
    if tag.is_empty() || usable_asset(tx.conn(), tag).await?.is_none() {
        return no(missing);
    }
    // A contact who has since lost the number or id of the channel: no
    // draft that approval could only refuse.
    if let Err(code) = Channel::from(latest.channel).recipient_in(
        contact.as_ref(),
        country_in(tx.conn()).await.map_err(CommandError::Other)?,
    ) {
        return no(code);
    }
    let made = create_draft(
        tx,
        ctx,
        id,
        tag,
        latest.channel,
        latest.contact,
        reason,
        None,
    )
    .await
    .map_err(refused_write)?;
    match made["refused"].as_str() {
        Some(code) => no(code),
        None => Ok(()),
    }
}

/// Whether the opportunity has a draft still waiting (`draft`, `approved`
/// or `queued`).
async fn open_draft(records: &mut Records<'_>, opportunity: &str) -> Result<bool, CommandError> {
    // A draft without a state is a `draft`.
    let open = |d: &Drafted| {
        let state = d.state.as_str();
        d.state.is_null() || state.is_some_and(|s| ["draft", "approved", "queued"].contains(&s))
    };
    Ok(drafts_of(records, opportunity).await?.iter().any(open))
}

/// Sets or clears `stale`, only where it changes. Stale: an open stage, no
/// open draft and no activity for `stale_days` (the row's creation counts
/// when there is none). Any other opportunity is not stale.
async fn stale(
    tx: &mut Tx,
    ctx: &Ctx,
    settings: &OutreachSettings,
    now: DateTime<Utc>,
    all: Vec<Value>,
    out: &mut PulseOut,
) -> Result<(), CommandError> {
    let cutoff = now - Duration::days(i64::from(settings.stale_days.max(1)));
    let candidates = all.into_iter().filter(|row| {
        let (deal, stale) = (&row["data"], &row["data"]["stale"]);
        !deal.is_null() && (is_open(deal) || *stale == true || *stale == 1)
    });
    for mut row in candidates.take(SCAN) {
        let mut opp = row["data"].take();
        let id = row["id"].as_str().unwrap_or_default();
        let created_at = row["created_at"].as_str().unwrap_or_default();
        let version = row["version"].as_i64().unwrap_or_default();
        let open = is_open(&opp);
        let want = open
            && !open_draft(&mut tx.records(), id).await?
            && last_activity(&mut tx.records(), id, created_at)
                .await?
                .is_some_and(|at| at < cutoff);
        if opp["stale"].as_bool().unwrap_or(false) == want {
            continue;
        }
        opp["stale"] = json!(want);
        savepoint(tx).await?;
        let written = tx
            .update(ctx, Opportunity::TYPE, id, opp, version)
            .await
            .map(drop)
            .map_err(refused_write);
        if let Err(code) = settle(tx, written).await? {
            skip(out, &code);
            continue;
        }
        if want {
            out.stale_marked += 1;
        } else {
            out.stale_cleared += 1;
        }
    }
    Ok(())
}

/// When an activity happened.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Day {
    occurred_at: Value,
}

/// The newest activity on the opportunity (its `occurred_at`, or the row's
/// creation when that is unreadable), else the opportunity's own creation.
async fn last_activity(
    records: &mut Records<'_>,
    opportunity: &str,
    created_at: &str,
) -> Result<Option<DateTime<Utc>>, CommandError> {
    let read = |s: &str| s.parse::<DateTime<Utc>>().ok();
    let of_deal = Find::all().eq("opportunity", opportunity);
    // The day alone is a third of the row; the row's own creation is asked
    // for only when a day cannot be read.
    let days = rows::typed::<Day>(records, Activity::TYPE, &of_deal).await?;
    let mut newest = None;
    for day in &days {
        let Some(at) = read(text_or(&day.occurred_at, "")?) else {
            for row in records.find(Activity::TYPE, &of_deal).await? {
                let at = row["data"]["occurred_at"].as_str().and_then(read);
                newest = newest.max(at.or_else(|| row["created_at"].as_str().and_then(read)));
            }
            break;
        };
        newest = newest.max(Some(at));
    }
    Ok(newest.or_else(|| read(created_at)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_keeps_the_follow_up_marker() {
        assert_eq!(keep_followup_marker("", "نه".into()), "نه");
        assert_eq!(keep_followup_marker("دلیل", "نه".into()), "نه");
        assert_eq!(
            keep_followup_marker(FOLLOWUP_REASON, " ".into()),
            FOLLOWUP_REASON
        );
        assert_eq!(
            keep_followup_marker(FOLLOWUP_REASON, "نه".into()),
            format!("{FOLLOWUP_REASON}: نه")
        );
        let long = keep_followup_marker(FOLLOWUP_REASON, "ا".repeat(400));
        assert_eq!(long.chars().count(), MAX_REASON_CHARS);
        assert!(long.starts_with(FOLLOWUP_REASON));
    }

    #[test]
    fn reject_keeps_the_referral_marker() {
        assert_eq!(
            keep_followup_marker(REFERRAL_REASON, "".into()),
            REFERRAL_REASON
        );
        assert_eq!(
            keep_followup_marker(REFERRAL_REASON, "نه".into()),
            format!("{REFERRAL_REASON}: نه")
        );
        let long = keep_followup_marker(REFERRAL_REASON, "ا".repeat(400));
        assert_eq!(long.chars().count(), MAX_REASON_CHARS);
        assert!(long.starts_with(REFERRAL_REASON));
    }

    #[test]
    fn the_markers_are_pinned() {
        assert_eq!(FOLLOWUP_REASON, "پیگیری خودکار");
        assert_eq!(REFERRAL_REASON, "درخواست معرفی");
        // Neither is a prefix of the other, so the counts never mix.
        assert!(!FOLLOWUP_REASON.starts_with(REFERRAL_REASON));
        assert!(!REFERRAL_REASON.starts_with(FOLLOWUP_REASON));
    }

    /// The field names of the first `macro` call in this file's code.
    fn log_fields(macro_: &str) -> Vec<String> {
        let src = include_str!("pulse.rs");
        let code = &src[..src.find("#[cfg(test)]").unwrap()];
        let start = code.find(macro_).unwrap() + macro_.len();
        let block = &code[start..start + code[start..].find(");").unwrap()];
        block
            .split(',')
            .filter_map(|part| part.trim().split_once(" = ").map(|(k, _)| k.to_owned()))
            .collect()
    }

    /// The pulse's log lines carry counts only: the info line after a tick
    /// that wrote, and the warn line for unreadable rows (#566).
    #[test]
    fn the_log_lines_are_counts_only() {
        assert_eq!(
            log_fields("tracing::info!("),
            ["drafted", "skipped", "stale_marked", "stale_cleared"]
        );
        assert_eq!(log_fields("tracing::warn!("), ["unreadable_row"]);
        let src = include_str!("pulse.rs");
        let code = &src[..src.find("#[cfg(test)]").unwrap()];
        assert_eq!(code.matches("tracing::").count(), 2, "two log lines only");
        assert_eq!(code.matches("tracing::warn!(").count(), 1);
        // The warn is gated on `unreadable_row` alone, not on any skip.
        let warn = code.find("tracing::warn!(").unwrap();
        let gate = &code[code[..warn].rfind("if ").unwrap()..warn];
        assert!(gate.contains("out.skipped.get(UNREADABLE)"), "{gate}");
    }
}
