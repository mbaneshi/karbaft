//! The owner's morning brief: one short message a day, after the hour the
//! owner sets (site time zone), to the owner's own alert target on one
//! channel: the linked Bale chat, or the SMS number only when no chat is
//! linked (`notify::owner_via`). Off until switched on. It holds counts only,
//! and by Bale dashboard links, never anything a visitor typed. No model call.
//!
//! While it is on, the inbox's "N items wait" notice is held ([`notice_inbox`])
//! and that number stands in the brief.
//!
//! It lives here, in the server, because it reads across modules: a module may
//! read only its own tables (ADR 0022), and the kernel names no industry. The
//! server is where the modules are put together.
//!
//! The `brief.send` job runs every few minutes. A day is decided once, by one
//! `brief.sent` or `brief.quiet` event written in the same transaction as the
//! queued message, so a restart or a second run never sends it again.

use async_trait::async_trait;
use chrono::{DateTime, Duration, Timelike, Utc};
use chrono_tz::Tz;
use karb_core::command::{Autonomy, Command, CommandError};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_core::inbox::{Inbox, InboxItem, InboxSource};
use karb_core::jalali::persian_digits;
use karb_core::jobs::{JobDecl, Lane};
use karb_core::module::ModuleRegistry;
use karb_core::notify;
use karb_core::settings::{SettingsGroup, SettingsStore};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

/// The brief goes out within this many hours of the set hour. A site that was
/// down the whole window, or switched the brief on later in the day, waits for
/// tomorrow: a "morning" message never arrives at night.
pub const WINDOW_HOURS: u32 = 3;

/// The longest Bale message, in characters. Past it, the links of the single
/// lines give way to one link to the dashboard.
pub const MAX_CHARS: usize = 300;

/// The longest SMS: two parts of a Persian (UCS-2) message, 67 units each.
/// Past it, the ages are left out. It never holds a link.
pub const SMS_MAX_UNITS: usize = 134;

const TITLE: &str = "گزارش صبح";
const QUIET: &str = "گزارش صبح: امروز چیز تازه‌ای منتظر شما نیست.";
const ENTITY: &str = "brief";
const SENT: &str = "brief.sent";
/// A day that had nothing to say and no quiet line: decided, nothing queued.
const QUIET_DAY: &str = "brief.quiet";

pub const JOB: JobDecl = JobDecl {
    name: "brief.send",
    command: "brief.send",
    every: std::time::Duration::from_secs(600),
    perms: &["brief:system"],
    lane: Lane::Default,
};

/// Settings group `brief`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
#[schemars(extend("x-order" = ["enabled", "hour", "quiet_line"]))]
pub struct BriefSettings {
    #[schemars(extend(
        "x-label" = "گزارش صبحگاهی",
        "x-widget" = "boolean",
        "x-hint" = "روزی یک پیام کوتاه، فقط از یک راه: اگر گفتگوی بله در «اعلان‌ها» وصل باشد از بله، وگرنه با پیامک (بدون پیوند). نام و شمارهٔ کسی در آن نیست. تا روشن است، خبر «مورد منتظر تأیید» جدا فرستاده نمی‌شود و عددش در همین گزارش می‌آید."
    ))]
    pub enabled: bool,
    /// The hour of the day, in the site's time zone.
    #[schemars(
        range(min = 0, max = 23),
        extend(
            "x-label" = "ساعت ارسال",
            "x-widget" = "number",
            "x-hint" = "از ۰ تا ۲۳، به وقت سایت."
        )
    )]
    pub hour: u32,
    #[schemars(extend(
        "x-label" = "روز بی‌خبر هم یک خط بفرست",
        "x-widget" = "boolean",
        "x-hint" = "خاموش: روزی که چیزی منتظر شما نیست، پیامی نمی‌آید."
    ))]
    pub quiet_line: bool,
}

impl Default for BriefSettings {
    fn default() -> Self {
        BriefSettings {
            enabled: false,
            hour: 8,
            quiet_line: false,
        }
    }
}

impl SettingsGroup for BriefSettings {
    const GROUP: &'static str = "brief";
    const LABEL: &'static str = "گزارش صبحگاهی";
    const AUDIT_VALUES: &'static [&'static str] = &["enabled", "hour", "quiet_line"];
}

/// One thing that waits: what the owner reads, the same without its age (for
/// a long SMS), and its dashboard path.
struct Line {
    text: String,
    bare: String,
    path: &'static str,
}

impl Line {
    /// `what` is the count with its noun; `age` how long the oldest waited.
    fn new(what: String, age: Option<String>, path: &'static str) -> Line {
        let text = match age {
            Some(age) => format!("{what}، قدیمی‌ترین {age}"),
            None => what.clone(),
        };
        Line {
            text,
            bare: what,
            path,
        }
    }
}

