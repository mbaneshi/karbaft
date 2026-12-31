//! The outreach commands (S4): a draft from an approved message asset, the
//! founder's approval, sending through the kernel outbox or by hand, replies
//! and delivery reconciliation.
//!
//! Every rule that can refuse a send lives in [`evaluate`], which both
//! `crm.outreach.check` (read only) and `crm.outreach.approve` run, so the
//! queue shows exactly the code an approval would return. A refusal is a
//! normal result (`{"refused": code}`), never an error: `approve` commits a
//! `note` activity for it. No recipient, number or body ever goes into an
//! activity summary, an error or a log line.

use crate::prospect::{finding_refusal, finding_site, findings_said, newest_look};
use crate::rows;
use crate::said_no::{business_said_no, said_no_to};
use crate::{
    Activity, Business, Channel, Contact, DraftState, GrowthAsset, Opportunity, OutreachChannel,
    OutreachDraft, OutreachSettings, load_settings, stored_settings,
};
use chrono::{DateTime, Duration, NaiveDate, TimeZone, Timelike, Utc};
use chrono_tz::Tz;
use karb_core::sdk::to_db;
use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Ctx, Db, Entity, Find, Read, Records,
    SqliteConnection, Tx, Value, anyhow, async_trait, country_in, json, outbox, sqlx,
};
use schemars::JsonSchema;
use serde::Deserialize;

/// `OutreachDraft.body`'s schema maximum.
const MAX_BODY_CHARS: usize = 1000;

pub(crate) const DRAFT_PERMISSION: &str = "crm_outreach_draft:write";
/// Approving a send and recording a manual one: a separate grant, so staff
/// who write and reject drafts cannot send.
pub(crate) const APPROVE_PERMISSION: &str = "crm_outreach:approve";

pub(crate) const SQL_OPPORTUNITY: &str =
    "SELECT data, version FROM crm_crm_opportunity WHERE id = ?";
pub(crate) const SQL_BUSINESS: &str = "SELECT data, version FROM crm_crm_business WHERE id = ?";
pub(crate) const SQL_CONTACT: &str = "SELECT data, version FROM crm_crm_contact WHERE id = ?";

fn now(ctx: &Ctx) -> String {
    to_db(ctx.clock.now())
}

pub(crate) fn other(e: impl Into<anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

fn refused(code: &str) -> Value {
    json!({ "refused": code })
}

/// `Auto` lets a visitor through the autonomy gate; outreach is the
/// business's own, so these commands fail closed for any visitor.
pub(crate) fn no_visitors(ctx: &Ctx, name: &str) -> Result<(), CommandError> {
    if ctx.actor.kind == ActorKind::Visitor {
        return Err(CommandError::Forbidden {
            reason: format!("visitors may not run {name}"),
        });
    }
    Ok(())
}

/// One row's `(data, version)` by id.
pub(crate) async fn fetch(
    conn: &mut SqliteConnection,
    sql: &'static str,
    id: &str,
) -> Result<Option<(Value, i64)>, CommandError> {
    let found: Option<(String, i64)> = sqlx::query_as(sql)
        .bind(id)
        .fetch_optional(conn)
        .await
        .map_err(other)?;
    match found {
        Some((data, version)) => Ok(Some((serde_json::from_str(&data).map_err(other)?, version))),
        None => Ok(None),
    }
}

pub(crate) fn parse<T: serde::de::DeserializeOwned>(data: &Value) -> Result<T, CommandError> {
    serde_json::from_value(data.clone()).map_err(other)
}

/// The text of the `growth_asset` tagged `tag` when it is a `message` that is
/// `approved` or `published`; `None` otherwise.
pub(crate) async fn usable_asset(
    records: &mut Records<'_>,
    tag: &str,
) -> Result<Option<String>, CommandError> {
    // One at most: `crm_crm_growth_asset_tag_uq`.
    let tagged = Find::all().eq("tag", tag);
    let Some(mut row) = records.find(GrowthAsset::TYPE, &tagged).await?.pop() else {
        return Ok(None);
    };
    let a = rows::data(&mut row)?;
    let usable =
        a["kind"] == "message" && matches!(a["status"].as_str(), Some("approved" | "published"));
    Ok(usable.then(|| a["body"].as_str().unwrap_or("").to_owned()))
}

/// Whether `text` holds a `{name}` placeholder (lowercase ASCII and `_`).
fn has_placeholder(text: &str) -> bool {
    placeholders(text).next().is_some()
}

fn placeholders(text: &str) -> impl Iterator<Item = &str> {
    text.split('{').skip(1).filter_map(|rest| {
        let name = rest.split('}').next()?;
        let closed = rest.len() > name.len();
        (closed && !name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'))
            .then_some(name)
    })
}

/// `link_base` + `/d/` + the opportunity's demo tag.
fn demo_link(opp: &Value, s: &OutreachSettings) -> Result<String, &'static str> {
    let tag = opp["demo_tag"].as_str().unwrap_or("");
    if tag.is_empty() {
        return Err("demo_missing");
    }
    let base = s.link_base.trim().trim_end_matches('/');
    if base.is_empty() {
        return Err("link_base_missing");
    }
    Ok(format!("{base}/d/{tag}"))
}

/// The asset's text with `{business}` and `{demo_link}` filled in, and
/// `{finding}` when the caller has one (a first message after a site audit).
/// Any other placeholder refuses, so a raw `{...}` is never sent.
fn fill(
    template: &str,
    business: &str,
    opp: &Value,
    s: &OutreachSettings,
    finding: Option<&str>,
) -> Result<String, &'static str> {
    let known =
        |p: &str| p == "business" || p == "demo_link" || (p == "finding" && finding.is_some());
    if placeholders(template).any(|p| !known(p)) {
        return Err("placeholder_unfilled");
    }
    // The link first: a business name is never searched for placeholders.
    let mut body = template.to_owned();
    if template.contains("{demo_link}") {
        body = body.replace("{demo_link}", &demo_link(opp, s)?);
    }
    // The finding is one of this module's own fixed sentences.
    if let Some(finding) = finding {
        body = body.replace("{finding}", finding);
    }
    let body = body.replace("{business}", business);
    if body.trim().is_empty() {
        return Err("asset_missing");
    }
    if body.chars().count() > MAX_BODY_CHARS {
        return Err("body_too_long");
    }
    Ok(body)
}

