//! The owner's morning brief: one short message a day, after the hour the
//! owner sets (site time zone), to the owner's own alert target on one
//! channel: the linked Bale chat, or the SMS number only when no chat is
//! linked (`notify::owner_via`). Off until switched on. It holds counts only,
//! and by Bale dashboard links, never anything a visitor typed. No model call.
//! An SMS costs money, so a quiet morning sends none: the quiet line goes by
//! Bale only.
//!
//! On a day whose brief was sent, the inbox's "N items wait" notice is held
//! until that brief's window ends ([`notice_inbox`]): the number is already in
//! the brief. A missed, failed or late brief holds nothing.
//!
//! Each number is the one its link's screen shows. A part that cannot be read
//! costs its own line, and the message says so.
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
use karb_core::clock::{Clock, to_db};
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

/// The brief goes out within this many hours of the set hour, across midnight
/// when the hour is late. A site that was down the whole window, or switched
/// the brief on after it, waits for the next day.
pub const WINDOW_HOURS: u32 = 3;

/// The longest Bale message, in characters. Past it, the links of the single
/// lines give way to one link to the dashboard.
pub const MAX_CHARS: usize = 300;

/// The longest SMS: two parts of a Persian (UCS-2) message, 67 units each.
/// Past it, the ages are left out, then the inbox's last word. It never holds
/// a link.
pub const SMS_MAX_UNITS: usize = 134;

const TITLE: &str = "گزارش صبح";
const QUIET: &str = "گزارش صبح: امروز چیز تازه‌ای منتظر شما نیست.";
/// How to stop it; the last words of every brief.
const STOP: &str = "برای قطع: تنظیمات ← گزارش صبحگاهی";
/// A part that could not be read, so the owner does not take silence for none.
const UNREAD: &str = "بخشی خوانده نشد؛ داشبورد را ببینید";
const UNREAD_BARE: &str = "بخشی خوانده نشد";
/// The inbox line's last word, the first words a too long SMS gives up.
const APPROVAL: &str = " تأیید";
/// The inbox screen shows at most this many (`INBOX_LIMIT`), then «۱۰۰+».
const INBOX_SHOWN: u64 = karb_core::inbox::INBOX_LIMIT as u64;
const ENTITY: &str = "brief";
const SENT: &str = "brief.sent";
/// A day that had nothing to say and no quiet line to send (the switch off, or
/// no Bale chat): decided, nothing queued.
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
        "x-hint" = "روزی یک پیام کوتاه، فقط از یک راه: اگر گفتگوی بله در «اعلان‌ها» وصل باشد از بله، وگرنه با پیامک (بدون پیوند). نام و شمارهٔ کسی در آن نیست. روزی که گزارش فرستاده شود، تا پایان سه ساعت پس از ساعت ارسال، خبر «مورد منتظر تأیید» جدا نمی‌آید؛ عددش در گزارش است."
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
        "x-hint" = "خاموش: روزی که چیزی منتظر شما نیست، پیامی نمی‌آید. روشن: آن یک خط فقط از بله می‌آید، نه با پیامک."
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

/// One thing that waits: what the owner reads, a form without its age (for a
/// long SMS), and its dashboard path.
struct Line {
    text: String,
    bare: String,
    path: &'static str,
}

impl Line {
    fn new(text: String, bare: String, path: &'static str) -> Line {
        Line { text, bare, path }
    }

    fn unread() -> Line {
        Line::new(UNREAD.to_owned(), UNREAD_BARE.to_owned(), "admin/")
    }
}

/// A count of visitor requests and how long the oldest has waited.
fn request_line(
    n: i64,
    noun: &str,
    short: &str,
    oldest: Option<&str>,
    now: DateTime<Utc>,
    path: &'static str,
) -> Line {
    Line::new(
        format!("{} {noun}، قدیمی‌ترین {}", fa(n), age(oldest, now)),
        format!("{} {short}", fa(n)),
        path,
    )
}

