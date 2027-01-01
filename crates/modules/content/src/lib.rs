//! Publishing by hand (#388): the channels a business owns, one command that
//! sends a published post to one of them when a person says so, and the
//! record of every publication: who, when and which text. A post goes to a
//! channel once. Nothing here sends by itself.
//!
//! A channel send is made at most once without a person: it is queued, marked
//! `sending` before the call ([`Claim`]; the server makes the call) and ends
//! `sent`, `refused` (the channel said no) or `unclear` (no answer says
//! whether it went). Nothing is tried again by itself.
//!
//! Publishing on the website is the ordinary edit of the post. It is recorded
//! from the change that published it ([`RecordSite`]), so the text is the
//! text of that change, and publishing from the editor is recorded too.

use karb_core::sdk::sqlx::{self, SqliteConnection};
use karb_core::sdk::{
    Audit, Autonomy, Command, CommandError, Ctx, Db, Effect, Entity, FieldErrors, Module,
    ModuleBuilder, OnceBy, SubscriptionDecl, Value, async_trait, json,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

mod plan;

#[cfg(test)]
mod tests;

/// The longest text Bale takes in one message.
const BALE_MAX_CHARS: usize = 4096;

const SETUP: &str = "
CREATE TABLE IF NOT EXISTS content_publication (
    id TEXT PRIMARY KEY,
    post_id TEXT NOT NULL,
    channel TEXT NOT NULL,
    handle TEXT NOT NULL,
    text TEXT NOT NULL,
    sent_by TEXT NOT NULL,
    sent_at TEXT NOT NULL,
    status TEXT NOT NULL,
    claimed_at TEXT,
    event_id TEXT UNIQUE
);
CREATE UNIQUE INDEX IF NOT EXISTS content_publication_bale
    ON content_publication (post_id) WHERE channel = 'bale';
";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    Bale,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["channel", "handle", "voice", "enabled"],
    "x-icon" = "megaphone",
    "x-description" = "کانال‌هایی که نوشته‌ها با دکمهٔ شما به آن‌ها فرستاده می‌شوند."
))]
pub struct ChannelProfile {
    #[schemars(extend("x-label" = "کانال"))]
    pub channel: Channel,
    #[schemars(
        length(min = 1, max = 100),
        extend("x-label" = "نشانی کانال", "x-widget" = "text", "x-hint" = "مثلاً ‎@ourshop. ربات سایت باید مدیر کانال باشد.")
    )]
    pub handle: String,
    #[serde(default)]
    #[schemars(length(max = 1000), extend("x-label" = "لحن نوشتن", "x-widget" = "textarea"))]
    pub voice: String,
    #[schemars(extend("x-label" = "فعال"))]
    pub enabled: bool,
}

impl Entity for ChannelProfile {
    const TYPE: &'static str = "channel_profile";
    const LABEL: &'static str = "کانال";
    const LABEL_PLURAL: &'static str = "کانال‌ها";
    const TITLE_FIELD: &'static str = "handle";
}

/// One send, as recorded.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Publication {
    pub id: String,
    pub post_id: String,
    pub channel: String,
    pub handle: String,
    pub text: String,
    pub sent_by: String,
    pub sent_at: String,
    /// For a channel: `queued`, `sending`, `sent`, `refused` or `unclear`.
    /// For the website: `published`.
    pub state: String,
    /// For the website: the id of the change that published the post.
    pub event_id: Option<String>,
}

type Row = (
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
);

const SELECT: &str = "SELECT p.id, p.post_id, p.channel, p.handle, p.text, p.sent_by, p.sent_at, \
    p.status, p.event_id FROM content_publication p";

fn publication(r: Row) -> Publication {
    Publication {
        id: r.0,
        post_id: r.1,
        channel: r.2,
        handle: r.3,
        text: r.4,
        sent_by: r.5,
        sent_at: r.6,
        state: r.7,
        event_id: r.8,
    }
}

fn other(e: sqlx::Error) -> CommandError {
    CommandError::Other(e.into())
}

fn invalid(path: &str, message: &str) -> CommandError {
    CommandError::Invalid(FieldErrors {
        messages: [(path.to_owned(), message.to_owned())].into(),
        codes: [(path.to_owned(), "invalid".to_owned())].into(),
    })
}

struct StoredPost {
    id: String,
    version: i64,
    published: bool,
    title: String,
    body: String,
}

