//! The proactive agent, slice 1 (issue 628): three fixed rules that put one
//! card in the inbox each, with a ready Persian message. No model call. Each
//! rule is off until the owner switches it on, and nothing is sent without the
//! owner's tap: a card is a proposal that runs one pinned command, and that
//! command checks the case again before it sends.
//!
//! The rules: a visitor's request nobody answered; a booking still waiting
//! for approval the evening before; a sent offer whose page was opened and
//! that nobody answered. A case gets one card ever, and a site at most
//! [`ProactiveSettings::daily_max`] cards a day.
//!
//! A request is due after clock hours and an offer after clock days. Where the
//! clinic's working hours are written, they decide only when such a card
//! appears: at the next opening once it is due.
//!
//! It is the engine's: it reads what waits by each module's named read. The
//! cards send no message to the owner themselves; they are counted by the
//! inbox like any proposal.

use crate::store::proactive as store;
use async_trait::async_trait;
use chrono::{DateTime, Datelike, Duration, Utc};
use chrono_tz::Tz;
use karb_core::clock::to_db;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::jobs::{JobDecl, Lane};
use karb_core::module::ModuleRegistry;
use karb_core::module_db::Read;
use karb_core::proposal::{NewProposal, Proposals, Provenance};
use karb_core::settings::{SettingsGroup, SettingsStore};
use karb_core::types::phone::normalize_ir_mobile;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use std::sync::{Arc, OnceLock, Weak};

/// The proposals' origin; the dashboard words the buttons of these cards.
pub const ORIGIN: &str = "proactive";
/// The most cards that may wait undecided at once.
pub const MAX_PENDING: u32 = 100;
pub const JOB: JobDecl = JobDecl {
    name: "proactive.scan",
    command: "proactive.scan",
    every: std::time::Duration::from_secs(600),
    perms: &[
        "proactive:system",
        "lead:system",
        "lead:write",
        "booking:write",
        "crm_opportunity:write",
    ],
    lane: Lane::Default,
};

/// Settings group `proactive`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
#[schemars(extend("x-order" = [
    "lead_enabled", "lead_wait_hours", "booking_enabled", "booking_hour",
    "offer_enabled", "offer_days", "daily_max"
]))]
pub struct ProactiveSettings {
    #[schemars(extend(
        "x-label" = "درخواست بی‌پاسخ",
        "x-widget" = "boolean",
        "x-hint" = "برای درخواستی که جواب نگرفته یک کارت با پیام آماده در صندوق تأیید می‌آید. تا «بفرست» را نزنید چیزی فرستاده نمی‌شود."
    ))]
    pub lead_enabled: bool,
    #[schemars(
        range(min = 24, max = 168),
        extend(
            "x-label" = "چند ساعت بی‌پاسخ بماند",
            "x-widget" = "number",
            "x-hint" = "همهٔ ساعت‌های شبانه‌روز شمرده می‌شود. اگر ساعت کاری نوبت‌دهی نوشته شده باشد، کارت تنها در ساعت کاری می‌آید."
        )
    )]
    pub lead_wait_hours: u32,
    #[schemars(extend(
        "x-label" = "نوبت تأییدنشدهٔ فردا",
        "x-widget" = "boolean",
        "x-hint" = "عصرِ روز قبل، برای نوبتی که هنوز منتظر تأیید است. «بفرست» نوبت را تأیید می‌کند و یک پیامک به بیمار می‌فرستد."
    ))]
    pub booking_enabled: bool,
    #[schemars(
        range(min = 8, max = 21),
        extend(
            "x-label" = "ساعت کارت نوبت",
            "x-widget" = "number",
            "x-hint" = "به وقت سایت. در ساعت سکوتِ پیامک کارتی ساخته نمی‌شود."
        )
    )]
    pub booking_hour: u32,
    #[schemars(extend(
        "x-label" = "پیشنهادِ بازشدهٔ بی‌پاسخ",
        "x-widget" = "boolean",
        "x-hint" = "وقتی صفحهٔ پیشنهادی که فرستاده‌اید باز شده و پاسخی نیامده. باز شدن صفحه یعنی خوانده شدن نیست؛ پیام‌رسان‌ها هم پیوند را باز می‌کنند."
    ))]
    pub offer_enabled: bool,
    #[schemars(
        range(min = 1, max = 30),
        extend(
            "x-label" = "چند روز پس از باز شدن",
            "x-widget" = "number",
            "x-hint" = "روزهای تقویمی شمرده می‌شود (هر روز ۲۴ ساعت). اگر ساعت کاری نوبت‌دهی نوشته شده باشد، کارت تنها در ساعت کاری می‌آید."
        )
    )]
    pub offer_days: u32,
    #[schemars(
        range(min = 1, max = 20),
        extend("x-label" = "سقف کارت در روز", "x-widget" = "number")
    )]
    pub daily_max: u32,
}