/// The SMS form: no links, within [`SMS_MAX_UNITS`].
fn sms_message(lines: &[Line]) -> String {
    let join = |texts: Vec<&str>| format!("{TITLE}\n{}", texts.join("\n"));
    let full = join(lines.iter().map(|l| l.text.as_str()).collect());
    if full.encode_utf16().count() <= SMS_MAX_UNITS {
        return full;
    }
    join(lines.iter().map(|l| l.bare.as_str()).collect())
}

/// The inbox as `inbox.notice` counts it: empty while the brief is on, so the
/// owner is not told twice; as it is while the brief is off.
pub fn notice_inbox(
    sources: Vec<Arc<dyn InboxSource>>,
    settings: Arc<SettingsStore>,
) -> anyhow::Result<Arc<Inbox>> {
    let held = sources
        .into_iter()
        .map(|inner| {
            Arc::new(HeldWhileBriefOn {
                inner,
                settings: settings.clone(),
            }) as Arc<dyn InboxSource>
        })
        .collect();
    Ok(Arc::new(Inbox::new(held)?))
}

struct HeldWhileBriefOn {
    inner: Arc<dyn InboxSource>,
    settings: Arc<SettingsStore>,
}

#[async_trait]
impl InboxSource for HeldWhileBriefOn {
    fn name(&self) -> &'static str {
        self.inner.name()
    }

    async fn waiting(&self, ctx: &Ctx, limit: u32) -> anyhow::Result<Vec<InboxItem>> {
        self.inner.waiting(ctx, limit).await
    }

    async fn count(&self) -> anyhow::Result<u64> {
        if self.settings.get_typed::<BriefSettings>().await?.enabled {
            return Ok(0);
        }
        self.inner.count().await
    }
}

/// `brief.send`.
pub struct SendBrief {
    pub pool: SqlitePool,
    pub settings: Arc<SettingsStore>,
    pub modules: ModuleRegistry,
    pub inbox: Arc<Inbox>,
    pub base_url: url::Url,
    pub tz: Tz,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SendBriefInput {}

fn fa(n: i64) -> String {
    persian_digits(&n.to_string())
}

/// How long the oldest has waited: whole days, or hours within the first day.
fn age(oldest: Option<&str>, now: DateTime<Utc>) -> String {
    let since = oldest
        .and_then(|t| DateTime::parse_from_rfc3339(t).ok())
        .map_or_else(Duration::zero, |t| now - t.with_timezone(&Utc));
    if since.num_days() >= 1 {
        format!("{} روز", fa(since.num_days()))
    } else {
        format!("{} ساعت", fa(since.num_hours().max(1)))
    }
}

impl SendBrief {
    async fn decided(conn: &mut sqlx::SqliteConnection, day: &str) -> Result<bool, anyhow::Error> {
        let found: Option<i64> = sqlx::query_scalar(
            "SELECT 1 FROM event_log
             WHERE entity_type = 'brief' AND entity_id = ? LIMIT 1",
        )
        .bind(day)
        .fetch_optional(conn)
        .await?;
        Ok(found.is_some())
    }

    /// What waits this morning. A module that is off is left out.
    async fn lines(&self, now: DateTime<Utc>, today: &str) -> anyhow::Result<Vec<Line>> {
        let mut lines = Vec::new();
        if self.modules.is_enabled("leads") {
            let (n, oldest): (i64, Option<String>) = sqlx::query_as(
                "SELECT COUNT(*), MIN(created_at) FROM leads_lead
                 WHERE COALESCE(json_extract(data, '$.status'), 'new') = 'new'",
            )
            .fetch_one(&self.pool)
            .await?;
            if n > 0 {
                lines.push(Line::new(
                    format!("{} درخواست بی‌پاسخ", fa(n)),
                    Some(age(oldest.as_deref(), now)),
                    "admin/e/lead",
                ));
            }
        }
        if self.modules.is_enabled("shop") {
            let (n, oldest): (i64, Option<String>) = sqlx::query_as(
                "SELECT COUNT(*), MIN(created_at) FROM shop_shop_request
                 WHERE COALESCE(json_extract(data, '$.status'), 'new') = 'new'",
            )
            .fetch_one(&self.pool)
            .await?;
            if n > 0 {
                lines.push(Line::new(
                    format!("{} درخواست خرید تازه", fa(n)),
                    Some(age(oldest.as_deref(), now)),
                    "admin/e/shop_request",
                ));
            }
        }
        if self.modules.is_enabled("appointments") {
            let n: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM appointments_booking
                 WHERE json_extract(data, '$.local_date') = ?
                   AND json_extract(data, '$.status')
                       IN ('booked', 'confirmed', 'pending_approval')",
            )
            .bind(today)
            .fetch_one(&self.pool)
            .await?;
            if n > 0 {
                lines.push(Line::new(
                    format!("{} نوبت امروز", fa(n)),
                    None,
                    "admin/appointments",
                ));
            }
        }
        // The inbox already leaves out the sources of modules that are off.
        let waiting = i64::try_from(self.inbox.count().await)?;
        if waiting > 0 {
            lines.push(Line::new(
                format!("{} مورد در صندوق تأیید", fa(waiting)),
                None,
                "admin/inbox",
            ));
        }
        Ok(lines)
    }

