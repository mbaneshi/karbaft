//! A request for a drafted post (#389) and what the writer's run may know
//! about it: the owner's note, the business's name and the channel's voice.
//! The server stores the request and starts the run (`content.draft.start`).

use karb_core::sdk::sqlx;
use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Ctx, Db, Entity, ModuleBuilder, Value, async_trait,
    json,
};
use karb_core::settings::SettingsGroup;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const MAX_BUSINESS_NAME: usize = 100;

/// Requests a site stores in one Jalali month, unless it sets another number.
pub const MONTHLY_CAP: u32 = 10;

fn monthly_cap() -> u32 {
    MONTHLY_CAP
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct WriterSettings {
    #[serde(default = "monthly_cap")]
    #[schemars(extend("x-label" = "سقف پیش‌نویس در هر ماه"))]
    pub monthly_cap: u32,
}

impl Default for WriterSettings {
    fn default() -> WriterSettings {
        WriterSettings {
            monthly_cap: MONTHLY_CAP,
        }
    }
}

impl SettingsGroup for WriterSettings {
    const GROUP: &'static str = "content_writer";
    const LABEL: &'static str = "نویسندهٔ محتوا";
    const AUDIT_VALUES: &'static [&'static str] = &["monthly_cap"];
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
    const DESCRIPTION: &'static str =
        "For a draft request: the owner's note, the business's name and the channel's voice.";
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
        let mut read = self.db.read().await?;
        let business: Option<Option<String>> = sqlx::query_scalar(
            "SELECT json_extract(value, '$.name') FROM settings WHERE \"group\" = 'site'",
        )
        .fetch_optional(read.conn())
        .await
        .map_err(crate::other)?;
        let business: String = business
            .flatten()
            .unwrap_or_default()
            .trim()
            .chars()
            .take(MAX_BUSINESS_NAME)
            .collect();
        let voice: Option<Option<String>> = sqlx::query_scalar(
            "SELECT json_extract(data, '$.voice') FROM content_channel_profile \
             WHERE json_extract(data, '$.enabled') = 1 ORDER BY id LIMIT 1",
        )
        .fetch_optional(read.conn())
        .await
        .map_err(crate::other)?;
        Ok(json!({
            "note": request["data"]["note"].as_str().unwrap_or(""),
            "business": business,
            "voice": voice.flatten().unwrap_or_default().trim(),
        }))
    }
}

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.entity::<DraftRequest>();
    m.command_with(|db| Brief { db });
}