/// The sender limits, in this order: quiet hours, the daily cap, the
/// re-contact rule. A hook both `check` and `approve` call, on the caller's
/// snapshot or write transaction, so the counts agree with the write that
/// follows (`approve` runs under `BEGIN IMMEDIATE`: two approvals cannot both
/// pass at cap minus one). `now` is the command's clock; every day and hour
/// below is in `settings.timezone`, never UTC. The draft being checked is in
/// state `draft`, which no count includes.
pub async fn check_limits(
    settings: &OutreachSettings,
    conn: &mut SqliteConnection,
    draft: &OutreachDraft,
    now: DateTime<Utc>,
) -> Result<(), &'static str> {
    if quiet(settings, now) {
        return Err("quiet_hours");
    }
    check_day(settings, conn, now).await?;
    if settings.recontact_days > 0 {
        let since = to_db(now - Duration::days(i64::from(settings.recontact_days)));
        let key = match &draft.contact {
            Some(contact) => Key::Contact(contact),
            None => Key::Business(&draft.opportunity),
        };
        let recent = count_decided(
            conn,
            // An approved manual draft counts too: the founder may be
            // about to send it by hand (conservative).
            &["queued", "sent", "failed", "approved", "sent_manual"],
            &since,
            None,
            Some(key),
        )
        .await
        .map_err(|_| "limits_unavailable")?;
        if recent > 0 {
            return Err("recontact");
        }
    }
    Ok(())
}

fn zone(settings: &OutreachSettings) -> Tz {
    settings.timezone.parse().unwrap_or(chrono_tz::Asia::Tehran)
}

/// Whether `now` is inside the quiet hours, in the settings' own zone.
pub(crate) fn quiet(settings: &OutreachSettings, now: DateTime<Utc>) -> bool {
    let (from, to) = (
        u32::from(settings.quiet_from_hour),
        u32::from(settings.quiet_to_hour),
    );
    let hour = now.with_timezone(&zone(settings)).hour();
    // From inclusive, to exclusive; from > to wraps midnight.
    if from < to {
        (from..to).contains(&hour)
    } else {
        hour >= from || hour < to
    }
}

/// The daily cap: the drafts decided today and the messages sent beside
/// them ([`crate::direct`]) count together. A failed read refuses: when the
/// count is unknown, nothing is sent.
pub(crate) async fn check_day(
    settings: &OutreachSettings,
    conn: &mut SqliteConnection,
    now: DateTime<Utc>,
) -> Result<(), &'static str> {
    let tz = zone(settings);
    let (start, end) = local_day_bounds(tz, now.with_timezone(&tz).date_naive());
    let (start, end) = (
        to_db(start.with_timezone(&Utc)),
        to_db(end.with_timezone(&Utc)),
    );
    let drafts = count_decided(
        conn,
        &["queued", "sent", "failed", "approved", "sent_manual"],
        &start,
        Some(&end),
        None,
    )
    .await
    .map_err(|_| "limits_unavailable")?;
    let (direct,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM crm_outreach_direct WHERE decided_at >= ? AND decided_at < ?",
    )
    .bind(&start)
    .bind(&end)
    .fetch_one(conn)
    .await
    .map_err(|_| "limits_unavailable")?;
    if drafts + direct >= i64::from(settings.daily_cap) {
        return Err("cap_daily");
    }
    Ok(())
}