impl Default for ProactiveSettings {
    fn default() -> Self {
        ProactiveSettings {
            lead_enabled: false,
            lead_wait_hours: 24,
            booking_enabled: false,
            booking_hour: 17,
            offer_enabled: false,
            offer_days: 3,
            daily_max: 5,
        }
    }
}

impl SettingsGroup for ProactiveSettings {
    const GROUP: &'static str = "proactive";
    const LABEL: &'static str = "پیگیری پیشنهادی";
    const AUDIT_VALUES: &'static [&'static str] = &[
        "lead_enabled",
        "lead_wait_hours",
        "booking_enabled",
        "booking_hour",
        "offer_enabled",
        "offer_days",
        "daily_max",
    ];
}

/// A card to file.
struct Card {
    rule: &'static str,
    subject: String,
    /// The number the message would go to; kept only hashed.
    phone: String,
    command: &'static str,
    input: Value,
    summary: String,
    ttl: Duration,
    /// Codes of the outreach rules that mean: file no card now.
    skip_held: &'static [&'static str],
}

const NEVER: &[&str] = &["do_not_contact", "needs_mobile", "unreadable_no"];

/// A rule whose module says who waits.
struct Rule {
    rule: &'static str,
    read: &'static str,
    command: &'static str,
    skip_held: &'static [&'static str],
    /// The command that claims a case before its card is filed.
    claim: Option<&'static str>,
    /// The workflow that drafts the same message: while it is on the rule
    /// rests, and a case it already had gets no card.
    rival: Option<&'static str>,
}

const OFFER: Rule = Rule {
    rule: "offer",
    read: "crm.offers_unanswered",
    command: "crm.offer.nudge",
    skip_held: NEVER,
    claim: None,
    rival: None,
};

const LEAD: Rule = Rule {
    rule: "lead",
    read: "leads.unanswered",
    command: "lead.followup.send",
    skip_held: NEVER,
    claim: Some("lead.followup.claim"),
    rival: Some("lead_follow_up"),
};