fn bookings_line(n: i64) -> Line {
    let text = format!("{} نوبت امروز", fa(n));
    Line::new(text.clone(), text, "admin/appointments")
}

/// The inbox's line; past what its screen shows, «۱۰۰+».
fn inbox_line(waiting: u64) -> Line {
    let n = if waiting >= INBOX_SHOWN {
        format!("{}+", persian_digits(&INBOX_SHOWN.to_string()))
    } else {
        persian_digits(&waiting.to_string())
    };
    let text = format!("{n} مورد در صندوق{APPROVAL}");
    Line::new(text.clone(), text, "admin/inbox")
}

/// The SMS form: no links, within [`SMS_MAX_UNITS`].
fn sms_message(lines: &[Line]) -> String {
    let join = |texts: Vec<&str>| format!("{TITLE}\n{}\n{STOP}", texts.join("\n"));
    let full = join(lines.iter().map(|l| l.text.as_str()).collect());
    if full.encode_utf16().count() <= SMS_MAX_UNITS {
        return full;
    }
    let bare = join(lines.iter().map(|l| l.bare.as_str()).collect());
    if bare.encode_utf16().count() <= SMS_MAX_UNITS {
        return bare;
    }
    // Only the inbox gives up words: the requests keep their nouns.
    join(
        lines
            .iter()
            .map(|l| l.bare.strip_suffix(APPROVAL).unwrap_or(&l.bare))
            .collect(),
    )
}

/// The inbox as `inbox.notice` counts it: empty while a sent brief's window
/// is open and the brief is still on; as it is at every other time.
pub fn notice_inbox(
    sources: Vec<Arc<dyn InboxSource>>,
    settings: Arc<SettingsStore>,
    pool: SqlitePool,
    clock: Arc<dyn Clock>,
) -> anyhow::Result<Arc<Inbox>> {
    let held = sources
        .into_iter()
        .map(|inner| {
            Arc::new(HeldDuringBrief {
                inner,
                settings: settings.clone(),
                pool: pool.clone(),
                clock: clock.clone(),
            }) as Arc<dyn InboxSource>
        })
        .collect();
    Ok(Arc::new(Inbox::new(held)?))
}

struct HeldDuringBrief {
    inner: Arc<dyn InboxSource>,
    settings: Arc<SettingsStore>,
    pool: SqlitePool,
    clock: Arc<dyn Clock>,
}

impl HeldDuringBrief {
    /// Whether a brief that carries the inbox's number was sent and its
    /// window is still open.
    async fn held(&self) -> anyhow::Result<bool> {
        if !self.settings.get_typed::<BriefSettings>().await?.enabled {
            return Ok(false);
        }
        let found: Option<i64> = sqlx::query_scalar(
            "SELECT 1 FROM event_log
             WHERE entity_type = 'brief' AND event = 'brief.sent'
               AND json_extract(after, '$.inbox') = 1
               AND json_extract(after, '$.until') > ? LIMIT 1",
        )
        .bind(to_db(self.clock.now()))
        .fetch_optional(&self.pool)
        .await?;
        Ok(found.is_some())
    }
}