/// What the re-contact rule keys on: the contact, or the business of the
/// opportunity the draft belongs to.
enum Key<'a> {
    Contact(&'a str),
    Business(&'a str),
}

/// UTC instants of the start of the local day and of the next one.
fn local_day_bounds(tz: Tz, day: NaiveDate) -> (DateTime<Utc>, DateTime<Utc>) {
    let midnight = |d: NaiveDate| {
        let naive = d.and_hms_opt(0, 0, 0).unwrap_or_default();
        tz.from_local_datetime(&naive)
            .earliest()
            // A zone that skips midnight: the first valid instant after it.
            .or_else(|| {
                tz.from_local_datetime(&(naive + Duration::hours(1)))
                    .earliest()
            })
            .map_or_else(|| naive.and_utc(), |t| t.with_timezone(&Utc))
    };
    (midnight(day), midnight(day.succ_opt().unwrap_or(day)))
}

/// Drafts in `states` decided at or after `from` (and before `until`), all
/// of them or only those of one key. Timestamps are fixed-width UTC strings,
/// so string order is time order.
async fn count_decided(
    conn: &mut SqliteConnection,
    states: &[&str],
    from: &str,
    until: Option<&str>,
    key: Option<Key<'_>>,
) -> Result<i64, sqlx::Error> {
    let (contact, opportunity) = match key {
        Some(Key::Contact(c)) => (Some(c), None),
        Some(Key::Business(o)) => (None, Some(o)),
        None => (None, None),
    };
    let q = sqlx::query_as::<_, (i64,)>(
        "SELECT COUNT(*) FROM crm_crm_outreach_draft d
         WHERE json_extract(d.data, '$.state') IN (SELECT value FROM json_each(?1))
           AND json_extract(d.data, '$.decided_at') >= ?2
           AND (?3 IS NULL OR json_extract(d.data, '$.decided_at') < ?3)
           AND (?4 IS NULL OR json_extract(d.data, '$.contact') = ?4)
           AND (?5 IS NULL OR (SELECT json_extract(o.data, '$.business')
                                 FROM crm_crm_opportunity o
                                WHERE o.id = json_extract(d.data, '$.opportunity'))
                              = (SELECT json_extract(o.data, '$.business')
                                   FROM crm_crm_opportunity o WHERE o.id = ?5))",
    )
    .bind(json!(states).to_string())
    .bind(from)
    .bind(until)
    .bind(contact)
    .bind(opportunity);
    Ok(q.fetch_one(conn).await?.0)
}

/// A recipient as the queue may show it: an SMS number as its last four
/// digits (`***4567`, what appointments shows an agent), a Bale id as its
/// last three characters.
fn mask(channel: Channel, recipient: &str) -> Option<String> {
    let chars: Vec<char> = recipient.chars().collect();
    let tail = |n: usize| -> String { chars[chars.len().saturating_sub(n)..].iter().collect() };
    match channel {
        Channel::Manual => None,
        Channel::Sms if chars.len() > 4 => Some(format!("***{}", tail(4))),
        Channel::Bale if chars.len() > 3 => Some(format!("***{}", tail(3))),
        Channel::Sms | Channel::Bale => Some("***".to_owned()),
    }
}

/// What every refusal rule says about a draft: the recipient (`None` for
/// manual) or a refusal code, and the masked recipient for the queue.
struct Verdict {
    outcome: Result<Option<String>, &'static str>,
    masked: Option<String>,
}

/// Runs every refusal rule, in a fixed order, on the caller's snapshot or in
/// its write: the facts are read, [`judge`] decides without a database, and the
/// limits are counted last, only for a message nothing else refuses.
macro_rules! evaluate {
    ($($name:ident on $side:ty;)+) => {$(
        async fn $name(
            side: &mut $side,
            settings: &OutreachSettings,
            draft: &OutreachDraft,
            now: DateTime<Utc>,
        ) -> Result<Verdict, CommandError> {
            let channel = Channel::from(draft.channel);
            let contact: Option<Contact> = match &draft.contact {
                Some(id) => {
                    let found = rows::record_ref(&mut side.records(), Contact::TYPE, id).await?;
                    Some(parse(&found.0)?)
                }
                None => None,
            };
            let recipient = channel.recipient_in(contact.as_ref(), country_in(side.conn()).await?);
            let to = recipient.as_ref().ok().and_then(|r| r.as_deref());
            let masked = to.and_then(|r| mask(channel, r));
            // A draft once decided stays decided, even if its state was written
            // back to `draft` through the generic update: never enqueue twice.
            if draft.state != DraftState::Draft
                || draft.outbox_id.is_some()
                || draft.decided_at.is_some()
            {
                let outcome = Err("wrong_state");
                return Ok(Verdict { outcome, masked });
            }
            let (deal, _) =
                rows::record_ref(&mut side.records(), Opportunity::TYPE, &draft.opportunity)
                    .await?;
            let business = deal["business"].as_str().unwrap_or("");
            let said_no = said_no_to(side.conn(), business, |closed| match (channel, to) {
                (Channel::Sms, Some(number)) => closed.number(number),
                (Channel::Bale, Some(chat)) => closed.chat(chat),
                _ => false,
            })
            .await?;
            let facts = Facts::read(&mut side.records(), draft, contact, deal, said_no).await;
            let mut outcome = judge(facts, settings, draft, channel, recipient, now)?;
            if outcome.is_ok()
                && let Err(code) = check_limits(settings, side.conn(), draft, now).await
            {
                outcome = Err(code);
            }
            Ok(Verdict { outcome, masked })
        }
    )+};
}
evaluate! {
    evaluate on Read;
    evaluate_in_write on Tx;
}

/// What is stored about a message that waits. A row that could not be read
/// is an error only for the rule that asks it: an earlier rule may refuse
/// without it.
struct Facts {
    contact: Option<Contact>,
    deal: Value,
    said_no: Option<&'static str>,
    business: Result<Value, CommandError>,
    /// The newest look at the site; asked only for a message that says something about it.
    look: Result<Option<Value>, CommandError>,
    template: Result<Option<String>, CommandError>,
}

impl Facts {
    async fn read(
        records: &mut Records<'_>,
        draft: &OutreachDraft,
        contact: Option<Contact>,
        deal: Value,
        said_no: Option<&'static str>,
    ) -> Facts {
        let id = deal["business"].as_str().unwrap_or("");
        let business = rows::record_ref(records, Business::TYPE, id).await;
        let look = match findings_said(&draft.reason, &draft.body) {
            Some(_) => newest_look(records, id).await,
            None => Ok(None),
        };
        Facts {
            business: business.map(|(data, _)| data),
            look,
            template: usable_asset(records, &draft.asset_tag).await,
            contact,
            deal,
            said_no,
        }
    }
}

/// Every rule but the limits, over the facts alone. `do_not_contact` comes
/// before anything about the message.
fn judge(
    facts: Facts,
    settings: &OutreachSettings,
    draft: &OutreachDraft,
    channel: Channel,
    recipient: Result<Option<String>, &'static str>,
    now: DateTime<Utc>,
) -> Result<Result<Option<String>, &'static str>, CommandError> {
    let contact = facts.contact.as_ref();
    // The drafted contact may belong to another business (refused later as a
    // mismatch): its own no still counts first.
    let own = contact.is_some_and(|c| c.do_not_contact);
    if let Some(no) = facts.said_no.or(own.then_some("do_not_contact")) {
        return Ok(Err(no));
    }
    let business = facts.business?;
    if is_rejected(&business) {
        return Ok(Err("business_rejected"));
    }
    if contact.is_some_and(|c| c.business != facts.deal["business"].as_str().unwrap_or("")) {
        return Ok(Err("contact_mismatch"));
    }
    if let Some(said) = findings_said(&draft.reason, &draft.body)
        && let Some(code) = finding_refusal(&said, &business, facts.look?.as_ref(), now)
    {
        return Ok(Err(code));
    }
    let Some(template) = facts.template? else {
        return Ok(Err("asset_missing"));
    };
    // The link in the body must still resolve: the tag and base are re-read.
    if template.contains("{demo_link}")
        && let Err(code) = demo_link(&facts.deal, settings)
    {
        return Ok(Err(code));
    }
    if has_placeholder(&draft.body) {
        return Ok(Err("placeholder_unfilled"));
    }
    if channel.cold_contact()
        && (!settings.cold_sms_enabled || settings.optout_line.trim().is_empty())
    {
        return Ok(Err("cold_sms_disabled"));
    }
    if queued_body(channel, &draft.body, settings).chars().count() > MAX_BODY_CHARS {
        return Ok(Err("body_too_long"));
    }
    Ok(recipient)
}

/// Whether the business was judged not suitable or otherwise rejected.
fn is_rejected(business: &Value) -> bool {
    business["verification"] == json!(crate::Verification::Rejected)
}

