//! The week plan (#388): which post goes to which channel on which day. A
//! plan sends nothing: the day arrives and the post waits for a person.
//! A day is stored as an ISO date and shown in Jalali by the panel.

use crate::{POST, StoredPost, bale_handle, invalid, other, stored_post, stored_posts};
use chrono::{Datelike, Duration, NaiveDate, TimeZone};
use karb_core::sdk::sqlx::{self, SqliteConnection};
use karb_core::sdk::{
    Audit, Autonomy, Command, CommandError, Ctx, Db, Tx, Value, async_trait, json, to_db, zone_in,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The most missed days, and posts to plan from, one answer holds.
const LIMIT: i64 = 50;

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

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AddInput {
    pub post_id: String,
    pub channel: Channel,
    /// `YYYY-MM-DD`, in the site's time zone.
    pub day: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MoveInput {
    pub id: String,
    /// `YYYY-MM-DD`, in the site's time zone.
    pub day: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CancelInput {
    pub id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WeekInput {
    /// Any day of the week wanted; without it, this week.
    #[serde(default)]
    pub day: Option<String>,
}

/// What a write did: its event, with the values before and after, and what
/// the command answers.
struct Change {
    id: String,
    event: &'static str,
    /// The names of the values in `before` and `after`.
    changed: &'static [&'static str],
    before: Option<Value>,
    after: Option<Value>,
    answer: Value,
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

/// A plan row joined with its post (`published`, `title`, `body`) and what
/// became of it.
type Row = (
    String,
    String,
    String,
    String,
    Option<bool>,
    Option<String>,
    Option<String>,
    Option<String>,
);

/// A post on the website is done while it is published, whoever published it.
/// A channel send is done once the channel took it.
fn item(r: Row, today: &str) -> Item {
    let (id, post_id, channel, day, published, title, body, sent) = r;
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
    let post = StoredPost {
        id: post_id,
        version: 0,
        published: published == Some(true),
        title: title.unwrap_or_default(),
        body: body.unwrap_or_default(),
    };
    Item {
        id,
        channel,
        day,
        text: post.text(),
        post_id: post.id,
        title: post.title,
        state,
    }
}

fn date(text: &str) -> Result<NaiveDate, CommandError> {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").map_err(|_| invalid("/day", "تاریخ درست نیست."))
}

/// The plan, on the caller's connection and transaction. `today` is the day
/// in the site's time zone.
struct Plan<'a> {
    conn: &'a mut SqliteConnection,
    today: NaiveDate,
}

/// The site's day, in the zone the database holds.
fn today<Z: TimeZone>(ctx: &Ctx, zone: &Z) -> NaiveDate {
    ctx.clock.now().with_timezone(zone).date_naive()
}

impl Plan<'_> {
    /// A day a post may be planned for: a real date, today or later.
    fn day(&self, text: &str) -> Result<String, CommandError> {
        let day = date(text)?;
        if day < self.today {
            return Err(invalid("/day", "این روز گذشته است."));
        }
        Ok(day.to_string())
    }

    /// The first plan row `(post_id, channel, day)` that `rule` picks.
    async fn planned(
        &mut self,
        rule: &'static str,
        values: &[&str],
    ) -> Result<Option<(String, String, String)>, CommandError> {
        let sql = format!("SELECT post_id, channel, day FROM content_plan WHERE {rule}");
        let mut q = sqlx::query_as(sqlx::AssertSqlSafe(sql));
        for v in values {
            q = q.bind(*v);
        }
        q.fetch_optional(&mut *self.conn).await.map_err(other)
    }

    /// Puts a post on a channel on a day. A post stands in the plan once per channel.
    async fn add(&mut self, ctx: &Ctx, input: &AddInput) -> Result<Change, CommandError> {
        let day = self.day(&input.day)?;
        let channel = input.channel.name();
        let post = stored_post(self.conn, &input.post_id).await?;
        if input.channel == Channel::Site && post.published {
            return Err(invalid("/post_id", "این نوشته همین حالا روی سایت است."));
        }
        let there = self
            .planned("post_id = ? AND channel = ?", &[&input.post_id, channel])
            .await?;
        if there.is_some() {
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
        .bind(to_db(ctx.clock.now()))
        .execute(&mut *self.conn)
        .await
        .map_err(other)?;
        Ok(Change {
            event: "content_plan.created",
            changed: &["channel", "day", "post_id"],
            before: None,
            after: Some(json!({"post_id": input.post_id, "channel": channel, "day": day})),
            answer: json!({"id": id, "day": day}),
            id,
        })
    }

    /// Moves a planned post to another day, today or later.
    async fn set_day(&mut self, input: &MoveInput) -> Result<Change, CommandError> {
        let day = self.day(&input.day)?;
        let was = self.planned("id = ?", &[&input.id]).await?;
        let (_, _, was) = was.ok_or(CommandError::EntityNotFound)?;
        sqlx::query("UPDATE content_plan SET day = ? WHERE id = ?")
            .bind(&day)
            .bind(&input.id)
            .execute(&mut *self.conn)
            .await
            .map_err(other)?;
        Ok(Change {
            id: input.id.clone(),
            event: "content_plan.moved",
            changed: &["day"],
            before: Some(json!({"day": was})),
            after: Some(json!({"day": day})),
            answer: json!({"id": input.id, "day": day}),
        })
    }

    /// Takes a post out of the plan. The post and what was already sent stay.
    async fn cancel(&mut self, input: &CancelInput) -> Result<Change, CommandError> {
        let was = self.planned("id = ?", &[&input.id]).await?;
        let (post_id, channel, day) = was.ok_or(CommandError::EntityNotFound)?;
        sqlx::query("DELETE FROM content_plan WHERE id = ?")
            .bind(&input.id)
            .execute(&mut *self.conn)
            .await
            .map_err(other)?;
        Ok(Change {
            id: input.id.clone(),
            event: "content_plan.cancelled",
            changed: &["channel", "day", "post_id"],
            before: Some(json!({"post_id": post_id, "channel": channel, "day": day})),
            after: None,
            answer: json!({"id": input.id}),
        })
    }

    /// The planned posts from the day `from` to the day `to`, both included.
    async fn items(&mut self, from: &str, to: &str) -> Result<Vec<Item>, CommandError> {
        let sql = format!(
            "SELECT p.id, p.post_id, p.channel, p.day, {POST}, \
             (SELECT c.status FROM content_publication c \
              WHERE c.post_id = p.post_id AND c.channel = 'bale') \
             FROM content_plan p JOIN site_post s ON s.id = p.post_id \
             WHERE p.day BETWEEN ? AND ? ORDER BY p.day, p.id"
        );
        let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(from)
            .bind(to)
            .fetch_all(&mut *self.conn)
            .await
            .map_err(other)?;
        let today = self.today.to_string();
        Ok(rows.into_iter().map(|r| item(r, &today)).collect())
    }

    /// One week of the plan, Saturday first, with what was missed and the
    /// posts that can be planned. `bot`: whether this site can send to Bale.
    async fn week(&mut self, input: &WeekInput, bot: bool) -> Result<Value, CommandError> {
        let asked = input.day.as_deref().map_or(Ok(self.today), date)?;
        // Days since Saturday.
        let back = (asked.weekday().num_days_from_monday() + 2) % 7;
        let start = asked
            .checked_sub_signed(Duration::days(i64::from(back)))
            .ok_or_else(|| invalid("/day", "تاریخ درست نیست."))?;
        let days: Vec<String> = (0..7)
            .filter_map(|n| start.checked_add_signed(Duration::days(n)))
            .map(|d| d.to_string())
            .collect();
        let (first, last) = (days.first(), days.last());
        let items = match (first, last) {
            (Some(first), Some(last)) => self.items(first, last).await?,
            _ => vec![],
        };
        let mut missed = match self.today.pred_opt() {
            Some(yesterday) => self.items("", &yesterday.to_string()).await?,
            None => vec![],
        };
        missed.retain(|i| matches!(i.state, "missed" | "refused" | "unclear"));
        // The latest day first; one day's posts stay in their order.
        missed.sort_by(|a, b| b.day.cmp(&a.day));
        missed.truncate(LIMIT as usize);

        let posts = stored_posts(self.conn, None, LIMIT).await?;
        // The channel `content.post.send` would send to.
        let handle = bale_handle(self.conn).await?;
        let days: Vec<Value> = days
            .iter()
            .map(|d| {
                let of_day: Vec<&Item> = items.iter().filter(|i| &i.day == d).collect();
                json!({"day": d, "items": of_day})
            })
            .collect();
        Ok(json!({
            "today": self.today.to_string(),
            "days": days,
            "missed": missed,
            "posts": posts.iter().map(|p| json!({
                "id": p.id,
                "title": p.title,
                "published": p.published,
            })).collect::<Vec<_>>(),
            "channel": handle.is_some(),
            "handle": handle,
            "bot": bot,
        }))
    }
}

/// Logs the change on its own transaction, commits and answers.
async fn finish(mut tx: Tx, ctx: &Ctx, c: Change) -> Result<Value, CommandError> {
    let audit = Audit {
        entity_type: "content_plan",
        entity_id: &c.id,
        event: c.event,
        changed: c.changed,
    };
    let words = &["site", "bale"];
    tx.audit_values(ctx, audit, c.before, c.after, words)
        .await?;
    tx.commit().await?;
    Ok(c.answer)
}

pub(crate) struct Add {
    pub db: Db,
}

#[async_trait]
impl Command for Add {
    const NAME: &'static str = "content.plan.add";
    const DESCRIPTION: &'static str = "Plan one post for one channel on one day. Nothing is sent: on that day it waits for a person. A post stands in the plan once per channel.";
    const PERMISSION: &'static str = "content:publish";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = AddInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: AddInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let zone = zone_in(tx.conn()).await.map_err(CommandError::Other)?;
        let today = today(ctx, &zone);
        let conn = tx.conn();
        let change = Plan { conn, today }.add(ctx, &input).await?;
        finish(tx, ctx, change).await
    }
}

pub(crate) struct Move {
    pub db: Db,
}

#[async_trait]
impl Command for Move {
    const NAME: &'static str = "content.plan.move";
    const DESCRIPTION: &'static str = "Move a planned post to another day, today or later.";
    const PERMISSION: &'static str = "content:publish";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = MoveInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: MoveInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let zone = zone_in(tx.conn()).await.map_err(CommandError::Other)?;
        let today = today(ctx, &zone);
        let conn = tx.conn();
        let change = Plan { conn, today }.set_day(&input).await?;
        finish(tx, ctx, change).await
    }
}

pub(crate) struct Cancel {
    pub db: Db,
}

#[async_trait]
impl Command for Cancel {
    const NAME: &'static str = "content.plan.cancel";
    const DESCRIPTION: &'static str =
        "Take a post out of the plan. The post and what was already sent stay.";
    const PERMISSION: &'static str = "content:publish";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = CancelInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: CancelInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let zone = zone_in(tx.conn()).await.map_err(CommandError::Other)?;
        let today = today(ctx, &zone);
        let conn = tx.conn();
        let change = Plan { conn, today }.cancel(&input).await?;
        finish(tx, ctx, change).await
    }
}

pub(crate) struct Week {
    pub db: Db,
}

#[async_trait]
impl Command for Week {
    const NAME: &'static str = "content.plan.week";
    const DESCRIPTION: &'static str = "One week of the plan, Saturday first, with what was missed and the posts that can be planned. People only.";
    const PERMISSION: &'static str = "content:publish";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = WeekInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: WeekInput) -> Result<Value, CommandError> {
        let mut read = self.db.read().await?;
        let zone = zone_in(read.conn()).await.map_err(CommandError::Other)?;
        let today = today(ctx, &zone);
        let conn = read.conn();
        Plan { conn, today }
            .week(&input, self.db.has("messenger"))
            .await
    }
}
