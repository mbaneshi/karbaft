//! The week plan (#388): which post goes to which channel on which day. A
//! plan sends nothing: the day arrives and the post waits for a person.
//! A day is stored as an ISO date and shown in Jalali by the panel.
//!
//! **Called by the server** (`karb-server`'s `content_plan.rs`), which still
//! registers the four commands. A module cannot do two things they need: log
//! an event with its values, and know whether the site has a bot. The server
//! gives the connection, the site's day and the answer about the bot, and
//! writes the [`Change`] it gets back to the event log in the same
//! transaction. Everything else about the plan is here.

use crate::{POST, StoredPost, bale_handle, invalid, other, stored_post, stored_posts};
use chrono::{Datelike, Duration, NaiveDate};
use karb_core::sdk::sqlx::{self, SqliteConnection};
use karb_core::sdk::{CommandError, Ctx, Value, json};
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
pub struct Change {
    pub id: String,
    pub event: &'static str,
    pub before: Option<Value>,
    pub after: Option<Value>,
    pub answer: Value,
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
pub struct Plan<'a> {
    pub conn: &'a mut SqliteConnection,
    pub today: NaiveDate,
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
    pub async fn add(&mut self, ctx: &Ctx, input: &AddInput) -> Result<Change, CommandError> {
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
        .bind(ctx.clock.now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string())
        .execute(&mut *self.conn)
        .await
        .map_err(other)?;
        Ok(Change {
            event: "content_plan.created",
            before: None,
            after: Some(json!({"post_id": input.post_id, "channel": channel, "day": day})),
            answer: json!({"id": id, "day": day}),
            id,
        })
    }

    /// Moves a planned post to another day, today or later.
    pub async fn set_day(&mut self, input: &MoveInput) -> Result<Change, CommandError> {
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
            before: Some(json!({"day": was})),
            after: Some(json!({"day": day})),
            answer: json!({"id": input.id, "day": day}),
        })
    }

    /// Takes a post out of the plan. The post and what was already sent stay.
    pub async fn cancel(&mut self, input: &CancelInput) -> Result<Change, CommandError> {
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
    pub async fn week(&mut self, input: &WeekInput, bot: bool) -> Result<Value, CommandError> {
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