/// Rejects every message of the business that has not gone yet.
pub(crate) async fn withdraw_waiting(
    tx: &mut Tx,
    ctx: &Ctx,
    business: &str,
) -> Result<(), CommandError> {
    let of_business = Find::all().eq("business", business);
    let deals = tx.records().find(Opportunity::TYPE, &of_business).await?;
    let mut drafts = Vec::new();
    for deal in &deals {
        let of_deal = Find::all().eq("opportunity", deal["id"].as_str().unwrap_or_default());
        drafts.extend(tx.records().find(OutreachDraft::TYPE, &of_deal).await?);
    }
    for mut row in drafts {
        let data = rows::data(&mut row)?;
        if !matches!(data["state"].as_str(), Some("draft" | "approved")) {
            continue;
        }
        let id = row["id"].as_str().unwrap_or_default();
        let version = row["version"].as_i64().unwrap_or_default();
        let draft: OutreachDraft = parse(&data)?;
        let reason = crate::pulse::keep_followup_marker(&draft.reason, "مناسب نیست".to_owned());
        set_draft(
            tx,
            ctx,
            id,
            data,
            version,
            json!({"state": "rejected", "reason": reason, "decided_at": now(ctx)}),
        )
        .await?;
    }
    Ok(())
}

/// The text as it is queued: an SMS ends with the opt-out line, added once.
pub(crate) fn queued_body(channel: Channel, body: &str, settings: &OutreachSettings) -> String {
    let line = settings.optout_line.trim();
    // Skipped only when the last LINE is the opt-out line: a body that merely
    // ends with the same characters still gets it.
    let last_line = body.trim_end().rsplit('\n').next().unwrap_or("").trim();
    if !channel.cold_contact() || line.is_empty() || last_line == line {
        body.to_owned()
    } else {
        format!("{body}\n{line}")
    }
}

/// The refusal as the activity timeline shows it (Persian); an unknown code
/// is shown as itself.
fn refusal_label(code: &str) -> &str {
    match code {
        "do_not_contact" => "درخواست عدم تماس",
        "unreadable_no" => "پرونده‌ای خوانده نمی‌شود و شاید در آن «تماس نگیرید» باشد",
        "cold_sms_disabled" => "پیامک سرد خاموش است",
        "needs_mobile" => "موبایل معتبر ندارد",
        "needs_bale_id" => "شناسهٔ بله ندارد",
        "demo_missing" => "دمو وصل نشده",
        "link_base_missing" => "نشانی پایهٔ سایت خالی است",
        "wrong_state" => "منتظر تأیید نیست",
        "stale_draft" => "پیش‌نویس عوض شده",
        "cap_daily" => "سقف روزانه پر شده",
        "quiet_hours" => "ساعت سکوت",
        "recontact" => "فاصلهٔ تماس مجدد",
        "contact_mismatch" => "مخاطب از این کسب‌وکار نیست",
        "asset_missing" => "پیام تأییدشده پیدا نشد",
        "body_too_long" => "متن بلند است",
        "placeholder_unfilled" => "جای خالی پر نشده",
        "look_stale" => "بررسی سایت قدیمی شده",
        "site_changed" => "نشانی سایت عوض شده",
        "finding_changed" => "یافتهٔ سایت عوض شده",
        "business_rejected" => "کسب‌وکار رد شده",
        "limits_unavailable" => "سقف‌ها سنجیده نشد",
        other => other,
    }
}

fn channel_label(c: Channel) -> &'static str {
    match c {
        Channel::Manual => "دستی",
        Channel::Bale => "بله",
        Channel::Sms => "پیامک",
    }
}

/// Creates one activity on `opportunity`; returns its id.
pub(crate) async fn activity(
    tx: &mut Tx,
    ctx: &Ctx,
    opportunity: &str,
    kind: &str,
    summary: &str,
    asset_tag: &str,
    next_follow_up: Option<&str>,
) -> Result<String, CommandError> {
    let mut data = json!({"opportunity": opportunity, "kind": kind, "occurred_at": now(ctx),
                          "summary": summary, "asset_tag": asset_tag});
    if let Some(next) = next_follow_up {
        data["next_follow_up"] = json!(next);
    }
    let (id, _) = tx.create(ctx, Activity::TYPE, data).await?;
    Ok(id)
}

/// Logs `outreach_sent` and moves a discovered or qualified opportunity to
/// contacted (spec §5.2); any other stage is left as it is.
async fn log_sent(tx: &mut Tx, ctx: &Ctx, draft: &OutreachDraft) -> Result<(), CommandError> {
    let label = channel_label(draft.channel.into());
    activity(
        tx,
        ctx,
        &draft.opportunity,
        "outreach_sent",
        &format!("پیام فرستاده شد ({label})"),
        &draft.asset_tag,
        None,
    )
    .await?;
    let (mut opp, version) =
        rows::record_ref(&mut tx.records(), Opportunity::TYPE, &draft.opportunity).await?;
    let mut changed = false;
    if matches!(
        opp["stage"].as_str(),
        Some("discovered" | "qualified" | "demo_prepared" | "ready_for_contact")
    ) {
        opp["stage"] = json!("contacted");
        changed = true;
    }
    // An open opportunity with no future follow-up gets its first one; a
    // future date the founder set is kept.
    let open = crate::OPEN_STAGES.contains(&opp["stage"].as_str().unwrap_or("discovered"));
    let now = ctx.clock.now();
    let due_or_empty = match opp["next_follow_up"].as_str().filter(|t| !t.is_empty()) {
        None => true,
        Some(t) => t
            .parse::<DateTime<Utc>>()
            .map(|at| at <= now)
            // A value we cannot read may be a date the founder set: leave it.
            .unwrap_or(false),
    };
    if open && due_or_empty {
        let days = i64::from(load_settings(tx.conn()).await?.recontact_days.max(1));
        opp["next_follow_up"] = json!(to_db(now + Duration::days(days)));
        changed = true;
    }
    if changed {
        tx.update(ctx, Opportunity::TYPE, &draft.opportunity, opp, version)
            .await?;
    }
    Ok(())
}