impl StoredPost {
    /// What is published or sent when the person gives no other text.
    fn text(&self) -> String {
        format!("{}\n\n{}", self.title, self.body).trim().to_owned()
    }
}

/// `published`, `title` and `body` of a row `s` of `site_post`.
const POST: &str = "json_extract(s.data, '$.published'), json_extract(s.data, '$.title'), \
    json_extract(s.data, '$.body')";

/// `(id, version, published, title, body)` of a post.
type PostRow = (String, i64, Option<bool>, Option<String>, Option<String>);

/// The post `id`, or without one the newest posts, `limit` at most.
async fn stored_posts(
    conn: &mut SqliteConnection,
    id: Option<&str>,
    limit: i64,
) -> Result<Vec<StoredPost>, CommandError> {
    let sql = format!(
        "SELECT s.id, s.version, {POST} FROM site_post s WHERE ?1 IS NULL OR s.id = ?1 \
         ORDER BY s.created_at DESC, s.id DESC LIMIT ?2"
    );
    let rows: Vec<PostRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(limit)
        .fetch_all(conn)
        .await
        .map_err(other)?;
    Ok(rows
        .into_iter()
        .map(|(id, version, published, title, body)| StoredPost {
            id,
            version,
            published: published == Some(true),
            title: title.unwrap_or_default(),
            body: body.unwrap_or_default(),
        })
        .collect())
}

async fn stored_post(conn: &mut SqliteConnection, id: &str) -> Result<StoredPost, CommandError> {
    let found = stored_posts(conn, Some(id), 1).await?.pop();
    found.ok_or(CommandError::EntityNotFound)
}

/// The Bale channel a post is sent to: the first one that is on.
async fn bale_handle(conn: &mut SqliteConnection) -> Result<Option<String>, CommandError> {
    sqlx::query_scalar(
        "SELECT json_extract(data, '$.handle') FROM content_channel_profile \
         WHERE json_extract(data, '$.channel') = 'bale' \
         AND json_extract(data, '$.enabled') = 1 ORDER BY id LIMIT 1",
    )
    .fetch_optional(conn)
    .await
    .map_err(other)
}