fn hash(phone: &str) -> String {
    let normal = normalize_ir_mobile(phone).unwrap_or_else(|| phone.to_owned());
    Sha256::digest(normal.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// `proactive.scan`.
pub struct Scan {
    pub pool: SqlitePool,
    pub settings: Arc<SettingsStore>,
    pub modules: ModuleRegistry,
    pub proposals: Proposals,
    /// Bound once the registry exists.
    pub commands: Arc<OnceLock<Weak<Commands>>>,
    pub tz: Tz,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScanInput {}

/// One run: the day, the ceiling and the registry.
struct Run {
    day: String,
    daily_max: i64,
    filed: u32,
    /// Of the rule at work: the rows that could be looked at, and those left out.
    went: u32,
    left: u32,
    /// Those left out by the rules before it, and the rules of which none went.
    skipped: u32,
    failed: Vec<&'static str>,
}

/// A row that can't be read or used, and why, in words for the log.
#[derive(Debug)]
struct BadRow(String);

impl std::fmt::Display for BadRow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for BadRow {}

/// A bad row when the error is about what it holds; any other error stays what
/// it is and stops the scan.
fn bad_row(e: CommandError) -> anyhow::Error {
    match (e.row_fault(), e) {
        (Some(why), _) => BadRow(why).into(),
        (None, CommandError::Other(e)) => e,
        (None, e) => e.into(),
    }
}

impl Run {
    /// Notes how one row went. A bad one is counted and named by its id, and
    /// the others go on.
    fn row(
        &mut self,
        rule: &'static str,
        id: &str,
        went: anyhow::Result<()>,
    ) -> anyhow::Result<()> {
        match went {
            Ok(()) => self.went += 1,
            Err(e) if e.is::<BadRow>() => {
                tracing::warn!(rule, %id, reason = %e, "left out of the proactive scan");
                self.left += 1;
            }
            Err(e) => return Err(e),
        }
        Ok(())
    }

    /// The rule is done. Not one row usable: it has failed.
    fn rule(&mut self, rule: &'static str) {
        if self.left > 0 && self.went == 0 {
            self.failed.push(rule);
        }
        self.skipped += self.left;
        (self.went, self.left) = (0, 0);
    }
}

impl Scan {
    fn registry(&self) -> anyhow::Result<Arc<Commands>> {
        self.commands
            .get()
            .and_then(Weak::upgrade)
            .ok_or_else(|| anyhow::anyhow!("the proactive scan has no command registry"))
    }

    /// Whether the day's ceiling is reached, or this case or person already
    /// had a card.
    async fn taken(&self, run: &Run, card: &Card) -> anyhow::Result<bool> {
        if store::cards_of_day(&self.pool, &run.day).await? >= run.daily_max {
            return Ok(true);
        }
        // A number asked about for a request is not asked about for another
        // one, on any day; and nobody gets two cards on one day.
        let who = hash(&card.phone);
        Ok(store::had_card(&self.pool, card.rule, &card.subject, &who, &run.day).await?)
    }

    /// Files one card, unless the command would refuse it or the rules say
    /// never. Errors name no person.
    async fn file(&self, ctx: &Ctx, run: &mut Run, card: Card) -> anyhow::Result<()> {
        if self.taken(run, &card).await? {
            return Ok(());
        }
        let preview = match self
            .registry()?
            .dry_run(ctx, card.command, card.input.clone())
            .await
        {
            Ok(Some(p)) => p,
            Ok(None) | Err(_) => return Ok(()),
        };
        if preview["held"]
            .as_str()
            .is_some_and(|code| card.skip_held.contains(&code))
        {
            return Ok(());
        }
        let who = hash(&card.phone);
        let claimed =
            store::keep_case(&self.pool, card.rule, &card.subject, &who, &run.day).await?;
        // Another scan filed this case since `taken` looked: nothing new.
        if !claimed {
            return Ok(());
        }
        let key = format!("{}:{}", card.rule, card.subject);
        let filed = self
            .proposals
            .propose(
                ctx,
                NewProposal {
                    origin: ORIGIN,
                    key: &key,
                    command: card.command,
                    input: &card.input,
                    summary: &card.summary,
                    provenance: Provenance::Internal,
                    effect_key: None,
                    ttl: Some(card.ttl),
                },
            )
            .await;
        if let Err(e) = filed {
            store::drop_case(&self.pool, card.rule, &card.subject).await?;
            return Err(e);
        }
        run.filed += 1;
        Ok(())
    }

    /// Files a card for each case the rule's module says is waiting, by its
    /// named read. The command is the rule's, never the row's.
    async fn waiting(
        &self,
        ctx: &Ctx,
        run: &mut Run,
        rule: &Rule,
        narrow: Value,
    ) -> anyhow::Result<()> {
        let told = {
            let mut read = Read::begin(&self.pool).await?;
            let reads = self.modules.screen_reads();
            reads
                .ask_as_host(&mut read, rule.read, narrow)
                .await
                .map_err(|_| anyhow::anyhow!("{} could not be read", rule.read))?
        };
        let now = ctx.clock.now();
        for row in told
            .iter()
            .flat_map(|t| t["waiting"].as_array().into_iter().flatten())
        {
            let text = |name: &str| row[name].as_str().unwrap_or_default().to_owned();
            let subject = text("subject");
            let went = async {
                // The module could not read the case: it gives no input then.
                if text("input").is_empty() {
                    return Err(BadRow(format!("{}: unreadable", rule.rule)).into());
                }
                let ttl = DateTime::parse_from_rfc3339(&text("until"))
                    .map(|until| until.with_timezone(&Utc) - now);
                let (Ok(ttl), Ok(input)) = (ttl, serde_json::from_str(&text("input"))) else {
                    return Ok(());
                };
                if ttl <= Duration::zero() {
                    return Ok(());
                }
                let card = Card {
                    rule: rule.rule,
                    subject: subject.clone(),
                    phone: text("person"),
                    command: rule.command,
                    input,
                    summary: text("summary"),
                    ttl,
                    skip_held: rule.skip_held,
                };
                if rule.rival.is_some() && self.followed_up(rule.command, &card.subject).await? {
                    return Ok(());
                }
                if let Some(claim) = rule.claim {
                    // Asked before the claim, so a full day or a known number
                    // writes nothing.
                    if self.taken(run, &card).await? {
                        return Ok(());
                    }
                    let claimed = self
                        .registry()?
                        .run(ctx, claim, json!({"id": card.subject}))
                        .await
                        .map_err(bad_row)?;
                    if claimed["claimed"] != true {
                        return Ok(());
                    }
                }
                self.file(ctx, run, card).await
            };
            let went = went.await;
            run.row(rule.rule, &subject, went)?;
        }
        Ok(())
    }

    /// The bookings of tomorrow still to approve, from the settings' hour of
    /// this evening.
    async fn bookings(
        &self,
        ctx: &Ctx,
        run: &mut Run,
        settings: &ProactiveSettings,
    ) -> anyhow::Result<()> {
        let now = ctx.clock.now();
        let local = now.with_timezone(&self.tz);
        if chrono::Timelike::hour(&local) < settings.booking_hour {
            return Ok(());
        }
        let Some(tomorrow) = local.date_naive().succ_opt() else {
            return Ok(());
        };
        let day = json!({"day": tomorrow.format("%Y-%m-%d").to_string()});
        let got = self.modules.ask(&self.pool, "appointments.to_approve", day);
        let got = got
            .await
            .map_err(|_| anyhow::anyhow!("tomorrow's bookings or their messages failed"))?
            .unwrap_or_default();
        for b in got["bookings"].as_array().into_iter().flatten() {
            let text = |field: &str| b[field].as_str().unwrap_or_default().to_owned();
            let (id, body) = (text("id"), text("body"));
            let start = b["start_at"]
                .as_str()
                .and_then(|t| DateTime::parse_from_rfc3339(t).ok());
            let why = match start {
                _ if body.is_empty() => Some("booking: unreadable"),
                Some(_) => None,
                None => Some("start_at: no moment"),
            };
            if let Some(why) = why {
                run.row("booking", &id, Err(BadRow(why.to_owned()).into()))?;
                continue;
            }
            let Some(start) = start else { continue };
            let ttl = start.with_timezone(&Utc) - now;
            if ttl <= Duration::zero() {
                run.row("booking", &id, Ok(()))?;
                continue;
            }
            let card = Card {
                rule: "booking",
                phone: text("mobile"),
                command: "appointment.approve_and_tell",
                input: json!({"booking": id, "body": body}),
                summary: format!(
                    "یک نوبتِ فردا هنوز تأیید نشده است. «بفرست» آن را تأیید می‌کند و این پیامک را می‌فرستد:\n{body}"
                ),
                ttl,
                // A card that cannot be sent this evening is no help.
                skip_held: &[
                    "do_not_contact",
                    "needs_mobile",
                    "unreadable_no",
                    "quiet_hours",
                ],
                subject: id.clone(),
            };
            let went = self.file(ctx, run, card).await;
            run.row("booking", &id, went)?;
        }
        Ok(())
    }

    async fn offers(
        &self,
        ctx: &Ctx,
        run: &mut Run,
        settings: &ProactiveSettings,
    ) -> anyhow::Result<()> {
        let narrow = json!({"now": to_db(ctx.clock.now()), "after": settings.offer_days});
        self.waiting(ctx, run, &OFFER, narrow).await
    }

    /// The weekly working hours as written for the clinic's providers: per
    /// weekday, merged ranges in minutes. Empty when none are written.
    async fn hours(&self) -> anyhow::Result<[Vec<(u32, u32)>; 7]> {
        let mut week: [Vec<(u32, u32)>; 7] = Default::default();
        if !self.modules.is_enabled("appointments") {
            return Ok(week);
        }
        let got = self
            .modules
            .ask(&self.pool, "appointments.written_hours", json!({}));
        let got = got.await?.unwrap_or_default();
        let minutes = |t: &str| {
            let (h, m) = t.split_once(':')?;
            Some(h.parse::<u32>().ok()? * 60 + m.parse::<u32>().ok()?)
        };
        for row in got["ranges"].as_array().into_iter().flatten() {
            let of = |field: &str| row[field].as_str().unwrap_or_default();
            let (day, start, end) = (of("weekday"), of("start"), of("end"));
            let day = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"]
                .iter()
                .position(|d| day.eq_ignore_ascii_case(d));
            if let (Some(day), Some(a), Some(b)) = (day, minutes(start), minutes(end))
                && a < b
            {
                week[day].push((a, b));
            }
        }
        for ranges in &mut week {
            ranges.sort_unstable();
            let mut merged: Vec<(u32, u32)> = Vec::new();
            for &(a, b) in ranges.iter() {
                match merged.last_mut() {
                    Some(last) if a <= last.1 => last.1 = last.1.max(b),
                    _ => merged.push((a, b)),
                }
            }
            *ranges = merged;
        }
        Ok(week)
    }

    /// Whether a card that is due may appear at `now`: within the working
    /// hours where they are written, else at any time.
    async fn open_at(&self, now: DateTime<Utc>) -> anyhow::Result<bool> {
        let week = self.hours().await?;
        if week.iter().all(Vec::is_empty) {
            return Ok(true);
        }
        let local = now.with_timezone(&self.tz);
        let minute = chrono::Timelike::hour(&local) * 60 + chrono::Timelike::minute(&local);
        Ok(week[local.weekday().num_days_from_monday() as usize]
            .iter()
            .any(|&(a, b)| a <= minute && minute < b))
    }

    /// Whether a drafted follow-up of `command` already had this request.
    async fn followed_up(&self, command: &str, id: &str) -> anyhow::Result<bool> {
        if self.proposals.had(command, id, ORIGIN).await? {
            return Ok(true);
        }
        Ok(store::approval_asked(&self.pool, command, id).await?)
    }

    /// The requests nobody answered, unless the drafted follow-up is on: then
    /// they are its job.
    async fn leads(
        &self,
        ctx: &Ctx,
        run: &mut Run,
        settings: &ProactiveSettings,
    ) -> anyhow::Result<()> {
        if let Some(rival) = LEAD.rival
            && store::workflow_on(&self.pool, rival).await?
        {
            return Ok(());
        }
        let narrow = json!({"now": to_db(ctx.clock.now()), "after": settings.lead_wait_hours});
        self.waiting(ctx, run, &LEAD, narrow).await
    }
}

#[async_trait]
impl Command for Scan {
    const NAME: &'static str = "proactive.scan";
    const DESCRIPTION: &'static str = "System only: files the inbox cards of the three follow-up rules that are switched on. Sends nothing.";
    const PERMISSION: &'static str = "proactive:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ScanInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _: ScanInput) -> Result<Value, CommandError> {
        let settings: ProactiveSettings = self.settings.get_typed().await?;
        let mut run = Run {
            day: ctx
                .clock
                .now()
                .with_timezone(&self.tz)
                .format("%Y-%m-%d")
                .to_string(),
            daily_max: i64::from(settings.daily_max),
            filed: 0,
            went: 0,
            left: 0,
            skipped: 0,
            failed: Vec::new(),
        };
        // The booking first: it has only this evening.
        if settings.booking_enabled && self.modules.is_enabled("appointments") {
            self.bookings(ctx, &mut run, &settings).await?;
            run.rule("booking");
        }
        let open = self.open_at(ctx.clock.now()).await?;
        if open && settings.offer_enabled && self.modules.is_enabled("crm") {
            self.offers(ctx, &mut run, &settings).await?;
            run.rule("offer");
        }
        if open && settings.lead_enabled && self.modules.is_enabled("leads") {
            self.leads(ctx, &mut run, &settings).await?;
            run.rule("lead");
        }
        if !run.failed.is_empty() {
            let (rules, all) = (run.failed.join(", "), run.skipped);
            let e = anyhow::anyhow!("not one row of {rules} could be used; left out: {all}");
            return Err(e.into());
        }
        let mut out = json!({ "filed": run.filed });
        if run.skipped > 0 {
            out["skipped"] = json!(run.skipped);
        }
        Ok(out)
    }
}

/// The scan that offers the owner cards. The returned cell is filled with the
/// finished registry.
pub async fn register(
    commands: &mut Commands,
    tz: Tz,
    pool: &SqlitePool,
    settings: &Arc<SettingsStore>,
    modules: &ModuleRegistry,
    proposals: &Proposals,
) -> anyhow::Result<Arc<OnceLock<Weak<Commands>>>> {
    // Its own table: the cases that had a card.
    store::setup(pool).await?;
    proposals.limit(ORIGIN, MAX_PENDING);
    let scan_commands = Arc::new(OnceLock::new());
    commands.register(Scan {
        pool: pool.clone(),
        settings: settings.clone(),
        modules: modules.clone(),
        proposals: proposals.clone(),
        commands: scan_commands.clone(),
        tz,
    });
    Ok(scan_commands)
}
