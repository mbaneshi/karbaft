//! The week plan (#388): which post goes to which channel on which day. A
//! plan sends nothing: the day arrives and the post waits for a person.
//!
//! These commands are here and not in the module because "today" is the
//! site's time zone and the list of posts is the site's. The table is the
//! module's. A day is stored as an ISO date and shown in Jalali by the panel.

use async_trait::async_trait;
use chrono::{Datelike, Duration, NaiveDate};
use karb_core::command::{Autonomy, Command, CommandError, Commands, FieldErrors};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_core::module::ModuleRegistry;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{SqliteConnection, SqlitePool};
use std::sync::Arc;

const PERMISSION: &str = "content:publish";
const TYPE: &str = "content_plan";
/// The most missed days, and posts to plan from, one answer holds.
const LIMIT: i64 = 50;

pub struct Parts {
    pub pool: SqlitePool,
    pub modules: Arc<ModuleRegistry>,
    pub tz: chrono_tz::Tz,
    /// Whether this site has a Bale bot to send with.
    pub bot: bool,
}

impl Parts {
    fn content_on(&self) -> Result<(), CommandError> {
        if self.modules.is_enabled("content") {
            Ok(())
        } else {
            Err(CommandError::ModuleDisabled)
        }
    }

    fn today(&self, ctx: &Ctx) -> NaiveDate {
        ctx.clock.now().with_timezone(&self.tz).date_naive()
    }

    /// A day a post may be planned for: a real date, today or later.
    fn day(&self, ctx: &Ctx, text: &str) -> Result<String, CommandError> {
        let day = date(text)?;
        if day < self.today(ctx) {
            return Err(invalid("/day", "این روز گذشته است."));
        }
        Ok(day.to_string())
    }
}

pub fn register(commands: &mut Commands, parts: Parts) {
    let parts = Arc::new(parts);
    commands.register(Add(parts.clone()));
    commands.register(Move(parts.clone()));
    commands.register(Cancel(parts.clone()));
    commands.register(Week(parts));
}

fn date(text: &str) -> Result<NaiveDate, CommandError> {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").map_err(|_| invalid("/day", "تاریخ درست نیست."))
}

fn invalid(path: &str, message: &str) -> CommandError {
    CommandError::Invalid(FieldErrors {
        messages: [(path.to_owned(), message.to_owned())].into(),
        codes: [(path.to_owned(), "invalid".to_owned())].into(),
    })
}

fn failed(e: sqlx::Error) -> CommandError {
    CommandError::Other(e.into())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    Site,
    Bale,
}

impl Channel {
    fn name(self) -> &'static str {
        match self {
            Channel::Site => "site",
            Channel::Bale => "bale",
        }
    }
}