    fn message(&self, lines: &[Line]) -> anyhow::Result<String> {
        let mut full = TITLE.to_owned();
        for l in lines {
            full.push_str(&format!("\n{}: {}", l.text, self.base_url.join(l.path)?));
        }
        if full.chars().count() <= MAX_CHARS {
            return Ok(full);
        }
        let mut short = TITLE.to_owned();
        for l in lines {
            short.push('\n');
            short.push_str(&l.text);
        }
        short.push('\n');
        short.push_str(self.base_url.join("admin/")?.as_str());
        Ok(short)
    }
}

#[async_trait]
impl Command for SendBrief {
    const NAME: &'static str = "brief.send";
    const DESCRIPTION: &'static str =
        "Sends the owner the morning brief, once a day, if it is switched on and due.";
    const PERMISSION: &'static str = "brief:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SendBriefInput;
    type Output = Value;

    /// Nothing is written while the brief is off, outside its hours, or while
    /// no alert channel is set up (a channel linked within the window still
    /// gets today's).
    async fn execute(&self, ctx: &Ctx, _: SendBriefInput) -> Result<Value, CommandError> {
        let nothing = json!({"sent": 0});
        let settings: BriefSettings = self.settings.get_typed().await?;
        if !settings.enabled {
            return Ok(nothing);
        }
        let now = ctx.clock.now();
        let local = now.with_timezone(&self.tz);
        if local.hour() < settings.hour || local.hour() >= settings.hour + WINDOW_HOURS {
            return Ok(nothing);
        }
        let today = local.date_naive().format("%Y-%m-%d").to_string();
        {
            let mut conn = self.pool.acquire().await.map_err(anyhow::Error::from)?;
            if Self::decided(&mut conn, &today).await? {
                return Ok(nothing);
            }
        }
        // Read before the write lock: the inbox reads on its own connections.
        let lines = self.lines(now, &today).await?;
        // The Bale text and the SMS text; which one goes is decided below.
        let texts = if !lines.is_empty() {
            Some((self.message(&lines)?, sms_message(&lines)))
        } else if settings.quiet_line {
            Some((QUIET.to_owned(), QUIET.to_owned()))
        } else {
            None
        };
        let mut tx = self
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(anyhow::Error::from)?;
        if Self::decided(&mut tx, &today).await? {
            return Ok(nothing);
        }
        // One channel: Bale, and SMS only when no Bale chat is linked.
        if let Some((bale, sms)) = &texts
            && !notify::owner_via(&mut tx, ctx, bale, true, false).await?
            && !notify::owner_via(&mut tx, ctx, sms, false, true).await?
        {
            return Ok(nothing);
        }
        let sent = i64::from(texts.is_some());
        eventlog::append(
            &mut tx,
            ctx,
            Some(Self::NAME),
            NewEvent {
                entity_type: ENTITY,
                entity_id: &today,
                event: if texts.is_some() { SENT } else { QUIET_DAY },
                before: None,
                after: Some(json!({ "lines": lines.len() })),
                changed: None,
            },
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(json!({ "sent": sent }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_sms_drops_the_ages_and_fits_two_parts() {
        let big = || fa(1_234_567);
        let lines: Vec<Line> = [
            "درخواست بی‌پاسخ",
            "درخواست خرید تازه",
            "نوبت امروز",
            "مورد در صندوق تأیید",
        ]
        .into_iter()
        .map(|noun| {
            Line::new(
                format!("{} {noun}", big()),
                Some(format!("{} روز", big())),
                "admin/inbox",
            )
        })
        .collect();
        let text = sms_message(&lines);
        assert!(text.encode_utf16().count() <= SMS_MAX_UNITS, "{text}");
        assert!(!text.contains("قدیمی‌ترین"), "{text}");
        assert!(text.contains("صندوق تأیید"), "{text}");
    }
}
