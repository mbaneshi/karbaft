//! The two records: a thread and its messages. A phone number or chat id and
//! what was written are personal data: kept 180 days, never shown to the
//! assistant, never exported.

use crate::guard;
use karb_core::sdk::{Ctx, Entity, SqliteConnection, Value, anyhow};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Days a message is kept, and an emptied thread after its last activity.
pub const RETENTION_DAYS: u32 = 180;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = [
        "address",
        "channel",
        "state",
        "contact_id",
        "assignee",
        "account",
        "unread",
        "last_in_at",
        "last_out_at"
    ],
    "x-icon" = "envelope",
    "x-section" = "audience",
    "x-description" = "گفتگوی یک مشتری با کسب‌وکار، با پیامک یا بله."
))]
pub struct Thread {
    /// `sms` or `bale`.
    #[schemars(extend("x-label" = "کانال", "x-agent" = true))]
    pub channel: String,
    /// The business's own account; empty until a message arrives.
    #[serde(default)]
    #[schemars(extend("x-label" = "حساب"))]
    pub account: String,
    /// E.164 phone number, or a Bale chat id.
    #[schemars(
        length(min = 1, max = 64),
        extend("x-label" = "نشانی", "x-widget" = "text")
    )]
    pub address: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "مخاطب", "x-agent" = true))]
    pub contact_id: Option<String>,
    /// `open`, `waiting` or `closed`.
    #[schemars(extend("x-label" = "وضعیت", "x-agent" = true))]
    pub state: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "آخرین پیام دریافتی", "x-agent" = true))]
    pub last_in_at: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "آخرین پیام ارسالی", "x-agent" = true))]
    pub last_out_at: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "خوانده‌نشده", "x-agent" = true))]
    pub unread: u32,
    #[serde(default)]
    #[schemars(extend("x-label" = "مسئول"))]
    pub assignee: Option<String>,
}

impl Entity for Thread {
    const TYPE: &'static str = "channels_thread";
    const LABEL: &'static str = "گفتگو";
    const LABEL_PLURAL: &'static str = "گفتگوها";
    const TITLE_FIELD: &'static str = "address";
    const RETENTION_DAYS: Option<u32> = Some(RETENTION_DAYS);
    /// A live thread stays: it goes only once no message is left in it and
    /// its latest activity (last sent, last received, or its creation) is
    /// past the cutoff. Messages keep their own 180 days by `created_at`.
    const RETENTION_WHERE: Option<&'static str> = Some(
        "NOT EXISTS (SELECT 1 FROM channels_channels_message m
                     WHERE json_extract(m.data, '$.thread_id') = +t.id)
         AND MAX(COALESCE(json_extract(t.data, '$.last_out_at'), ''),
                 COALESCE(json_extract(t.data, '$.last_in_at'), ''),
                 t.created_at) < ?1",
    );

    async fn on_created(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        _id: &str,
        _data: &Value,
    ) -> anyhow::Result<()> {
        guard::consume(tx, Self::TYPE).await
    }

    async fn on_updated(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        _id: &str,
        _data: &Value,
    ) -> anyhow::Result<()> {
        guard::consume(tx, Self::TYPE).await
    }

    async fn on_deleted(tx: &mut SqliteConnection, ctx: &Ctx, _id: &str) -> anyhow::Result<()> {
        guard::consume_delete(tx, ctx, Self::TYPE).await
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = [
        "thread_id",
        "direction",
        "body",
        "origin",
        "kind",
        "purpose",
        "refused",
        "outbox_id",
        "provider_ref",
        "proposal_id"
    ],
    "x-icon" = "envelope",
    "x-section" = "audience",
    "x-description" = "یک پیام در یک گفتگو."
))]
pub struct Message {
    #[schemars(extend("x-label" = "گفتگو", "x-ref" = "channels_thread"))]
    pub thread_id: String,
    /// `in` or `out`.
    #[schemars(extend("x-label" = "جهت", "x-agent" = true))]
    pub direction: String,
    #[schemars(
        length(max = 4000),
        extend("x-label" = "متن", "x-widget" = "textarea")
    )]
    pub body: String,
    /// `text`.
    #[schemars(extend("x-label" = "نوع", "x-agent" = true))]
    pub kind: String,
    /// `customer`, `human`, `agent`, `rule` or `code`.
    #[schemars(extend("x-label" = "فرستنده", "x-agent" = true))]
    pub origin: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "پیشنهاد"))]
    pub proposal_id: Option<String>,
    /// `service` or `marketing`.
    #[serde(default)]
    #[schemars(extend("x-label" = "هدف"))]
    pub purpose: Option<String>,
    /// The provider's id; inbound only.
    #[serde(default)]
    #[schemars(extend("x-label" = "شناسهٔ ارائه‌دهنده"))]
    pub provider_ref: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "صف ارسال"))]
    pub outbox_id: Option<String>,
    /// Why a send was refused; outbound only.
    #[serde(default)]
    #[schemars(extend("x-label" = "دلیل رد"))]
    pub refused: Option<String>,
}

impl Entity for Message {
    const TYPE: &'static str = "channels_message";
    const LABEL: &'static str = "پیام";
    const LABEL_PLURAL: &'static str = "پیام‌ها";
    const TITLE_FIELD: &'static str = "body";
    const RETENTION_DAYS: Option<u32> = Some(RETENTION_DAYS);

    async fn on_created(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        _id: &str,
        _data: &Value,
    ) -> anyhow::Result<()> {
        guard::consume(tx, Self::TYPE).await
    }

    async fn on_updated(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        _id: &str,
        _data: &Value,
    ) -> anyhow::Result<()> {
        guard::consume(tx, Self::TYPE).await
    }

    async fn on_deleted(tx: &mut SqliteConnection, ctx: &Ctx, _id: &str) -> anyhow::Result<()> {
        guard::consume_delete(tx, ctx, Self::TYPE).await
    }
}