#[async_trait]
impl InboxSource for HeldDuringBrief {
    fn name(&self) -> &'static str {
        self.inner.name()
    }

    async fn waiting(&self, ctx: &Ctx, limit: u32) -> anyhow::Result<Vec<InboxItem>> {
        self.inner.waiting(ctx, limit).await
    }

    async fn count(&self) -> anyhow::Result<u64> {
        // A hold that cannot be checked holds nothing.
        if self.held().await.unwrap_or(false) {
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
    /// The inbox's sources, counted one by one so a failure is seen.
    pub sources: Vec<Arc<dyn InboxSource>>,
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

    /// The unanswered leads or shop requests: the rows `?status=new` lists.
    async fn new_requests(&self, sql: &'static str) -> anyhow::Result<(i64, Option<String>)> {
        Ok(sqlx::query_as(sql).fetch_one(&self.pool).await?)
    }

    /// The bookings the day screen shows for `day`: its statuses, and only
    /// those of a provider it has a column for.
    async fn bookings(&self, day: &str) -> anyhow::Result<i64> {
        Ok(sqlx::query_scalar(
            "SELECT COUNT(*) FROM appointments_booking
             WHERE json_extract(data, '$.local_date') = ?
               AND json_extract(data, '$.status') IN
                   ('booked','confirmed','attended','no_show','pending_approval','pending_payment')
               AND json_extract(data, '$.provider') IN (SELECT id FROM appointments_provider)",
        )
        .bind(day)
        .fetch_one(&self.pool)
        .await?)
    }

    /// What waits now, and whether the inbox was read in full. A module that
    /// is off is left out; a part that cannot be read is named as unread.
    async fn lines(&self, now: DateTime<Utc>, today: &str) -> (Vec<Line>, bool) {
        let mut lines = Vec::new();
        let mut unread = false;
        if self.modules.is_enabled("leads") {
            match self
                .new_requests(
                    "SELECT COUNT(*), MIN(created_at) FROM leads_lead
                     WHERE COALESCE(json_extract(data, '$.status'), 'new') = 'new'",
                )
                .await
            {
                Ok((0, _)) => {}
                Ok((n, oldest)) => lines.push(request_line(
                    n,
                    "درخواست بی‌پاسخ",
                    "درخواست بی‌پاسخ",
                    oldest.as_deref(),
                    now,
                    "admin/e/lead?status=new",
                )),
                Err(_) => unread = true,
            }
        }
        if self.modules.is_enabled("shop") {
            match self
                .new_requests(
                    "SELECT COUNT(*), MIN(created_at) FROM shop_shop_request
                     WHERE COALESCE(json_extract(data, '$.status'), 'new') = 'new'",
                )
                .await
            {
                Ok((0, _)) => {}
                Ok((n, oldest)) => lines.push(request_line(
                    n,
                    "درخواست خرید تازه",
                    "درخواست خرید",
                    oldest.as_deref(),
                    now,
                    "admin/e/shop_request?status=new",
                )),
                Err(_) => unread = true,
            }
        }
        if self.modules.is_enabled("appointments") {
            match self.bookings(today).await {
                Ok(0) => {}
                Ok(n) => lines.push(bookings_line(n)),
                Err(_) => unread = true,
            }
        }
        // Sources of modules that are off count nothing.
        let (mut waiting, mut inbox_read) = (0_u64, true);
        for source in &self.sources {
            match source.count().await {
                Ok(n) => waiting += n,
                Err(_) => inbox_read = false,
            }
        }
        if waiting > 0 {
            lines.push(inbox_line(waiting));
        }
        if unread || !inbox_read {
            tracing::warn!("morning brief: a part could not be read");
            lines.push(Line::unread());
        }
        (lines, inbox_read)
    }

    fn message(&self, lines: &[Line]) -> anyhow::Result<String> {
        let mut full = TITLE.to_owned();
        for l in lines {
            full.push_str(&format!("\n{}: {}", l.text, self.base_url.join(l.path)?));
        }
        full.push('\n');
        full.push_str(STOP);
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
        short.push('\n');
        short.push_str(STOP);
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
        // Hours since the set hour, round the clock.
        let since = (local.hour() + 24 - settings.hour) % 24;
        if since >= WINDOW_HOURS {
            return Ok(nothing);
        }
        let today = local.date_naive();
        // The brief belongs to the day its window opened on.
        let opened = if local.hour() < settings.hour {
            today.pred_opt().unwrap_or(today)
        } else {
            today
        };
        let day = opened.format("%Y-%m-%d").to_string();
        let today = today.format("%Y-%m-%d").to_string();
        let into = since * 3600 + local.minute() * 60 + local.second();
        let until = to_db(now + Duration::seconds(i64::from(WINDOW_HOURS * 3600 - into)));
        {
            let mut conn = self.pool.acquire().await.map_err(anyhow::Error::from)?;
            if Self::decided(&mut conn, &day).await? {
                return Ok(nothing);
            }
        }
        // Read before the write lock: the inbox reads on its own connections.
        let (lines, inbox_read) = self.lines(now, &today).await;
        // The Bale text and the SMS text; which one goes is decided below. The
        // quiet line has no SMS text.
        let texts = if !lines.is_empty() {
            Some((self.message(&lines)?, Some(sms_message(&lines))))
        } else if settings.quiet_line {
            Some((format!("{QUIET}\n{STOP}"), None))
        } else {
            None
        };
        let has_sms = self
            .settings
            .get_typed::<notify::NotifySettings>()
            .await?
            .sms_phone
            .is_some_and(|p| !p.trim().is_empty());
        let mut tx = self
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(anyhow::Error::from)?;
        if Self::decided(&mut tx, &day).await? {
            return Ok(nothing);
        }
        // One channel: Bale, and SMS only when no Bale chat is linked.
        let mut sent = false;
        if let Some((bale, sms)) = &texts {
            sent = notify::owner_via(&mut tx, ctx, bale, true, false).await?;
            if !sent {
                match sms {
                    Some(sms) => {
                        sent = notify::owner_via(&mut tx, ctx, sms, false, true).await?;
                        if !sent {
                            return Ok(nothing);
                        }
                    }
                    // A quiet day with only an SMS number: decided, unsent.
                    None if has_sms => {}
                    None => return Ok(nothing),
                }
            }
        }
        eventlog::append(
            &mut tx,
            ctx,
            Some(Self::NAME),
            NewEvent {
                entity_type: ENTITY,
                entity_id: &day,
                event: if sent { SENT } else { QUIET_DAY },
                before: None,
                after: Some(json!({
                    "lines": lines.len(),
                    "inbox": inbox_read,
                    "until": until,
                })),
                changed: None,
            },
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(json!({ "sent": i64::from(sent) }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every line at its longest: three-digit counts and ages, the inbox past
    /// what its screen shows.
    fn longest() -> Vec<Line> {
        let now = Utc::now();
        let old = to_db(now - Duration::days(999));
        vec![
            request_line(
                999,
                "درخواست بی‌پاسخ",
                "درخواست بی‌پاسخ",
                Some(&old),
                now,
                "admin/",
            ),
            request_line(
                999,
                "درخواست خرید تازه",
                "درخواست خرید",
                Some(&old),
                now,
                "admin/",
            ),
            bookings_line(999),
            inbox_line(999),
        ]
    }

    #[test]
    fn a_long_sms_keeps_its_nouns_and_drops_only_the_ages() {
        let text = sms_message(&longest());
        assert_eq!(
            text,
            format!(
                "{TITLE}\n۹۹۹ درخواست بی‌پاسخ\n۹۹۹ درخواست خرید\n۹۹۹ نوبت امروز\n\
                 ۱۰۰+ مورد در صندوق تأیید\n{STOP}"
            )
        );
        assert!(text.encode_utf16().count() <= SMS_MAX_UNITS, "{text}");
    }

    #[test]
    fn the_longest_sms_shortens_only_the_inbox_line() {
        let mut lines = longest();
        lines.push(Line::unread());
        let text = sms_message(&lines);
        assert_eq!(
            text,
            format!(
                "{TITLE}\n۹۹۹ درخواست بی‌پاسخ\n۹۹۹ درخواست خرید\n۹۹۹ نوبت امروز\n\
                 ۱۰۰+ مورد در صندوق\n{UNREAD_BARE}\n{STOP}"
            )
        );
        assert_eq!(text.encode_utf16().count(), 130, "{text}");
    }
}