/// Writes `fields` onto a draft row (read in this transaction at `version`).
async fn set_draft(
    tx: &mut Tx,
    ctx: &Ctx,
    id: &str,
    mut data: Value,
    version: i64,
    fields: Value,
) -> Result<(), CommandError> {
    for (k, v) in fields.as_object().into_iter().flatten() {
        data[k] = v.clone();
    }
    tx.update(ctx, OutreachDraft::TYPE, id, data, version)
        .await?;
    Ok(())
}

// ------------------------------------------------------------------ draft

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DraftInput {
    pub opportunity: String,
    /// The `growth_asset` tag of an approved or published message.
    pub asset_tag: String,
    pub channel: OutreachChannel,
    /// The person to write to; needed for `bale` and `sms`.
    #[serde(default)]
    pub contact: Option<String>,
}

pub struct DraftOutreach {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for DraftOutreach {
    const NAME: &'static str = "crm.outreach.draft";
    const DESCRIPTION: &'static str = "Draft a message for a sales opportunity from an approved message asset ({business} and {demo_link} filled in). Nothing is sent: the draft waits for the founder's approval. Returns {id} or {refused: code}.";
    const PERMISSION: &'static str = DRAFT_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Auto;
    type Input = DraftInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: DraftInput) -> Result<Value, CommandError> {
        no_visitors(ctx, Self::NAME)?;
        let mut tx = self.db.write(Self::NAME).await?;
        let out = create_draft(
            &mut tx,
            ctx,
            &input.opportunity,
            &input.asset_tag,
            input.channel,
            input.contact,
            "",
            None,
        )
        .await?;
        // A refusal wrote nothing: the transaction is dropped, not committed.
        if out.get("refused").is_none() {
            tx.commit().await?;
        }
        Ok(out)
    }
}

/// Creates one undecided draft on `opportunity` from the asset tagged
/// `asset_tag` ({business} and {demo_link} filled in), on the caller's write
/// transaction; `reason` is stored when not empty (the pulse marks its
/// follow-ups with it); `finding` fills `{finding}` when the asset has it.
/// Returns `{id}` or `{refused: code}`; a refusal writes nothing. The caller
/// commits.
#[allow(clippy::too_many_arguments)] // one caller per kind of draft; a struct would only rename them
pub(crate) async fn create_draft(
    tx: &mut Tx,
    ctx: &Ctx,
    opportunity: &str,
    asset_tag: &str,
    channel: OutreachChannel,
    contact: Option<String>,
    reason: &str,
    finding: Option<&str>,
) -> Result<Value, CommandError> {
    let Some((opp, _)) = rows::record(&mut tx.records(), Opportunity::TYPE, opportunity).await?
    else {
        return Err(CommandError::EntityNotFound);
    };
    let biz_id = opp["business"].as_str().unwrap_or("").to_owned();
    if let Some(contact) = &contact {
        let Some((c, _)) = rows::record(&mut tx.records(), Contact::TYPE, contact).await? else {
            return Err(CommandError::EntityNotFound);
        };
        if c["business"].as_str() != Some(biz_id.as_str()) {
            return Ok(refused("contact_mismatch"));
        }
    }
    if let Some(no) = business_said_no(tx.conn(), &biz_id).await? {
        return Ok(refused(no));
    }
    let business: Business = parse(
        &rows::record_ref(&mut tx.records(), Business::TYPE, &biz_id)
            .await?
            .0,
    )?;
    let settings = load_settings(tx.conn()).await?;
    let Some(template) = usable_asset(&mut tx.records(), asset_tag).await? else {
        return Ok(refused("asset_missing"));
    };
    let body = match fill(&template, &business.name, &opp, &settings, finding) {
        Ok(b) => b,
        Err(code) => return Ok(refused(code)),
    };
    let mut data = json!({"opportunity": opportunity, "asset_tag": asset_tag,
                          "channel": channel, "body": body, "state": "draft"});
    if let Some(c) = contact {
        data["contact"] = json!(c);
    }
    if !reason.is_empty() {
        data["reason"] = json!(reason);
    }
    let (id, _) = tx.create(ctx, OutreachDraft::TYPE, data).await?;
    Ok(json!({ "id": id }))
}

// ------------------------------------------------------------------ check

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DraftIdInput {
    pub id: String,
}

pub struct CheckOutreach {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for CheckOutreach {
    const NAME: &'static str = "crm.outreach.check";
    const DESCRIPTION: &'static str = "Read only: whether a drafted message would be approved now, the refusal code if not, the masked recipient, the draft version and the exact text approve would queue at that version.";
    const PERMISSION: &'static str = DRAFT_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Auto;
    type Input = DraftIdInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: DraftIdInput) -> Result<Value, CommandError> {
        no_visitors(ctx, Self::NAME)?;
        let mut read = self.db.read().await?;
        let Some((data, version)) =
            rows::record(&mut read.records(), OutreachDraft::TYPE, &input.id).await?
        else {
            return Err(CommandError::EntityNotFound);
        };
        let draft: OutreachDraft = parse(&data)?;
        let settings = load_settings(read.conn()).await?;
        let v = evaluate(&mut read, &settings, &draft, ctx.clock.now()).await?;
        // `version` goes back to `approve`, and `body` is exactly what
        // `approve` would queue at that version (sms: with the opt-out
        // line), both from this one snapshot: the text approved is the text
        // shown.
        let body = queued_body(Channel::from(draft.channel), &draft.body, &settings);
        let mut out = json!({"ok": v.outcome.is_ok(), "recipient_masked": v.masked,
                             "channel": draft.channel, "version": version, "body": body});
        if let Err(code) = v.outcome {
            out["code"] = json!(code);
        }
        // For a message that says something about their site: the link the
        // founder opens before approving.
        let (opp, _) =
            rows::record_ref(&mut read.records(), Opportunity::TYPE, &draft.opportunity).await?;
        let business = opp["business"].as_str().unwrap_or("");
        let reason = draft.reason.as_str();
        if let Some(site) = finding_site(&mut read.records(), business, reason).await? {
            out["site"] = json!(site);
        }
        Ok(out)
    }
}

