//! A request for a drafted post (#389): the owner names a subject, may add a
//! note and may point at one service or product. Storing it starts no run and
//! calls no model. The writer's run reads the request back by its id, with the
//! business's name and the channel's voice. The writer is off until a person
//! turns it on, and a site stores ten requests in thirty days.

use karb_core::sdk::sqlx::{self, SqliteConnection};
use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Ctx, Db, Entity, ModuleBuilder, Value, async_trait,
    json,
};
use karb_core::settings::SettingsGroup;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const MAX_SUBJECT: usize = 200;
const MAX_NOTE: usize = 500;
const MAX_BUSINESS_NAME: usize = 100;
/// Requests a site may store in [`LIMIT_DAYS`].
pub const MONTHLY_LIMIT: i64 = 10;
const LIMIT_DAYS: i64 = 30;

#[derive(Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct WriterSettings {
    #[serde(default)]
    #[schemars(extend("x-label" = "نویسندهٔ محتوا روشن باشد"))]
    pub enabled: bool,
}

impl SettingsGroup for WriterSettings {
    const GROUP: &'static str = "content_writer";
    const LABEL: &'static str = "نویسندهٔ محتوا";
    const AUDIT_VALUES: &'static [&'static str] = &["enabled"];
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["subject", "note"],
    "x-icon" = "send",
    "x-description" = "درخواست‌های نوشتن پیش‌نویس. پس از ۹۰ روز پاک می‌شوند."
))]
pub struct DraftRequest {
    #[schemars(
        length(min = 1, max = 200),
        extend("x-label" = "موضوع", "x-widget" = "text")
    )]
    pub subject: String,
    /// The owner's own text; it steers angle and tone only.
    #[serde(default)]
    #[schemars(length(max = 500), extend("x-label" = "یادداشت", "x-widget" = "textarea"))]
    pub note: String,
    /// The service the post is about, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-hidden" = true))]
    pub service_id: Option<String>,
    /// The product the post is about, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-hidden" = true))]
    pub product_id: Option<String>,
}

