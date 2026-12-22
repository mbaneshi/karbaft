//! Publishing by hand (#388): the channels a business owns, one command that
//! sends a published post to one of them when a person says so, and the
//! record of every publication: who, when and which text. A post goes to a
//! channel once. Nothing here sends by itself.

use karb_core::sdk::sqlx::{self, SqliteConnection};
use karb_core::sdk::{
    Audit, Autonomy, Command, CommandError, Ctx, Db, Entity, FieldErrors, Module, ModuleBuilder,
    Value, async_trait, json, outbox,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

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
    outbox_id TEXT NOT NULL,
    UNIQUE (post_id, channel)
);
";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    Bale,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["channel", "handle", "voice", "enabled"],
    "x-icon" = "send",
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
    /// `pending`, `sent` or `failed`, as the outbox has it. A failed send is
    /// retried from the failed messages list, not by sending again.
    pub state: String,
}

type Row = (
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
    o.status FROM content_publication p LEFT JOIN outbox o ON o.id = p.outbox_id";

fn publication(r: Row) -> Publication {
    Publication {
        id: r.0,
        post_id: r.1,
        channel: r.2,
        handle: r.3,
        text: r.4,
        sent_by: r.5,
        sent_at: r.6,
        // The outbox drops nothing it still has to send.
        state: r.7.unwrap_or_else(|| "sent".to_owned()),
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

async fn stored_post(conn: &mut SqliteConnection, id: &str) -> Result<StoredPost, CommandError> {
    let row: Option<(Option<bool>, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT json_extract(data, '$.published'), json_extract(data, '$.title'), \
         json_extract(data, '$.body') FROM site_post WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
    .map_err(other)?;
    let (published, title, body) = row.ok_or(CommandError::EntityNotFound)?;
    Ok(StoredPost {
        published: published == Some(true),
        title: title.unwrap_or_default(),
        body: body.unwrap_or_default(),
    })
}

async fn sent_already(
    conn: &mut SqliteConnection,
    post_id: &str,
    channel: &str,
) -> Result<Option<Publication>, CommandError> {
    let sql = format!("{SELECT} WHERE p.post_id = ? AND p.channel = ?");
    let row: Option<Row> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(post_id)
        .bind(channel)
        .fetch_optional(conn)
        .await
        .map_err(other)?;
    Ok(row.map(publication))
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SendInput {
    pub post_id: String,
    /// What to send; without it, the post's title and body.
    #[serde(default)]
    pub text: Option<String>,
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
    let handle: Option<String> = sqlx::query_scalar(
        "SELECT json_extract(data, '$.handle') FROM content_channel_profile \
         WHERE json_extract(data, '$.channel') = 'bale' \
         AND json_extract(data, '$.enabled') = 1 ORDER BY id LIMIT 1",
    )
    .fetch_optional(&mut *conn)
    .await
    .map_err(other)?;
    let Some(handle) = handle else {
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
    const DESCRIPTION: &'static str = "Send a published post to the business's Bale channel, as text. It cannot be taken back. A post goes to a channel once.";
    const PERMISSION: &'static str = "content:publish";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = SendInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: SendInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        if let Some(p) = sent_already(tx.conn(), &input.post_id, "bale").await? {
            return Ok(json!({"already": true, "publication": p}));
        }
        let (handle, text) = prepare(tx.conn(), &input).await?;
        let outbox_id = outbox::enqueue(tx.conn(), ctx, "bale", &handle, &text)
            .await
            .map_err(CommandError::Other)?;
        let id = ctx.ids.new_id();
        sqlx::query(
            "INSERT INTO content_publication \
             (id, post_id, channel, handle, text, sent_by, sent_at, outbox_id) \
             VALUES (?, ?, 'bale', ?, ?, ?, strftime('%Y-%m-%dT%H:%M:%fZ', ?), ?)",
        )
        .bind(&id)
        .bind(&input.post_id)
        .bind(&handle)
        .bind(&text)
        .bind(&ctx.actor.sub)
        .bind(ctx.clock.now().to_rfc3339())
        .bind(&outbox_id)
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
        let p = sent_already(tx.conn(), &input.post_id, "bale").await?;
        tx.commit().await?;
        Ok(json!({"already": false, "publication": p}))
    }

    async fn dry_run(&self, _ctx: &Ctx, input: SendInput) -> Result<Option<Value>, CommandError> {
        let mut read = self.db.read().await?;
        if let Some(p) = sent_already(read.conn(), &input.post_id, "bale").await? {
            return Ok(Some(json!({"before": p, "after": p})));
        }
        let (handle, text) = prepare(read.conn(), &input).await?;
        Ok(Some(json!({"before": null, "after": {
            "channel": "bale", "handle": handle, "text": text,
            "note": "پیام کانال را از این‌جا نمی‌توان پس گرفت.",
        }})))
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
    const DESCRIPTION: &'static str = "What was sent to a channel: who, when, which text and its state, newest first (100 at most). People only.";
    const PERMISSION: &'static str = "content:publish";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ListInput;
    type Output = Value;

    async fn execute(&self, _ctx: &Ctx, input: ListInput) -> Result<Value, CommandError> {
        let mut read = self.db.read().await?;
        let sql = format!(
            "{SELECT} WHERE ?1 IS NULL OR p.post_id = ?1 ORDER BY p.sent_at DESC, p.id DESC LIMIT 100"
        );
        let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(input.post_id)
            .fetch_all(read.conn())
            .await
            .map_err(other)?;
        let items: Vec<Publication> = rows.into_iter().map(publication).collect();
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
        m.command_with(|db| SendPost { db });
        m.command_with(|db| ListPublications { db });
    }
}
