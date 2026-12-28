//! The owner's morning brief: one short message a calendar day of the site,
//! after the hour the owner sets, on one channel: the Bale chat of the alert
//! settings, else SMS, else a chat an owner linked on the account page
//! ([`recipients`]). A channel is used only where it can really send: Bale
//! needs the site's own bot, SMS needs a provider and the alert number. Off until switched on. It holds counts only, and by Bale
//! dashboard links, never anything a visitor typed. No model call. An SMS
//! costs money, so a quiet morning sends none: the quiet line goes by Bale
//! only.
//!
//! A brief is queued in the outbox; one that has not left by the end of its
//! day is dropped before any later delivery pass ([`SendOutbox`]).
//!
//! A brief that left and carried the inbox's number is that day's inbox
//! notice ([`notice_inbox`]): the notice is held for a day after it left, and
//! while a queued one is still inside its window. A brief that never left
//! holds nothing after its window.
//!
//! Each number is the one its link's screen shows. A part that cannot be read
//! costs its own line, and the message says so.
//!
//! It lives here, in the server, because it reads across modules: a module may
//! read only its own tables (ADR 0022), and the kernel names no industry. The
//! server is where the modules are put together.
//!
//! The `brief.send` job runs every few minutes. A day is decided once, by one
//! `brief.queued` or `brief.quiet` event written in the same transaction as
//! the queued message, so a restart, a second run or a changed hour never
//! sends it again.

use async_trait::async_trait;
use chrono::{DateTime, Duration, Timelike, Utc};
use chrono_tz::Tz;
use karb_core::auth::Actor;
use karb_core::clock::{Clock, to_db};
use karb_core::command::{Autonomy, Command, CommandError};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_core::inbox::{Inbox, InboxItem, InboxSource};
use karb_core::jalali::persian_digits;
use karb_core::jobs::{JobDecl, Lane};
use karb_core::module::ModuleRegistry;
use karb_core::notify::NotifySettings;
use karb_core::outbox::{self, SendDue, SendDueInput};
use karb_core::phone_signin;
use karb_core::settings::mobile_in;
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
const QUEUED: &str = "brief.queued";
/// How long a brief that left stands for the inbox notice: one day, and one
/// turn of the job so the next brief is not preceded by a notice.
const NOTICED_FOR: Duration = Duration::minutes(24 * 60 + 10);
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
        "x-hint" = "روزی یک پیام کوتاه، فقط از یک راه: اگر سایت ربات بلهٔ خودش را داشته باشد و گفتگوی بله در «اعلان‌ها» وصل باشد، از بله؛ وگرنه با پیامک و بدون پیوند، اگر سرویس پیامک سایت راه افتاده و شماره ثبت شده باشد؛ و اگر پیامک ممکن نباشد، از گفتگوی بله‌ای که در صفحهٔ «حساب» وصل کرده‌اید. گفتگویی که فقط به ربات رسمی وصل است هنوز گزارش نمی‌گیرد. نام و شمارهٔ کسی در آن نیست. گزارشی که تا پایان همان روز بیرون نرود، دیگر فرستاده نمی‌شود. وقتی گزارشی با عدد صندوق برسد، تا یک شبانه‌روز خبر «مورد منتظر تأیید» جدا نمی‌آید."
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
    /// Left out of a text message that would not fit otherwise.
    optional: bool,
}