// ---------------------------------------------------------------- approve

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ApproveInput {
    pub id: String,
    /// The draft version `crm.outreach.check` returned: a draft changed
    /// since is refused (`stale_draft`), so no text is sent unseen.
    pub version: i64,
}

pub struct ApproveOutreach {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for ApproveOutreach {
    const NAME: &'static str = "crm.outreach.approve";
    const DESCRIPTION: &'static str = "The founder approves a drafted message at the version he checked: bale and sms are queued for sending, manual waits for mark_sent. A refusal returns {refused: code} and, unless the draft was already decided or changed, is logged as a note.";
    const PERMISSION: &'static str = APPROVE_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ApproveInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: ApproveInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let Some((data, version)) =
            rows::record(&mut tx.records(), OutreachDraft::TYPE, &input.id).await?
        else {
            return Err(CommandError::EntityNotFound);
        };
        if version != input.version {
            return Ok(refused("stale_draft"));
        }
        let draft: OutreachDraft = parse(&data)?;
        let settings = load_settings(tx.conn()).await?;
        let recipient = match evaluate_in_write(&mut tx, &settings, &draft, ctx.clock.now())
            .await?
            .outcome
        {
            Ok(r) => r,
            // A double click or a decided draft: nothing was attempted, so no note.
            Err("wrong_state") => return Ok(refused("wrong_state")),
            Err(code) => {
                activity(
                    &mut tx,
                    ctx,
                    &draft.opportunity,
                    "note",
                    &format!("ارسال رد شد: {}", refusal_label(code)),
                    &draft.asset_tag,
                    None,
                )
                .await?;
                tx.commit().await?;
                return Ok(refused(code));
            }
        };
        let channel = Channel::from(draft.channel);
        let decided = now(ctx);
        let state = match (channel.outbox_name(), recipient) {
            (Some(name), Some(to)) => {
                let body = queued_body(channel, &draft.body, &settings);
                let outbox_id = outbox::enqueue(tx.conn(), ctx, name, &to, &body)
                    .await
                    .map_err(CommandError::Other)?;
                set_draft(
                    &mut tx,
                    ctx,
                    &input.id,
                    data,
                    version,
                    json!({"state": "queued", "outbox_id": outbox_id, "decided_at": decided}),
                )
                .await?;
                log_sent(&mut tx, ctx, &draft).await?;
                "queued"
            }
            (None, _) => {
                set_draft(
                    &mut tx,
                    ctx,
                    &input.id,
                    data,
                    version,
                    json!({"state": "approved", "decided_at": decided}),
                )
                .await?;
                "approved"
            }
            (Some(_), None) => {
                return Err(other(anyhow::anyhow!(
                    "a sending channel without a recipient"
                )));
            }
        };
        tx.commit().await?;
        Ok(json!({ "state": state }))
    }
}

// ----------------------------------------------------------------- reject

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RejectInput {
    pub id: String,
    #[serde(default)]
    pub reason: String,
}

pub struct RejectOutreach {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for RejectOutreach {
    const NAME: &'static str = "crm.outreach.reject";
    const DESCRIPTION: &'static str =
        "Reject a drafted (or approved, not yet sent) message with a reason; nothing is sent.";
    const PERMISSION: &'static str = DRAFT_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = RejectInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: RejectInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let Some((data, version)) =
            rows::record(&mut tx.records(), OutreachDraft::TYPE, &input.id).await?
        else {
            return Err(CommandError::EntityNotFound);
        };
        let draft: OutreachDraft = parse(&data)?;
        if !matches!(draft.state, DraftState::Draft | DraftState::Approved) {
            return Ok(refused("wrong_state"));
        }
        let reason = crate::pulse::keep_followup_marker(&draft.reason, input.reason);
        set_draft(
            &mut tx,
            ctx,
            &input.id,
            data,
            version,
            json!({"state": "rejected", "reason": reason, "decided_at": now(ctx)}),
        )
        .await?;
        tx.commit().await?;
        Ok(json!({"state": "rejected"}))
    }
}

// -------------------------------------------------------------- mark_sent

pub struct MarkSentOutreach {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for MarkSentOutreach {
    const NAME: &'static str = "crm.outreach.mark_sent";
    const DESCRIPTION: &'static str =
        "The founder records that he sent an approved manual message by hand; logs outreach_sent.";
    const PERMISSION: &'static str = APPROVE_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = DraftIdInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: DraftIdInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let Some((data, version)) =
            rows::record(&mut tx.records(), OutreachDraft::TYPE, &input.id).await?
        else {
            return Err(CommandError::EntityNotFound);
        };
        let draft: OutreachDraft = parse(&data)?;
        if draft.state != DraftState::Approved || draft.channel != OutreachChannel::Manual {
            return Ok(refused("wrong_state"));
        }
        // A "no" that arrived after the approval still wins.
        let (opp, _) =
            rows::record_ref(&mut tx.records(), Opportunity::TYPE, &draft.opportunity).await?;
        let contact: Option<Contact> = match &draft.contact {
            Some(id) => Some(parse(
                &rows::record_ref(&mut tx.records(), Contact::TYPE, id)
                    .await?
                    .0,
            )?),
            None => None,
        };
        let biz = opp["business"].as_str().unwrap_or("").to_owned();
        let own = contact.as_ref().is_some_and(|c| c.do_not_contact);
        let said_no = business_said_no(tx.conn(), &biz).await?;
        let said_no = said_no.or(own.then_some("do_not_contact"));
        let no = if said_no.is_some() {
            said_no
        } else if is_rejected(
            &rows::record_ref(&mut tx.records(), Business::TYPE, &biz)
                .await?
                .0,
        ) {
            Some("business_rejected")
        } else {
            None
        };
        if let Some(code) = no {
            activity(
                &mut tx,
                ctx,
                &draft.opportunity,
                "note",
                &format!("ارسال رد شد: {}", refusal_label(code)),
                &draft.asset_tag,
                None,
            )
            .await?;
            tx.commit().await?;
            return Ok(refused(code));
        }
        set_draft(
            &mut tx,
            ctx,
            &input.id,
            data,
            version,
            json!({"state": "sent_manual"}),
        )
        .await?;
        log_sent(&mut tx, ctx, &draft).await?;
        tx.commit().await?;
        Ok(json!({"state": "sent_manual"}))
    }
}