/// The publications of `post_id`, or of every post, on `channel` or on every
/// one, newest first (100 at most).
async fn publications(
    conn: &mut SqliteConnection,
    post_id: Option<&str>,
    channel: Option<&str>,
) -> Result<Vec<Publication>, CommandError> {
    let sql = format!(
        "{SELECT} WHERE (?1 IS NULL OR p.post_id = ?1) AND (?2 IS NULL OR p.channel = ?2) \
         ORDER BY p.sent_at DESC, p.event_id DESC, p.id DESC LIMIT 100"
    );
    let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(post_id)
        .bind(channel)
        .fetch_all(conn)
        .await
        .map_err(other)?;
    Ok(rows.into_iter().map(publication).collect())
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SendInput {
    pub post_id: String,
    /// The post's version the person looked at; a changed post is not sent.
    pub post_version: i64,
    /// What to send; without it, the post's title and body.
    #[serde(default)]
    pub text: Option<String>,
    /// Send again after an `unclear` end, once the channel has been looked at.
    #[serde(default)]
    pub again: bool,
}

/// Whether an earlier publication leaves the post free to be sent.
fn may_send(earlier: &Publication, again: bool) -> bool {
    earlier.state == "refused" || (earlier.state == "unclear" && again)
}

/// The channel to use and the text to send, or why the post cannot go.
async fn prepare(
    conn: &mut SqliteConnection,
    input: &SendInput,
) -> Result<(String, String), CommandError> {
    let post = stored_post(conn, &input.post_id).await?;
    if !post.published {
        return Err(invalid("/post_id", "این نوشته هنوز منتشر نشده است."));
    }
    if post.version != input.post_version {
        return Err(invalid(
            "/post_version",
            "نوشته تغییر کرده است؛ دوباره ببینید.",
        ));
    }
    let Some(handle) = bale_handle(conn).await? else {
        return Err(invalid("/post_id", "کانال بلهٔ فعالی تعریف نشده است."));
    };
    let text = match &input.text {
        Some(t) => t.trim().to_owned(),
        None => post.text(),
    };
    if text.is_empty() {
        return Err(invalid("/text", "متن خالی است."));
    }
    if text.chars().count() > BALE_MAX_CHARS {
        return Err(invalid(
            "/text",
            "متن برای یک پیام بله بلند است (حداکثر ۴۰۹۶ نویسه). متن کوتاه‌تری بنویسید.",
        ));
    }
    Ok((handle, text))
}

pub struct SendPost {
    db: Db,
}

#[async_trait]
impl Command for SendPost {
    const NAME: &'static str = "content.post.send";
    const DESCRIPTION: &'static str = "Send a published post to the business's Bale channel, as text. It cannot be taken back. A post goes to a channel once; after an unclear end, only with `again`.";
    const PERMISSION: &'static str = "content:publish";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    const EFFECT: Option<Effect> = Some(Effect::Outward(OnceBy::State(
        "one row a post for the channel; its state is read inside the write",
    )));
    type Input = SendInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: SendInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let earlier = publications(tx.conn(), Some(&input.post_id), Some("bale"))
            .await?
            .pop();
        if let Some(p) = &earlier
            && !may_send(p, input.again)
        {
            return Ok(json!({"already": true, "publication": p}));
        }
        let (handle, text) = prepare(tx.conn(), &input).await?;
        let id = earlier.map_or_else(|| ctx.ids.new_id(), |p| p.id);
        // Why direct (`content_publication`, a send): `text` is a person's words, which a side
        // table may not hold; a record would change the stored shape.
        sqlx::query(
            "INSERT INTO content_publication \
             (id, post_id, channel, handle, text, sent_by, sent_at, status) \
             VALUES (?, ?, 'bale', ?, ?, ?, strftime('%Y-%m-%dT%H:%M:%fZ', ?), 'queued') \
             ON CONFLICT (id) DO UPDATE SET handle = excluded.handle, text = excluded.text, \
             sent_by = excluded.sent_by, sent_at = excluded.sent_at, status = 'queued', \
             claimed_at = NULL",
        )
        .bind(&id)
        .bind(&input.post_id)
        .bind(&handle)
        .bind(&text)
        .bind(&ctx.actor.sub)
        .bind(ctx.clock.now().to_rfc3339())
        .execute(tx.conn())
        .await
        .map_err(other)?;
        tx.audit(
            ctx,
            Audit {
                entity_type: "content_publication",
                entity_id: &id,
                event: "content_publication.queued",
                changed: &["post_id", "channel", "handle", "text"],
            },
        )
        .await?;
        let p = publications(tx.conn(), Some(&input.post_id), Some("bale"))
            .await?
            .pop();
        tx.commit().await?;
        Ok(json!({"already": false, "publication": p}))
    }

    async fn dry_run(&self, _ctx: &Ctx, input: SendInput) -> Result<Option<Value>, CommandError> {
        let mut read = self.db.read().await?;
        let earlier = publications(read.conn(), Some(&input.post_id), Some("bale"))
            .await?
            .pop();
        if let Some(p) = &earlier
            && !may_send(p, input.again)
        {
            return Ok(Some(json!({"before": p, "after": p})));
        }
        let (handle, text) = prepare(read.conn(), &input).await?;
        // An earlier try with its time: a confirmation is for this try alone.
        Ok(Some(json!({"before": earlier, "after": {
            "channel": "bale", "handle": handle, "text": text,
            "note": "پیام کانال را از این‌جا نمی‌توان پس گرفت.",
        }})))
    }
}

/// What a subscription gives its command.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RecordSiteInput {
    pub entity_type: String,
    pub entity_id: String,
    pub event: String,
    pub at: String,
}

/// `(id, actor, at, before, after)` of a logged change.
type Change = (
    String,
    Option<String>,
    String,
    Option<String>,
    Option<String>,
);

/// The title and body a change left published, if that change published the
/// post: published after it and not before. The log holds every field of a
/// post.
fn published_by(before: Option<&str>, after: Option<&str>) -> Option<String> {
    let parse = |t: Option<&str>| t.and_then(|t| serde_json::from_str::<Value>(t).ok());
    let (before, after) = (parse(before), parse(after)?);
    let published = |v: &Value| v["published"] == json!(true);
    if !published(&after) || before.as_ref().is_some_and(published) {
        return None;
    }
    let field = |name: &str| after[name].as_str().unwrap_or("").to_owned();
    let post = StoredPost {
        id: String::new(),
        version: 0,
        published: true,
        title: field("title"),
        body: field("body"),
    };
    Some(post.text())
}

/// Records a publication on the website from the change that made it. Run by
/// the subscriptions on `post`; running it again records nothing twice.
pub struct RecordSite {
    db: Db,
}

