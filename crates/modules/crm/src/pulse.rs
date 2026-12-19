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
//! S6: a won deal (stage `won` or `onboarding`) gets one referral ask
//! `referral_after_days` after it closed (`won_at`, else the row's
//! `updated_at`), from the referral asset, on the same inherited channel and
//! contact. `referral_asked_at` is set in the same transaction as the draft
//! as a fast filter; the referral draft itself (any state) is the record
//! that keeps each opportunity to one ask (skip `already_asked`). Referral asks share the tick's
//! [`BATCH`] with follow-ups and do not count toward `max_followups`; an
//! empty `referral_asset_tag` turns them off.

use crate::outreach::{
    SQL_BUSINESS, SQL_CONTACT, SQL_OPPORTUNITY, TS, create_draft, fetch, fetch_ref, no_visitors,
    other, parse, usable_asset,
};
use crate::{
    Business, Channel, Contact, Opportunity, OutreachDraft, OutreachSettings, load_settings,
};
use chrono::{DateTime, Duration, Utc};
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Entity, SqliteConnection, Tx, async_trait, json, sqlx,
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
/// Drafts (follow-ups and referral asks together) written per tick; the
/// rest wait for the next tick.
const BATCH: u32 = 20;
/// Opportunities read per tick: a bound on one tick's work, not a rule.
const SCAN: i64 = 5000;
/// Stages still worked on; `won`, `lost` and `onboarding` are never followed
/// up. The SQL below repeats the list.
const OPEN: [&str; 6] = [
    "discovered",
    "qualified",
    "contacted",
    "meeting",
    "demo",
    "proposal",
];

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PulseInput {}

#[derive(Debug, Default, Serialize, JsonSchema)]
pub struct PulseOut {
    /// False when the pulse is off (`pulse_enabled`): nothing was read or written.
    pub ran: bool,
    /// Follow-up drafts written by this tick.
    pub drafted: u32,
    /// Referral asks written by this tick (one per won deal, ever).
    pub referrals_drafted: u32,
    /// Due opportunities not drafted, by reason.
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
        follow_ups(&mut tx, ctx, &settings, now, &mut out).await?;
        referrals(&mut tx, ctx, &settings, now, &mut out).await?;
        stale(&mut tx, ctx, &settings, now, &mut out).await?;
        tx.commit().await?;
        if out.drafted + out.referrals_drafted + out.stale_marked + out.stale_cleared > 0 {
            tracing::info!(
                drafted = out.drafted,
                referrals_drafted = out.referrals_drafted,
                skipped = ?out.skipped,
                stale_marked = out.stale_marked,
                stale_cleared = out.stale_cleared,
                "crm pulse"
            );
        }
        Ok(out)
    }
}

/// Drafts the due follow-ups, oldest due first, at most [`BATCH`].
async fn follow_ups(
    tx: &mut Tx,
    ctx: &Ctx,
    settings: &OutreachSettings,
    now: DateTime<Utc>,
    out: &mut PulseOut,
) -> Result<(), CommandError> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT id, json_extract(data, '$.next_follow_up') FROM crm_crm_opportunity
         WHERE COALESCE(json_extract(data, '$.stage'), 'discovered')
                   IN ('discovered', 'qualified', 'contacted', 'meeting', 'demo', 'proposal')
           AND json_extract(data, '$.next_follow_up') <> ''
         ORDER BY id LIMIT ?",
    )
    .bind(SCAN)
    .fetch_all(tx.conn())
    .await
    .map_err(other)?;
    // "Due" is decided on parsed instants, never on the stored strings.
    let mut due = Vec::new();
    for (id, at) in rows {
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
        match draft_one(tx, ctx, settings, &id, Kind::FollowUp).await? {
            Ok(()) => {
                let (mut opp, version) = fetch_ref(tx.conn(), SQL_OPPORTUNITY, &id).await?;
                let days = i64::from(settings.recontact_days.max(1));
                opp["next_follow_up"] = json!((now + Duration::days(days)).format(TS).to_string());
                tx.update(ctx, Opportunity::TYPE, &id, opp, version).await?;
                out.drafted += 1;
            }
            Err(code) => skip(out, &code),
        }
    }
    Ok(())
}