impl Entity for DraftRequest {
    const TYPE: &'static str = "draft_request";
    const LABEL: &'static str = "درخواست پیش‌نویس";
    const LABEL_PLURAL: &'static str = "درخواست‌های پیش‌نویس";
    const TITLE_FIELD: &'static str = "subject";
    /// A working record.
    const RETENTION_DAYS: Option<u32> = Some(90);
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StartInput {
    #[schemars(length(min = 1, max = 200))]
    pub subject: String,
    #[serde(default)]
    #[schemars(length(max = 500))]
    pub note: String,
    /// One service or one product, not both.
    #[serde(default)]
    pub service_id: Option<String>,
    #[serde(default)]
    pub product_id: Option<String>,
}

/// An empty choice is no choice.
fn chosen(id: &Option<String>) -> Option<&str> {
    id.as_deref().map(str::trim).filter(|i| !i.is_empty())
}

pub struct Start {
    db: Db,
}

#[async_trait]
impl Command for Start {
    const NAME: &'static str = "content.draft.start";
    const DESCRIPTION: &'static str = "Store a request for a drafted post: a subject, an optional note and at most one service or product. It starts nothing itself.";
    const PERMISSION: &'static str = "content:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = StartInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: StartInput) -> Result<Value, CommandError> {
        let (subject, note) = (input.subject.trim(), input.note.trim());
        if subject.is_empty() || subject.chars().count() > MAX_SUBJECT {
            return Err(crate::invalid(
                "/subject",
                "موضوع باید ۱ تا ۲۰۰ نویسه باشد.",
            ));
        }
        if note.chars().count() > MAX_NOTE {
            return Err(crate::invalid("/note", "یادداشت حداکثر ۵۰۰ نویسه است."));
        }
        let (service, product) = (chosen(&input.service_id), chosen(&input.product_id));
        if service.is_some() && product.is_some() {
            return Err(crate::invalid(
                "/product_id",
                "یا یک خدمت را انتخاب کنید یا یک محصول.",
            ));
        }
        let mut data = json!({"subject": subject, "note": note});
        let mut tx = self.db.write(Self::NAME).await?;
        if !enabled(tx.conn()).await? {
            return Err(crate::invalid("/subject", OFF));
        }
        // Counted in the log, so deleting a request frees no place.
        let used: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM event_log WHERE entity_type = 'draft_request' \
             AND event = 'draft_request.created' \
             AND at >= strftime('%Y-%m-%dT%H:%M:%fZ', ?, ?)",
        )
        .bind(ctx.clock.now().to_rfc3339())
        .bind(format!("-{LIMIT_DAYS} days"))
        .fetch_one(tx.conn())
        .await
        .map_err(crate::other)?;
        if used >= MONTHLY_LIMIT {
            return Err(crate::invalid(
                "/subject",
                "سقف ده پیش‌نویس در سی روز پر شده است.",
            ));
        }
        if let Some(id) = service {
            exists(tx.conn(), "appointments_service", id, "/service_id").await?;
            data["service_id"] = json!(id);
        }
        if let Some(id) = product {
            exists(tx.conn(), "shop_product", id, "/product_id").await?;
            data["product_id"] = json!(id);
        }
        let (id, _) = tx.create(ctx, DraftRequest::TYPE, data.clone()).await?;
        tx.commit().await?;
        data["id"] = json!(id);
        data.as_object_mut().expect("an object").remove("note");
        Ok(data)
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BriefInput {
    /// The id of a stored draft request.
    pub id: String,
}

pub struct Brief {
    db: Db,
}

#[async_trait]
impl Command for Brief {
    const NAME: &'static str = "content.draft.brief";
    const DESCRIPTION: &'static str = "For a draft request: its subject, the owner's note and the chosen service or product, with the business's name and the channel's voice where the site has them.";
    const PERMISSION: &'static str = "content:read";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    type Input = BriefInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: BriefInput) -> Result<Value, CommandError> {
        // `Auto` would let an anonymous visitor in.
        if ctx.actor.kind == ActorKind::Visitor {
            return Err(CommandError::Forbidden {
                reason: format!("visitors may not run {}", Self::NAME),
            });
        }
        let request = self.db.get(DraftRequest::TYPE, &input.id).await?;
        let request = request.ok_or(CommandError::EntityNotFound)?;
        let data = &request["data"];
        let mut out = json!({
            "subject": data["subject"].as_str().unwrap_or(""),
            "note": data["note"].as_str().unwrap_or(""),
        });
        for key in ["service_id", "product_id"] {
            if let Some(id) = data[key].as_str() {
                out[key] = json!(id);
            }
        }
        let mut read = self.db.read().await?;
        let name: Option<Option<String>> = sqlx::query_scalar(
            "SELECT json_extract(value, '$.name') FROM settings WHERE \"group\" = 'site'",
        )
        .fetch_optional(read.conn())
        .await
        .map_err(crate::other)?;
        let name: String = name
            .flatten()
            .unwrap_or_default()
            .trim()
            .chars()
            .take(MAX_BUSINESS_NAME)
            .collect();
        if !name.is_empty() {
            out["business_name"] = json!(name);
        }
        let voice: Option<Option<String>> = sqlx::query_scalar(
            "SELECT json_extract(data, '$.voice') FROM content_channel_profile \
             WHERE json_extract(data, '$.enabled') = 1 ORDER BY id LIMIT 1",
        )
        .fetch_optional(read.conn())
        .await
        .map_err(crate::other)?;
        if let Some(voice) = voice.flatten().filter(|v| !v.trim().is_empty()) {
            out["voice"] = json!(voice.trim());
        }
        Ok(out)
    }
}

pub(crate) const OFF: &str = "نویسندهٔ محتوا خاموش است؛ از تنظیمات روشنش کنید.";

/// Whether a person has turned the writer on.
pub(crate) async fn enabled(conn: &mut SqliteConnection) -> Result<bool, CommandError> {
    let on: Option<Option<bool>> = sqlx::query_scalar(
        "SELECT json_extract(value, '$.enabled') FROM settings WHERE \"group\" = 'content_writer'",
    )
    .fetch_optional(conn)
    .await
    .map_err(crate::other)?;
    Ok(on.flatten() == Some(true))
}

/// A missing module has no table: that reads as not found too.
async fn exists(
    conn: &mut SqliteConnection,
    table: &str,
    id: &str,
    path: &str,
) -> Result<(), CommandError> {
    let missing = || crate::invalid(path, "پیدا نشد.");
    let table_there: Option<i64> =
        sqlx::query_scalar("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?")
            .bind(table)
            .fetch_optional(&mut *conn)
            .await
            .map_err(crate::other)?;
    if table_there.is_none() {
        return Err(missing());
    }
    let sql = format!("SELECT 1 FROM {table} WHERE id = ?");
    let row: Option<i64> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(conn)
        .await
        .map_err(crate::other)?;
    row.map(|_| ()).ok_or_else(missing)
}

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.entity::<DraftRequest>();
    m.command_with(|db| Start { db });
    m.command_with(|db| Brief { db });
}