#[async_trait]
impl Command for RecordSite {
    const NAME: &'static str = "content.publication.record";
    const CALLERS: &'static [karb_core::sdk::Caller] = karb_core::sdk::Caller::JOBS;
    const DESCRIPTION: &'static str =
        "System only: record a publication of a post on the website from the change that made it.";
    const PERMISSION: &'static str = RECORD_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = RecordSiteInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: RecordSiteInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let changes: Vec<Change> = sqlx::query_as(
            "SELECT id, actor, at, before, after FROM event_log \
             WHERE entity_type = 'post' AND entity_id = ? AND event = ? AND at = ? ORDER BY seq",
        )
        .bind(&input.entity_id)
        .bind(&input.event)
        .bind(&input.at)
        .fetch_all(tx.conn())
        .await
        .map_err(other)?;
        let mut recorded = 0;
        for (event_id, actor, at, before, after) in changes {
            let Some(text) = published_by(before.as_deref(), after.as_deref()) else {
                continue;
            };
            let id = ctx.ids.new_id();
            // Why direct (`content_publication`, a page found published): the same person's words
            // in `text`; and one statement leaves out an event already recorded.
            let added = sqlx::query(
                "INSERT OR IGNORE INTO content_publication \
                 (id, post_id, channel, handle, text, sent_by, sent_at, event_id, status) \
                 VALUES (?, ?, 'site', '', ?, ?, ?, ?, 'published')",
            )
            .bind(&id)
            .bind(&input.entity_id)
            .bind(&text)
            .bind(actor.unwrap_or_default())
            .bind(&at)
            .bind(&event_id)
            .execute(tx.conn())
            .await
            .map_err(other)?
            .rows_affected();
            if added == 1 {
                tx.audit(
                    ctx,
                    Audit {
                        entity_type: "content_publication",
                        entity_id: &id,
                        event: "content_publication.published",
                        changed: &["post_id", "channel", "text", "event_id"],
                    },
                )
                .await?;
                recorded += 1;
            }
        }
        tx.commit().await?;
        Ok(json!({ "recorded": recorded }))
    }
}

/// How long a `sending` row waits for its answer before nobody will give it:
/// longer than any provider's timeout.
const ANSWER_WAIT_SECS: i64 = 120;

const DELIVER_PERMISSION: &str = "content:deliver";

async fn set_status(
    tx: &mut karb_core::sdk::Tx,
    ctx: &Ctx,
    id: &str,
    status: &str,
    event: &str,
) -> Result<(), CommandError> {
    // The time of the claim is written with the claim and stays afterwards.
    let claimed = (status == "sending").then(|| ctx.clock.now().to_rfc3339());
    // Why direct (`content_publication.status`): only words of the program are written here, but
    // the row holds a person's words, so the table can't be declared.
    sqlx::query(
        "UPDATE content_publication SET status = ?, claimed_at = COALESCE(?, claimed_at) \
         WHERE id = ?",
    )
    .bind(status)
    .bind(claimed)
    .bind(id)
    .execute(tx.conn())
    .await
    .map_err(other)?;
    tx.audit(
        ctx,
        Audit {
            entity_type: "content_publication",
            entity_id: id,
            event,
            changed: &["status"],
        },
    )
    .await
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClaimInput {}

/// Takes the oldest queued send and marks it `sending`, committed before the
/// call is made. A `sending` row nobody answered for ends `unclear` here.
pub struct Claim {
    db: Db,
}

#[async_trait]
impl Command for Claim {
    const NAME: &'static str = "content.publication.claim";
    const CALLERS: &'static [karb_core::sdk::Caller] = karb_core::sdk::Caller::JOBS;
    const DESCRIPTION: &'static str = "System only: take the next queued channel send.";
    const PERMISSION: &'static str = DELIVER_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ClaimInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _input: ClaimInput) -> Result<Value, CommandError> {
        let now = ctx.clock.now().to_rfc3339();
        let mut tx = self.db.write(Self::NAME).await?;
        let lost: Vec<String> = sqlx::query_scalar(
            "SELECT id FROM content_publication WHERE status = 'sending' \
             AND unixepoch(?) - unixepoch(claimed_at) >= ?",
        )
        .bind(&now)
        .bind(ANSWER_WAIT_SECS)
        .fetch_all(tx.conn())
        .await
        .map_err(other)?;
        for id in lost {
            set_status(&mut tx, ctx, &id, "unclear", "content_publication.unclear").await?;
        }
        let next: Option<(String, String, String, String)> = sqlx::query_as(
            "SELECT id, post_id, handle, text FROM content_publication \
             WHERE status = 'queued' ORDER BY sent_at, id LIMIT 1",
        )
        .fetch_optional(tx.conn())
        .await
        .map_err(other)?;
        let Some((id, post_id, handle, text)) = next else {
            tx.commit().await?;
            return Ok(json!({"next": null}));
        };
        // A post taken back while it waited does not go.
        let published = match stored_post(tx.conn(), &post_id).await {
            Ok(post) => post.published,
            Err(CommandError::EntityNotFound) => false,
            Err(e) => return Err(e),
        };
        if !published {
            set_status(&mut tx, ctx, &id, "refused", "content_publication.refused").await?;
            tx.commit().await?;
            return Ok(json!({"next": null}));
        }
        set_status(&mut tx, ctx, &id, "sending", "content_publication.sending").await?;
        tx.commit().await?;
        Ok(json!({"next": {"id": id, "handle": handle, "text": text}}))
    }
}

