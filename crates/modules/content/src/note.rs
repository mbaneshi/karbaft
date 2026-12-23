//! The short text filed with a post (#389): what the owner's later Bale send
//! starts from. Storing it sends nothing.

use karb_core::sdk::sqlx::{self, SqliteConnection};
use karb_core::sdk::{
    Audit, Autonomy, Command, CommandError, Ctx, Db, ModuleBuilder, Value, async_trait, json,
};
use schemars::JsonSchema;
use serde::Deserialize;

pub const MAX_SHORT_TEXT: usize = 1000;

const SETUP: &str = "
CREATE TABLE IF NOT EXISTS content_post_note (
    post_id TEXT PRIMARY KEY,
    short_text TEXT NOT NULL
);
";

pub(crate) async fn short_text(
    conn: &mut SqliteConnection,
    post_id: &str,
) -> Result<Option<String>, CommandError> {
    sqlx::query_scalar("SELECT short_text FROM content_post_note WHERE post_id = ?")
        .bind(post_id)
        .fetch_optional(conn)
        .await
        .map_err(crate::other)
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NoteInput {
    pub post_id: String,
    #[schemars(length(min = 1, max = 1000))]
    pub short_text: String,
}

pub struct SetNote {
    db: Db,
}

#[async_trait]
impl Command for SetNote {
    const NAME: &'static str = "content.post.note";
    const DESCRIPTION: &'static str =
        "Keep the short text a later Bale send of a post starts from. It sends nothing.";
    const PERMISSION: &'static str = "content:file";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = NoteInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: NoteInput) -> Result<Value, CommandError> {
        let text = input.short_text.trim();
        if text.is_empty() || text.chars().count() > MAX_SHORT_TEXT {
            return Err(crate::invalid(
                "/short_text",
                "متن کوتاه باید ۱ تا ۱۰۰۰ نویسه باشد.",
            ));
        }
        let mut tx = self.db.write(Self::NAME).await?;
        sqlx::query("SELECT 1 FROM site_post WHERE id = ?")
            .bind(&input.post_id)
            .fetch_optional(tx.conn())
            .await
            .map_err(crate::other)?
            .ok_or(CommandError::EntityNotFound)?;
        sqlx::query(
            "INSERT INTO content_post_note (post_id, short_text) VALUES (?, ?) \
             ON CONFLICT (post_id) DO UPDATE SET short_text = excluded.short_text",
        )
        .bind(&input.post_id)
        .bind(text)
        .execute(tx.conn())
        .await
        .map_err(crate::other)?;
        tx.audit(
            ctx,
            Audit {
                entity_type: "content_post_note",
                entity_id: &input.post_id,
                event: "content_post_note.kept",
                changed: &["short_text"],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(json!({}))
    }
}

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.setup(SETUP);
    m.command_with(|db| SetNote { db });
}