/// Drafts the referral asks that are due, oldest close first, while the
/// tick's [`BATCH`] has room. Off while `referral_asset_tag` is empty.
async fn referrals(
    tx: &mut Tx,
    ctx: &Ctx,
    settings: &OutreachSettings,
    now: DateTime<Utc>,
    out: &mut PulseOut,
) -> Result<(), CommandError> {
    if settings.referral_asset_tag.trim().is_empty() {
        return Ok(());
    }
    let rows: Vec<(String, Option<String>, String)> = sqlx::query_as(
        "SELECT id, json_extract(data, '$.won_at'), updated_at FROM crm_crm_opportunity
         WHERE json_extract(data, '$.stage') IN ('won', 'onboarding')
           AND COALESCE(json_extract(data, '$.referral_asked_at'), '') = ''
         ORDER BY id LIMIT ?",
    )
    .bind(SCAN)
    .fetch_all(tx.conn())
    .await
    .map_err(other)?;
    let wait = Duration::days(i64::from(settings.referral_after_days.max(1)));
    let mut due = Vec::new();
    for (id, won_at, updated_at) in rows {
        // The close time, else the row's last change (a stage set by hand).
        let clock = match won_at.as_deref().map(str::trim) {
            Some(w) if !w.is_empty() => w.to_owned(),
            _ => updated_at,
        };
        match clock.parse::<DateTime<Utc>>() {
            Ok(at) if at + wait <= now => due.push((at, id)),
            Ok(_) => {}
            Err(_) => skip(out, "unreadable_date"),
        }
    }
    due.sort();
    for (_, id) in due {
        if out.drafted + out.referrals_drafted >= BATCH {
            break;
        }
        match draft_one(tx, ctx, settings, &id, Kind::Referral).await? {
            Ok(()) => {
                let (mut opp, version) = fetch_ref(tx.conn(), SQL_OPPORTUNITY, &id).await?;
                opp["referral_asked_at"] = json!(now.format(TS).to_string());
                tx.update(ctx, Opportunity::TYPE, &id, opp, version).await?;
                out.referrals_drafted += 1;
            }
            Err(code) => skip(out, &code),
        }
    }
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
enum Kind {
    FollowUp,
    Referral,
}

/// One due opportunity: a follow-up or referral draft, or the reason there
/// is none. Both inherit the channel and contact of the latest decided
/// outreach; only a follow-up is held to `max_followups`.
async fn draft_one(
    tx: &mut Tx,
    ctx: &Ctx,
    settings: &OutreachSettings,
    id: &str,
    kind: Kind,
) -> Result<Result<(), String>, CommandError> {
    let no = |code: &str| Ok(Err(code.to_owned()));
    // One ask per opportunity. `referral_asked_at` is only a fast filter: a
    // generic edit or a revision restore can empty it. The referral draft
    // itself (any state; reject keeps the marker first) cannot be deleted,
    // moved or retagged by a generic write, so it is the record.
    if kind == Kind::Referral {
        let (asked,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM crm_crm_outreach_draft
             WHERE json_extract(data, '$.opportunity') = ?
               AND instr(json_extract(data, '$.reason'), ?) = 1",
        )
        .bind(id)
        .bind(REFERRAL_REASON)
        .fetch_one(tx.conn())
        .await
        .map_err(other)?;
        if asked > 0 {
            return no("already_asked");
        }
    }
    let (opp, _) = fetch_ref(tx.conn(), SQL_OPPORTUNITY, id).await?;
    let biz_id = opp["business"].as_str().unwrap_or("");
    let business: Business = parse(&fetch_ref(tx.conn(), SQL_BUSINESS, biz_id).await?.0)?;
    if business.do_not_contact {
        return no("dnc");
    }
    if open_draft(tx.conn(), id).await? {
        return no("open_draft");
    }
    // The channel and contact of the latest decided outreach: a follow-up
    // never opens a cold channel.
    let latest: Option<(String,)> = sqlx::query_as(
        "SELECT data FROM crm_crm_outreach_draft
         WHERE json_extract(data, '$.opportunity') = ?
           AND json_extract(data, '$.state') IN ('sent', 'sent_manual', 'approved', 'queued')
         ORDER BY json_extract(data, '$.decided_at') DESC, rowid DESC LIMIT 1",
    )
    .bind(id)
    .fetch_optional(tx.conn())
    .await
    .map_err(other)?;
    let Some((latest,)) = latest else {
        return no("no_prior_outreach");
    };
    let latest: OutreachDraft = parse(&serde_json::from_str(&latest).map_err(other)?)?;
    // Rejected follow-ups count too (reject keeps the marker first): the
    // cap is on nagging, not on sends. Referral asks are not counted, and a
    // referral ask is not held to it.
    if kind == Kind::FollowUp {
        let (sent,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM crm_crm_outreach_draft
             WHERE json_extract(data, '$.opportunity') = ?
               AND instr(json_extract(data, '$.reason'), ?) = 1",
        )
        .bind(id)
        .bind(FOLLOWUP_REASON)
        .fetch_one(tx.conn())
        .await
        .map_err(other)?;
        if sent >= i64::from(settings.max_followups) {
            return no("max_followups");
        }
    }
    let contact: Option<Contact> = match &latest.contact {
        Some(cid) => match fetch(tx.conn(), SQL_CONTACT, cid).await? {
            Some((c, _)) => Some(parse(&c)?),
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
    if let Err(code) = Channel::from(latest.channel).recipient_for(contact.as_ref()) {
        return no(code);
    }
    let made = create_draft(tx, ctx, id, tag, latest.channel, latest.contact, reason).await?;
    match made["refused"].as_str() {
        Some(code) => no(code),
        None => Ok(Ok(())),
    }
}

/// Whether the opportunity has a draft still waiting (`draft`, `approved`
/// or `queued`).
async fn open_draft(conn: &mut SqliteConnection, opportunity: &str) -> Result<bool, CommandError> {
    let (n,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM crm_crm_outreach_draft
         WHERE json_extract(data, '$.opportunity') = ?
           AND COALESCE(json_extract(data, '$.state'), 'draft') IN ('draft', 'approved', 'queued')",
    )
    .bind(opportunity)
    .fetch_one(conn)
    .await
    .map_err(other)?;
    Ok(n > 0)
}

/// Sets or clears `stale`, only where it changes. Stale: an open stage, no
/// open draft and no activity for `stale_days` (the row's creation counts
/// when there is none). Any other opportunity is not stale.
async fn stale(
    tx: &mut Tx,
    ctx: &Ctx,
    settings: &OutreachSettings,
    now: DateTime<Utc>,
    out: &mut PulseOut,
) -> Result<(), CommandError> {
    let cutoff = now - Duration::days(i64::from(settings.stale_days.max(1)));
    let rows: Vec<(String, String, i64, String)> = sqlx::query_as(
        "SELECT id, data, version, created_at FROM crm_crm_opportunity
         WHERE COALESCE(json_extract(data, '$.stage'), 'discovered')
                   IN ('discovered', 'qualified', 'contacted', 'meeting', 'demo', 'proposal')
            OR json_extract(data, '$.stale') = 1
         ORDER BY id LIMIT ?",
    )
    .bind(SCAN)
    .fetch_all(tx.conn())
    .await
    .map_err(other)?;
    for (id, data, version, created_at) in rows {
        let mut opp: serde_json::Value = serde_json::from_str(&data).map_err(other)?;
        let open = OPEN.contains(&opp["stage"].as_str().unwrap_or("discovered"));
        let want = open
            && !open_draft(tx.conn(), &id).await?
            && last_activity(tx.conn(), &id, &created_at)
                .await?
                .is_some_and(|at| at < cutoff);
        if opp["stale"].as_bool().unwrap_or(false) == want {
            continue;
        }
        opp["stale"] = json!(want);
        tx.update(ctx, Opportunity::TYPE, &id, opp, version).await?;
        if want {
            out.stale_marked += 1;
        } else {
            out.stale_cleared += 1;
        }
    }
    Ok(())
}

/// The newest activity on the opportunity (its `occurred_at`, or the row's
/// creation when that is unreadable), else the opportunity's own creation.
async fn last_activity(
    conn: &mut SqliteConnection,
    opportunity: &str,
    created_at: &str,
) -> Result<Option<DateTime<Utc>>, CommandError> {
    let rows: Vec<(Option<String>, String)> = sqlx::query_as(
        "SELECT json_extract(data, '$.occurred_at'), created_at FROM crm_crm_activity
         WHERE json_extract(data, '$.opportunity') = ?",
    )
    .bind(opportunity)
    .fetch_all(conn)
    .await
    .map_err(other)?;
    let read = |s: &str| s.parse::<DateTime<Utc>>().ok();
    let newest = rows
        .iter()
        .filter_map(|(occurred, row)| occurred.as_deref().and_then(read).or_else(|| read(row)))
        .max();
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

    /// The pulse's log line carries counts only.
    #[test]
    fn the_log_line_is_counts_only() {
        let src = include_str!("pulse.rs");
        let start = src.find("tracing::info!(").unwrap();
        let block = &src[start..start + src[start..].find(");").unwrap()];
        let fields: Vec<&str> = block
            .lines()
            .skip(1)
            .filter_map(|l| l.trim().split_once(" = ").map(|(k, _)| k))
            .collect();
        assert_eq!(
            fields,
            [
                "drafted",
                "referrals_drafted",
                "skipped",
                "stale_marked",
                "stale_cleared"
            ]
        );
        let code = &src[..src.find("#[cfg(test)]").unwrap()];
        assert_eq!(code.matches("tracing::").count(), 1, "one log line only");
    }
}