impl Line {
    fn new(text: String, bare: String, path: &'static str) -> Line {
        Line {
            text,
            bare,
            path,
            optional: false,
        }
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

/// Whether `actor` may read what the line for `path` counts. A line this list
/// does not name is told to nobody: it gets its right here first.
fn may_read(actor: &Actor, path: &str) -> bool {
    match path {
        "admin/e/lead?status=new" => actor.can("lead:read"),
        "admin/e/shop_request?status=new" => actor.can("shop_request:read"),
        "admin/appointments" => actor.can("booking:read"),
        "admin/e/work_task" => actor.can("work_task:read"),
        // Says only that something could not be counted.
        "admin/" => true,
        _ => false,
    }
}

fn bookings_line(n: i64) -> Line {
    let text = format!("{} نوبت امروز", fa(n));
    Line::new(text.clone(), text, "admin/appointments")
}

/// Tasks due today or before.
fn tasks_line(today: i64, late: i64) -> Line {
    let mut text = format!("{} کار امروز", fa(today));
    if late > 0 {
        text.push_str(&format!("، {} عقب‌افتاده", fa(late)));
    }
    Line {
        optional: true,
        ..Line::new(
            text.clone(),
            format!("{} کار", fa(today + late)),
            "admin/e/work_task",
        )
    }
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
    let short = |l: &'_ Line| l.bare.strip_suffix(APPROVAL).unwrap_or(&l.bare).to_owned();
    let all: Vec<String> = lines.iter().map(short).collect();
    let text = join(all.iter().map(String::as_str).collect());
    if text.encode_utf16().count() <= SMS_MAX_UNITS {
        return text;
    }
    let needed: Vec<String> = lines.iter().filter(|l| !l.optional).map(short).collect();
    join(needed.iter().map(String::as_str).collect())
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
    /// Whether a brief that carries the inbox's number left within the last
    /// day, or waits to leave and its window is still open.
    async fn held(&self) -> anyhow::Result<bool> {
        if !self.settings.get_typed::<BriefSettings>().await?.enabled {
            return Ok(false);
        }
        let now = self.clock.now();
        let found: Option<i64> = sqlx::query_scalar(
            "SELECT 1 FROM event_log e
             JOIN outbox o ON o.id = json_extract(e.after, '$.outbox')
             WHERE e.entity_type = 'brief' AND e.event = 'brief.queued'
               AND json_extract(e.after, '$.inbox') = 1
               AND ((o.status = 'sent' AND o.sent_at > ?)
                 OR (o.status = 'pending' AND json_extract(e.after, '$.until') > ?))
             LIMIT 1",
        )
        .bind(to_db(now - NOTICED_FOR))
        .bind(to_db(now))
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

/// Drops the briefs of earlier days that never left: a waiting one is
/// removed, and a failed one loses its text so it cannot be retried.
async fn drop_stale(pool: &SqlitePool, today: &str) -> anyhow::Result<()> {
    // Most passes have nothing that could be stale: take no write lock then.
    let any: Option<i64> = sqlx::query_scalar(
        "SELECT 1 FROM outbox WHERE status IN ('pending', 'failed') AND body != '' LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;
    if any.is_none() {
        return Ok(());
    }
    for sql in [
        "DELETE FROM outbox WHERE status = 'pending' AND id IN
           (SELECT json_extract(after, '$.outbox') FROM event_log
            WHERE entity_type = 'brief' AND event = 'brief.queued'
              AND json_extract(after, '$.date') < ?)",
        "UPDATE outbox SET body = '' WHERE status = 'failed' AND body != '' AND id IN
           (SELECT json_extract(after, '$.outbox') FROM event_log
            WHERE entity_type = 'brief' AND event = 'brief.queued'
              AND json_extract(after, '$.date') < ?)",
    ] {
        sqlx::query(sql).bind(today).execute(pool).await?;
    }
    Ok(())
}

/// `outbox.send` as this server runs it: the kernel's delivery pass, after
/// the briefs that are past their day are dropped, so a repaired provider
/// never flushes old ones.
pub struct SendOutbox {
    pub deliver: SendDue,
    pub pool: SqlitePool,
    pub tz: Tz,
}

#[async_trait]
impl Command for SendOutbox {
    const NAME: &'static str = SendDue::NAME;
    const DESCRIPTION: &'static str = SendDue::DESCRIPTION;
    const PERMISSION: &'static str = SendDue::PERMISSION;
    const AUTONOMY: Autonomy = SendDue::AUTONOMY;
    type Input = SendDueInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: SendDueInput) -> Result<Value, CommandError> {
        let today = ctx.clock.now().with_timezone(&self.tz).date_naive();
        drop_stale(&self.pool, &today.format("%Y-%m-%d").to_string()).await?;
        self.deliver.execute(ctx, input).await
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
    /// The site has its own Bale bot.
    pub bale: bool,
    /// The site has an SMS provider.
    pub sms: bool,
}

/// What a brief queued at `now` can really go to: the Bale chat and the SMS
/// number. Bale wins when both are here ([`channel`]). `bale` says the site
/// has its own bot, `sms` that it has an SMS provider.
///
/// The chat in the alert settings is the site's own bot's. One linked on the
/// account page may belong to another bot, so it is used only when SMS is not
/// to be had.
pub async fn recipients(
    pool: &SqlitePool,
    notify: NotifySettings,
    bale: bool,
    sms: bool,
    now: DateTime<Utc>,
) -> anyhow::Result<(Option<String>, Option<String>)> {
    let phone = match notify.sms_phone.as_deref().filter(|_| sms) {
        Some(p) => mobile_in(&mut *pool.acquire().await?, p).await?,
        None => None,
    };
    let mut chat = notify.bale_chat_id.filter(|c| bale && !c.is_empty());
    if bale && chat.is_none() && phone.is_none() {
        chat = owners_chat(pool, now).await?;
    }
    Ok((chat, phone))
}

/// The one channel of [`recipients`]: `bale`, `sms` or `none`.
pub fn channel((chat, phone): &(Option<String>, Option<String>)) -> &'static str {
    match (chat, phone) {
        (Some(_), _) => "bale",
        (None, Some(_)) => "sms",
        (None, None) => "none",
    }
}

/// The Bale chat an owner linked on the account page, the oldest owner
/// account first.
async fn owners_chat(pool: &SqlitePool, now: DateTime<Utc>) -> anyhow::Result<Option<String>> {
    let owners: Vec<String> = sqlx::query_scalar(
        "SELECT u.id FROM users u
         JOIN user_roles ur ON ur.user_id = u.id
         JOIN roles r ON r.id = ur.role_id
         WHERE u.kind = 'human' AND r.name = 'admin'
         ORDER BY u.created_at, u.id",
    )
    .fetch_all(pool)
    .await?;
    for owner in owners {
        let chats = phone_signin::bale_chats(pool, &owner, now).await?;
        if let Some(chat) = chats.into_iter().next() {
            return Ok(Some(chat));
        }
    }
    Ok(None)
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
    /// Whether `day`'s brief is decided, or one was already queued on the
    /// calendar day `today` (the hour was changed after it).
    async fn decided(
        conn: &mut sqlx::SqliteConnection,
        day: &str,
        today: &str,
    ) -> Result<bool, anyhow::Error> {
        let found: Option<i64> = sqlx::query_scalar(
            "SELECT 1 FROM event_log
             WHERE entity_type = 'brief'
               AND (entity_id = ?
                 OR (event = 'brief.queued' AND json_extract(after, '$.date') = ?))
             LIMIT 1",
        )
        .bind(day)
        .bind(today)
        .fetch_optional(conn)
        .await?;
        Ok(found.is_some())
    }

    /// The unanswered leads or shop requests: the rows `?status=new` lists.
    async fn new_requests(&self, sql: &'static str) -> anyhow::Result<(i64, Option<String>)> {
        Ok(sqlx::query_as(sql).fetch_one(&self.pool).await?)
    }

    /// The bookings the day screen shows for `day`: its statuses, and only
    /// those of a provider it has a column for. Not the same query as the task
    /// rule's `work_rules::unconfirmed` (other status list): do not join them.
    async fn bookings(&self, day: &str) -> anyhow::Result<i64> {
        Ok(crate::booking_facts::day_screen_bookings(&self.pool, day).await?)
    }

    /// Open tasks due today, and due before it.
    async fn tasks(&self, day: &str) -> anyhow::Result<(i64, i64)> {
        Ok(sqlx::query_as(
            "SELECT COUNT(*) FILTER (WHERE json_extract(data, '$.due') = ?1),
                    COUNT(*) FILTER (WHERE json_extract(data, '$.due') < ?1)
             FROM work_work_task WHERE json_extract(data, '$.state') = 'open'",
        )
        .bind(day)
        .fetch_one(&self.pool)
        .await?)
    }

    /// What waits now, and whether it includes the inbox's full number. A
    /// module that is off is left out; a part that cannot be read is named as unread.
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
            match crate::shop_facts::new_requests(&self.pool).await {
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
        if self.modules.is_enabled("work") {
            match self.tasks(today).await {
                Ok((0, 0)) => {}
                Ok((today, late)) => lines.push(tasks_line(today, late)),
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
        (lines, inbox_read && waiting > 0)
    }

    /// The lines a brief sent at `now` would hold, for the dashboard home:
    /// each line's words and the dashboard path they are about, and the
    /// inbox's number. Only what `ctx.actor` may read is told or counted.
    /// Writes nothing and needs no channel.
    pub(crate) async fn today(
        &self,
        ctx: &Ctx,
        now: DateTime<Utc>,
    ) -> (Vec<(String, &'static str)>, u64) {
        let today = now.with_timezone(&self.tz).date_naive();
        let (lines, _) = self.lines(now, &today.format("%Y-%m-%d").to_string()).await;

        // A source that shows the reader no item gives them no number either.
        let mut waiting = 0;
        for source in &self.sources {
            match source.waiting(ctx, 1).await {
                Ok(items) if items.is_empty() => {}
                Ok(_) => waiting += source.count().await.unwrap_or(0),
                Err(_) => {}
            }
        }
        let lines = lines
            .into_iter()
            .filter_map(|l| match l.path {
                "admin/inbox" => (waiting > 0).then(|| inbox_line(waiting)),
                path => may_read(&ctx.actor, path).then_some(l),
            })
            .map(|l| (l.text, l.path))
            .collect();
        (lines, waiting)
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
        "Queues the owner's morning brief, once a day, if it is switched on and due.";
    const PERMISSION: &'static str = "brief:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SendBriefInput;
    type Output = Value;

    /// Nothing is written while the brief is off, outside its hours, or while
    /// no channel can send (one set up within the window still
    /// gets today's).
    async fn execute(&self, ctx: &Ctx, _: SendBriefInput) -> Result<Value, CommandError> {
        let nothing = json!({"queued": 0});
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
            if Self::decided(&mut conn, &day, &today).await? {
                return Ok(nothing);
            }
        }
        // Read before the write lock: the inbox reads on its own connections.
        let (lines, inbox) = self.lines(now, &today).await;
        // The Bale text and the SMS text; which one goes is decided below. The
        // quiet line has no SMS text.
        let texts = if !lines.is_empty() {
            Some((self.message(&lines)?, Some(sms_message(&lines))))
        } else if settings.quiet_line {
            Some((format!("{QUIET}\n{STOP}"), None))
        } else {
            None
        };
        let notify = self.settings.get_typed().await?;
        let (chat, phone) = recipients(&self.pool, notify, self.bale, self.sms, now).await?;
        let mut tx = karb_core::db::begin_write_in(&self.pool)
            .await
            .map_err(anyhow::Error::from)?;
        if Self::decided(&mut tx, &day, &today).await? {
            return Ok(nothing);
        }
        // One channel: Bale, and SMS only when Bale is not to be had.
        let mut message = None;
        if let Some((bale, sms)) = &texts {
            message = match (&chat, &phone, sms) {
                (Some(chat), ..) => Some(("bale", chat, bale)),
                (None, Some(phone), Some(sms)) => Some(("sms", phone, sms)),
                // A quiet day with only SMS: decided, nothing queued.
                (None, Some(_), None) => None,
                (None, None, _) => return Ok(nothing),
            };
        }
        let id = match message {
            Some((channel, recipient, body)) => {
                Some(outbox::enqueue(&mut tx, ctx, channel, recipient, body).await?)
            }
            None => None,
        };
        eventlog::append(
            &mut tx,
            ctx,
            Some(Self::NAME),
            NewEvent {
                entity_type: ENTITY,
                entity_id: &day,
                event: if id.is_some() { QUEUED } else { QUIET_DAY },
                before: None,
                after: Some(json!({
                    "lines": lines.len(),
                    "inbox": inbox,
                    "until": until,
                    "date": today,
                    "outbox": id,
                })),
                changed: None,
            },
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(json!({ "queued": i64::from(id.is_some()) }))
    }
}

/// The morning brief, the outbox it rides on, and the notice inbox.
#[allow(clippy::too_many_arguments)]
pub(crate) fn register_commands(
    commands: &mut karb_core::command::Commands,
    config: &karb_core::config::Config,
    pool: &sqlx::SqlitePool,
    caps: &karb_core::module::Capabilities,
    clock: &std::sync::Arc<dyn Clock>,
    settings: &std::sync::Arc<karb_core::settings::SettingsStore>,
    modules: &ModuleRegistry,
    sources: Vec<std::sync::Arc<dyn InboxSource>>,
) -> anyhow::Result<()> {
    // The notice counts nothing while a sent morning brief's window is open.
    let notice = notice_inbox(
        sources.clone(),
        settings.clone(),
        pool.clone(),
        clock.clone(),
    )?;
    Inbox::register_commands(&notice, pool.clone(), commands);
    commands.register(SendBrief {
        pool: pool.clone(),
        settings: settings.clone(),
        modules: modules.clone(),
        sources,
        base_url: config.base_url.clone(),
        tz: config.tz(),
        bale: caps.has("messenger"),
        sms: caps.has("sms"),
    });
    // Behind the morning brief's rule that one past its day never leaves.
    commands.register(SendOutbox {
        deliver: SendDue::new(pool.clone(), caps.clone(), OUTBOX_BATCH),
        pool: pool.clone(),
        tz: config.tz(),
    });
    commands.register(outbox::AskDue::new(pool.clone(), caps.clone()));
    commands.register(outbox::Retry::new(pool.clone()));
    Ok(())
}

/// Outbox rows one `outbox.send` run takes per channel.
const OUTBOX_BATCH: u32 = 20;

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