/// How a send ended.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Ending {
    Sent,
    Refused,
    Unclear,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FinishInput {
    pub id: String,
    pub ending: Ending,
}

pub struct Finish {
    db: Db,
}

#[async_trait]
impl Command for Finish {
    const NAME: &'static str = "content.publication.finish";
    const CALLERS: &'static [karb_core::sdk::Caller] = karb_core::sdk::Caller::JOBS;
    const DESCRIPTION: &'static str = "System only: record how a channel send ended.";
    const PERMISSION: &'static str = DELIVER_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = FinishInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: FinishInput) -> Result<Value, CommandError> {
        let (status, event) = match input.ending {
            Ending::Sent => ("sent", "content_publication.sent"),
            Ending::Refused => ("refused", "content_publication.refused"),
            Ending::Unclear => ("unclear", "content_publication.unclear"),
        };
        let mut tx = self.db.write(Self::NAME).await?;
        let waiting: Option<String> = sqlx::query_scalar(
            "SELECT id FROM content_publication \
             WHERE id = ? AND status IN ('sending', 'unclear')",
        )
        .bind(&input.id)
        .fetch_optional(tx.conn())
        .await
        .map_err(other)?;
        let done = waiting.is_some();
        if done {
            set_status(&mut tx, ctx, &input.id, status, event).await?;
        }
        tx.commit().await?;
        Ok(json!({ "done": done }))
    }
}

const RECORD_PERMISSION: &str = "content:record";
const RECORD_PERMS: &[&str] = &[RECORD_PERMISSION];

fn on_post(name: &'static str, event: &'static str) -> SubscriptionDecl {
    SubscriptionDecl {
        name,
        event,
        command: RecordSite::NAME,
        delay: std::time::Duration::ZERO,
        perms: RECORD_PERMS,
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListInput {
    #[serde(default)]
    pub post_id: Option<String>,
}

pub struct ListPublications {
    db: Db,
}

#[async_trait]
impl Command for ListPublications {
    const NAME: &'static str = "content.publication.list";
    const DESCRIPTION: &'static str = "What was published or sent: who, when, which text and its state, newest first (100 at most). People only.";
    const PERMISSION: &'static str = "content:publish";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ListInput;
    type Output = Value;

    async fn execute(&self, _ctx: &Ctx, input: ListInput) -> Result<Value, CommandError> {
        let mut read = self.db.read().await?;
        let items = publications(read.conn(), input.post_id.as_deref(), None).await?;
        Ok(json!({ "items": items }))
    }
}

pub struct Content;

impl Module for Content {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<ChannelProfile>();
        m.setup(SETUP);
        m.setup(plan::table());
        m.command_with(|db| SendPost { db });
        m.command_with(|db| RecordSite { db });
        m.command_with(|db| Claim { db });
        m.command_with(|db| Finish { db });
        m.sends_once(Claim::NAME, Finish::NAME);
        m.command_with(|db| ListPublications { db });
        m.command_with(|db| plan::Add { db });
        m.command_with(|db| plan::Move { db });
        m.command_with(|db| plan::Cancel { db });
        m.command_with(|db| plan::Week { db });
        m.on(on_post("content.post.created", "post.created"));
        m.on(on_post("content.post.updated", "post.updated"));
    }
}