// -------------------------------------------------------------- log_reply

#[derive(Debug, Deserialize, JsonSchema)]
pub struct LogReplyInput {
    pub opportunity: String,
    /// The business asked not to be contacted again.
    #[serde(default)]
    pub stop: bool,
}

pub struct LogReply {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for LogReply {
    const NAME: &'static str = "crm.outreach.log_reply";
    const DESCRIPTION: &'static str = "Log a reply to outreach on a sales opportunity: a follow-up for the next day; with stop, the business is marked do-not-contact.";
    const PERMISSION: &'static str = DRAFT_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = LogReplyInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: LogReplyInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        if rows::record(&mut tx.records(), Opportunity::TYPE, &input.opportunity)
            .await?
            .is_none()
        {
            return Err(CommandError::EntityNotFound);
        }
        // The reply is attributed to the last message sent on it.
        let last_sent = Find::all()
            .eq("opportunity", input.opportunity.as_str())
            .eq("kind", "outreach_sent")
            .order_by("occurred_at")
            .descending()
            .limit(1);
        let mut tag = String::new();
        for mut sent in tx.records().find(Activity::TYPE, &last_sent).await? {
            tag = rows::text_or(&rows::data(&mut sent)?["asset_tag"], "")?.to_owned();
        }
        let next = to_db(ctx.clock.now() + chrono::Duration::days(1));
        let summary = if input.stop {
            "پاسخ آمد: دیگر تماس نگیرید"
        } else {
            "پاسخ آمد"
        };
        let id = activity(
            &mut tx,
            ctx,
            &input.opportunity,
            "reply",
            summary,
            &tag,
            Some(&next),
        )
        .await?;
        let (mut opp, version) =
            rows::record_ref(&mut tx.records(), Opportunity::TYPE, &input.opportunity).await?;
        opp["next_follow_up"] = json!(next);
        tx.update(
            ctx,
            Opportunity::TYPE,
            &input.opportunity,
            opp.clone(),
            version,
        )
        .await?;
        if input.stop {
            let biz = opp["business"].as_str().unwrap_or("").to_owned();
            let (mut b, bv) = rows::record_ref(&mut tx.records(), Business::TYPE, &biz).await?;
            if b["do_not_contact"] != true {
                b["do_not_contact"] = json!(true);
                tx.update(ctx, Business::TYPE, &biz, b, bv).await?;
            }
        }
        tx.commit().await?;
        Ok(json!({"id": id, "next_follow_up": next, "do_not_contact": input.stop}))
    }
}

// ------------------------------------------------------------------ erase

pub struct EraseOutreach {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for EraseOutreach {
    const NAME: &'static str = "crm.outreach.erase";
    const DESCRIPTION: &'static str = "Erase one outreach draft, decided or not (its text is personal data); a note on the opportunity records that a draft was erased, without its text. پیامِ در صف ارسال با پاک‌کردن لغو نمی‌شود و پاک‌کردنش رد می‌شود ({refused: queued_cannot_erase}).";
    const PERMISSION: &'static str = APPROVE_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = DraftIdInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: DraftIdInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let Some((data, version)) =
            rows::record(&mut tx.records(), OutreachDraft::TYPE, &input.id).await?
        else {
            return Err(CommandError::EntityNotFound);
        };
        let draft: OutreachDraft = parse(&data)?;
        // A queued message is already in the outbox and still sends:
        // erasing the draft would not cancel it, only hide it.
        if draft.state == DraftState::Queued {
            return Ok(refused("queued_cannot_erase"));
        }
        activity(
            &mut tx,
            ctx,
            &draft.opportunity,
            "note",
            "پیش‌نویس پیام پاک شد",
            &draft.asset_tag,
            None,
        )
        .await?;
        tx.delete(ctx, OutreachDraft::TYPE, &input.id, version)
            .await?;
        tx.commit().await?;
        Ok(json!({ "erased": input.id }))
    }
}

// -------------------------------------------------------------- reconcile

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReconcileInput {}

pub struct ReconcileOutreach {
    pub(crate) db: Db,
}

/// Queued drafts whose outbox row has settled: `(draft id, "sent" | "failed")`,
/// or `"withdrawn"` when it is gone: only a "no" takes one away
/// ([`crate::take_back`]).
async fn settled(conn: &mut SqliteConnection) -> Result<Vec<(String, String)>, CommandError> {
    sqlx::query_as(
        "SELECT d.id, COALESCE(o.status, 'withdrawn') FROM crm_crm_outreach_draft d
         LEFT JOIN outbox o ON o.id = json_extract(d.data, '$.outbox_id')
         WHERE json_extract(d.data, '$.state') = 'queued'
           AND json_extract(d.data, '$.outbox_id') IS NOT NULL
           AND COALESCE(o.status, 'withdrawn') IN ('sent', 'failed', 'withdrawn')
         ORDER BY d.id",
    )
    .fetch_all(conn)
    .await
    .map_err(other)
}

#[async_trait]
impl Command for ReconcileOutreach {
    const NAME: &'static str = "crm.outreach.reconcile";
    const DESCRIPTION: &'static str = "Move queued outreach messages to sent or failed from the delivery queue, logging each once. Safe to run any time.";
    const PERMISSION: &'static str = DRAFT_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Auto;
    type Input = ReconcileInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _input: ReconcileInput) -> Result<Value, CommandError> {
        no_visitors(ctx, Self::NAME)?;
        // Nothing settled: no write lock taken.
        if settled(self.db.read().await?.conn()).await?.is_empty() {
            return Ok(json!({"sent": 0, "failed": 0}));
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let (mut sent, mut failed) = (0, 0);
        // Re-read under the write lock: two runs may race.
        for (id, status) in settled(tx.conn()).await? {
            let (data, version) =
                rows::record_ref(&mut tx.records(), OutreachDraft::TYPE, &id).await?;
            let draft: OutreachDraft = parse(&data)?;
            let (state, summary) = match status.as_str() {
                "sent" => {
                    sent += 1;
                    ("sent", "پیام به سرویس ارسال تحویل شد")
                }
                "withdrawn" => ("rejected", "پیام پیش از رفتن پس گرفته شد: گفته تماس نگیرید"),
                _ => {
                    failed += 1;
                    ("failed", "ارسال پیام ناموفق بود")
                }
            };
            set_draft(&mut tx, ctx, &id, data, version, json!({"state": state})).await?;
            activity(
                &mut tx,
                ctx,
                &draft.opportunity,
                "note",
                summary,
                &draft.asset_tag,
                None,
            )
            .await?;
        }
        tx.commit().await?;
        Ok(json!({"sent": sent, "failed": failed}))
    }
}