async fn audit(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    command: &str,
    id: &str,
    event: &str,
    before: Option<Value>,
    after: Option<Value>,
) -> Result<(), CommandError> {
    let changed = after
        .as_ref()
        .or(before.as_ref())
        .and_then(Value::as_object)
        .map(|o| o.keys().cloned().collect());
    eventlog::append(
        conn,
        ctx,
        Some(command),
        NewEvent {
            entity_type: TYPE,
            entity_id: id,
            event,
            before,
            after,
            changed,
        },
    )
    .await
    .map_err(CommandError::Other)?;
    Ok(())
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AddInput {
    pub post_id: String,
    pub channel: Channel,
    /// `YYYY-MM-DD`, in the site's time zone.
    pub day: String,
}

pub struct Add(Arc<Parts>);

#[async_trait]
impl Command for Add {
    const NAME: &'static str = "content.plan.add";
    const DESCRIPTION: &'static str = "Plan one post for one channel on one day. Nothing is sent: on that day it waits for a person. A post stands in the plan once per channel.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = AddInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: AddInput) -> Result<Value, CommandError> {
        let p = &self.0;
        p.content_on()?;
        let day = p.day(ctx, &input.day)?;
        let channel = input.channel.name();
        let mut tx = karb_core::db::begin_write_in(&p.pool)
            .await
            .map_err(failed)?;
        let published: Option<Option<bool>> = sqlx::query_scalar(
            "SELECT json_extract(data, '$.published') FROM site_post WHERE id = ?",
        )
        .bind(&input.post_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(failed)?;
        let published = published.ok_or(CommandError::EntityNotFound)? == Some(true);
        if input.channel == Channel::Site && published {
            return Err(invalid("/post_id", "این نوشته همین حالا روی سایت است."));
        }
        let planned: Option<i64> =
            sqlx::query_scalar("SELECT 1 FROM content_plan WHERE post_id = ? AND channel = ?")
                .bind(&input.post_id)
                .bind(channel)
                .fetch_optional(&mut *tx)
                .await
                .map_err(failed)?;
        if planned.is_some() {
            return Err(invalid(
                "/post_id",
                "این نوشته برای این کانال در برنامه هست؛ روز آن را جابه‌جا کنید.",
            ));
        }
        let id = ctx.ids.new_id();
        sqlx::query(
            "INSERT INTO content_plan (id, post_id, channel, day, created_by, created_at) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(&input.post_id)
        .bind(channel)
        .bind(&day)
        .bind(&ctx.actor.sub)
        .bind(karb_core::clock::to_db(ctx.clock.now()))
        .execute(&mut *tx)
        .await
        .map_err(failed)?;
        audit(
            &mut tx,
            ctx,
            Self::NAME,
            &id,
            "content_plan.created",
            None,
            Some(json!({"post_id": input.post_id, "channel": channel, "day": day})),
        )
        .await?;
        tx.commit().await.map_err(failed)?;
        Ok(json!({"id": id, "day": day}))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MoveInput {
    pub id: String,
    /// `YYYY-MM-DD`, in the site's time zone.
    pub day: String,
}

pub struct Move(Arc<Parts>);

#[async_trait]
impl Command for Move {
    const NAME: &'static str = "content.plan.move";
    const DESCRIPTION: &'static str = "Move a planned post to another day, today or later.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = MoveInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: MoveInput) -> Result<Value, CommandError> {
        let p = &self.0;
        p.content_on()?;
        let day = p.day(ctx, &input.day)?;
        let mut tx = karb_core::db::begin_write_in(&p.pool)
            .await
            .map_err(failed)?;
        let was: Option<String> = sqlx::query_scalar("SELECT day FROM content_plan WHERE id = ?")
            .bind(&input.id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(failed)?;
        let was = was.ok_or(CommandError::EntityNotFound)?;
        sqlx::query("UPDATE content_plan SET day = ? WHERE id = ?")
            .bind(&day)
            .bind(&input.id)
            .execute(&mut *tx)
            .await
            .map_err(failed)?;
        audit(
            &mut tx,
            ctx,
            Self::NAME,
            &input.id,
            "content_plan.moved",
            Some(json!({"day": was})),
            Some(json!({"day": day})),
        )
        .await?;
        tx.commit().await.map_err(failed)?;
        Ok(json!({"id": input.id, "day": day}))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CancelInput {
    pub id: String,
}

pub struct Cancel(Arc<Parts>);

#[async_trait]
impl Command for Cancel {
    const NAME: &'static str = "content.plan.cancel";
    const DESCRIPTION: &'static str =
        "Take a post out of the plan. The post and what was already sent stay.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = CancelInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: CancelInput) -> Result<Value, CommandError> {
        let p = &self.0;
        p.content_on()?;
        let mut tx = karb_core::db::begin_write_in(&p.pool)
            .await
            .map_err(failed)?;
        let was: Option<(String, String, String)> =
            sqlx::query_as("SELECT post_id, channel, day FROM content_plan WHERE id = ?")
                .bind(&input.id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(failed)?;
        let (post_id, channel, day) = was.ok_or(CommandError::EntityNotFound)?;
        sqlx::query("DELETE FROM content_plan WHERE id = ?")
            .bind(&input.id)
            .execute(&mut *tx)
            .await
            .map_err(failed)?;
        audit(
            &mut tx,
            ctx,
            Self::NAME,
            &input.id,
            "content_plan.cancelled",
            Some(json!({"post_id": post_id, "channel": channel, "day": day})),
            None,
        )
        .await?;
        tx.commit().await.map_err(failed)?;
        Ok(json!({"id": input.id}))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WeekInput {
    /// Any day of the week wanted; without it, this week.
    #[serde(default)]
    pub day: Option<String>,
}

/// A planned post, its text as it is now.
#[derive(Debug, Serialize)]
struct Item {
    id: String,
    post_id: String,
    channel: String,
    day: String,
    title: String,
    text: String,
    /// `planned`, `missed`, `sending`, `refused`, `unclear` or `done`.
    state: &'static str,
}

/// A plan row joined with its post and what became of it.
type Row = (
    String,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<bool>,
    Option<String>,
);

const ITEMS: &str = "SELECT p.id, p.post_id, p.channel, p.day, \
    json_extract(s.data, '$.title'), json_extract(s.data, '$.body'), \
    json_extract(s.data, '$.published'), \
    (SELECT c.status FROM content_publication c \
     WHERE c.post_id = p.post_id AND c.channel = 'bale') \
    FROM content_plan p JOIN site_post s ON s.id = p.post_id";

/// A post on the website is done while it is published, whoever published it.
/// A channel send is done once the channel took it.
fn item(r: Row, today: &str) -> Item {
    let (id, post_id, channel, day, title, body, published, sent) = r;
    let waiting = if day.as_str() < today {
        "missed"
    } else {
        "planned"
    };
    let state = match (channel.as_str(), sent.as_deref()) {
        ("site", _) if published == Some(true) => "done",
        ("bale", Some("sent")) => "done",
        ("bale", Some("queued" | "sending")) => "sending",
        ("bale", Some("refused")) => "refused",
        ("bale", Some("unclear")) => "unclear",
        _ => waiting,
    };
    let title = title.unwrap_or_default();
    let text = format!("{title}\n\n{}", body.unwrap_or_default())
        .trim()
        .to_owned();
    Item {
        id,
        post_id,
        channel,
        day,
        title,
        text,
        state,
    }
}

pub struct Week(Arc<Parts>);

#[async_trait]
impl Command for Week {
    const NAME: &'static str = "content.plan.week";
    const DESCRIPTION: &'static str = "One week of the plan, Saturday first, with what was missed and the posts that can be planned. People only.";
    const PERMISSION: &'static str = PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = WeekInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: WeekInput) -> Result<Value, CommandError> {
        let p = &self.0;
        p.content_on()?;
        let today = p.today(ctx);
        let asked = match &input.day {
            Some(d) => date(d)?,
            None => today,
        };
        // Days since Saturday.
        let back = (asked.weekday().num_days_from_monday() + 2) % 7;
        let start = asked
            .checked_sub_signed(Duration::days(i64::from(back)))
            .ok_or_else(|| invalid("/day", "تاریخ درست نیست."))?;
        let days: Vec<String> = (0..7)
            .filter_map(|n| start.checked_add_signed(Duration::days(n)))
            .map(|d| d.to_string())
            .collect();
        let today = today.to_string();

        let sql = format!("{ITEMS} WHERE p.day BETWEEN ? AND ? ORDER BY p.day, p.id");
        let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(days.first())
            .bind(days.last())
            .fetch_all(&p.pool)
            .await
            .map_err(failed)?;
        let items: Vec<Item> = rows.into_iter().map(|r| item(r, &today)).collect();

        let sql = format!("{ITEMS} WHERE p.day < ? ORDER BY p.day DESC, p.id");
        let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(&today)
            .fetch_all(&p.pool)
            .await
            .map_err(failed)?;
        let missed: Vec<Item> = rows
            .into_iter()
            .map(|r| item(r, &today))
            .filter(|i| matches!(i.state, "missed" | "refused" | "unclear"))
            .take(LIMIT as usize)
            .collect();

        let posts: Vec<(String, Option<String>, Option<bool>)> = sqlx::query_as(
            "SELECT id, json_extract(data, '$.title'), json_extract(data, '$.published') \
             FROM site_post ORDER BY created_at DESC, id DESC LIMIT ?",
        )
        .bind(LIMIT)
        .fetch_all(&p.pool)
        .await
        .map_err(failed)?;
        // The channel `content.post.send` would send to.
        let handle: Option<String> = sqlx::query_scalar(
            "SELECT json_extract(data, '$.handle') FROM content_channel_profile \
             WHERE json_extract(data, '$.channel') = 'bale' \
             AND json_extract(data, '$.enabled') = 1 ORDER BY id LIMIT 1",
        )
        .fetch_optional(&p.pool)
        .await
        .map_err(failed)?;

        let days: Vec<Value> = days
            .iter()
            .map(|d| {
                let of_day: Vec<&Item> = items.iter().filter(|i| &i.day == d).collect();
                json!({"day": d, "items": of_day})
            })
            .collect();
        Ok(json!({
            "today": today,
            "days": days,
            "missed": missed,
            "posts": posts.iter().map(|(id, title, published)| json!({
                "id": id,
                "title": title.as_deref().unwrap_or_default(),
                "published": *published == Some(true),
            })).collect::<Vec<_>>(),
            "channel": handle.is_some(),
            "handle": handle,
            "bot": p.bot,
        }))
    }
}