// ----------------------------------------------------------- settings_set

/// `crm.outreach.settings_set` input: only the fields to change. Each is
/// merged over the stored row (or the defaults when none exists), then the
/// whole row is validated as the entity.
#[derive(Debug, Default, Deserialize, serde::Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SettingsPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cold_sms_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub optout_line: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daily_cap: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quiet_from_hour: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quiet_to_hour: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recontact_days: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_base: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pulse_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub followup_asset_tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_followups: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stale_days: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub referral_asset_tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub referral_after_days: Option<u32>,
}

/// A follow-up tag is empty (no follow-up) or the `growth_asset.tag` shape.
fn followup_tag_ok(tag: &str) -> bool {
    tag.is_empty()
        || ((3..=40).contains(&tag.len())
            && !tag.starts_with('-')
            && tag
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
}

pub struct SetOutreachSettings {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for SetOutreachSettings {
    const NAME: &'static str = "crm.outreach.settings_set";
    const DESCRIPTION: &'static str = "The founder sets the outreach rules (cold SMS, opt-out line, daily cap, quiet hours, time zone, re-contact days, link base, the follow-up pulse, and the referral ask on won deals: its message tag and the days to wait after closing); fields left out keep their stored value. Returns the stored settings.";
    const PERMISSION: &'static str = "crm_outreach_settings:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SettingsPatch;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: SettingsPatch) -> Result<Value, CommandError> {
        if input.max_followups.is_some_and(|n| n > 10) {
            return Ok(refused("max_followups_range"));
        }
        if input.stale_days.is_some_and(|n| !(1..=365).contains(&n)) {
            return Ok(refused("stale_days_range"));
        }
        if input
            .followup_asset_tag
            .as_deref()
            .is_some_and(|t| !followup_tag_ok(t))
        {
            return Ok(refused("followup_tag_shape"));
        }
        if input
            .referral_after_days
            .is_some_and(|n| !(1..=365).contains(&n))
        {
            return Ok(refused("referral_days_range"));
        }
        if input
            .referral_asset_tag
            .as_deref()
            .is_some_and(|t| !followup_tag_ok(t))
        {
            return Ok(refused("referral_tag_shape"));
        }
        let mut tx = self.db.write(Self::NAME).await?;
        // One row at most: `crm_crm_outreach_settings_key_uq`.
        let one = Find::all().limit(1);
        let existing = tx.records().find(OutreachSettings::TYPE, &one).await?.pop();
        // The stored settings (defaults filled in) with the input over them.
        let mut data = serde_json::to_value(stored_settings(tx.conn()).await?).map_err(other)?;
        if let Value::Object(patch) = serde_json::to_value(&input).map_err(other)? {
            for (k, v) in patch {
                data[k] = v;
            }
        }
        match existing {
            Some(row) => {
                let id = row["id"].as_str().unwrap_or_default();
                let version = row["version"].as_i64().unwrap_or_default();
                tx.update(ctx, OutreachSettings::TYPE, id, data, version)
                    .await?;
            }
            None => {
                tx.create(ctx, OutreachSettings::TYPE, data).await?;
            }
        }
        let stored = stored_settings(tx.conn()).await?;
        tx.commit().await?;
        Ok(serde_json::to_value(stored).map_err(other)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_refusal_code_has_a_persian_label() {
        for code in [
            "do_not_contact",
            "cold_sms_disabled",
            "needs_mobile",
            "needs_bale_id",
            "demo_missing",
            "link_base_missing",
            "wrong_state",
            "stale_draft",
            "cap_daily",
            "quiet_hours",
            "recontact",
            "contact_mismatch",
            "asset_missing",
            "body_too_long",
            "placeholder_unfilled",
            "limits_unavailable",
        ] {
            let label = refusal_label(code);
            assert!(!label.is_ascii(), "{code}: {label}");
        }
        assert_eq!(refusal_label("new_code"), "new_code");
    }

    #[test]
    fn placeholders_are_found() {
        assert!(has_placeholder("a {demo_link} b"));
        assert!(has_placeholder("{x}"));
        assert!(!has_placeholder("a { b } {} {A} {unclosed"));
        assert!(!has_placeholder("کلینیک {آفتاب}"));
    }

    #[test]
    fn masks_show_only_the_tail() {
        assert_eq!(
            mask(Channel::Sms, "09121234567").as_deref(),
            Some("***4567")
        );
        assert_eq!(mask(Channel::Bale, "551234777").as_deref(), Some("***777"));
        assert_eq!(mask(Channel::Bale, "77").as_deref(), Some("***"));
        assert_eq!(mask(Channel::Manual, "x"), None);
    }

    #[test]
    fn fill_refuses_unknown_and_missing() {
        let s = OutreachSettings {
            link_base: "https://example.ir/".into(),
            ..OutreachSettings::default()
        };
        let opp = json!({"demo_tag": "abcdef012345"});
        assert_eq!(
            fill("{business}: {demo_link}", "ک", &opp, &s, None).as_deref(),
            Ok("ک: https://example.ir/d/abcdef012345")
        );
        assert_eq!(
            fill("{name}", "ک", &opp, &s, None),
            Err("placeholder_unfilled")
        );
        assert_eq!(
            fill("{demo_link}", "ک", &json!({}), &s, None),
            Err("demo_missing")
        );
        let long = "x".repeat(1001);
        assert_eq!(fill(&long, "ک", &opp, &s, None), Err("body_too_long"));
        // A business name with braces is never read as a placeholder.
        assert_eq!(
            fill("{business}", "{demo_link}", &opp, &s, None).as_deref(),
            Ok("{demo_link}")
        );
    }
}
