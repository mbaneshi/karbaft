//! Helpers for tests, here and in later tasks. Not part of the module's
//! surface: [`ChannelsForTests`] is the module plus one command that writes
//! the two record types through the same sealed path the real commands use.

use crate::records::{Message, Thread};
use crate::{Channels, guard};
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Entity, Module, ModuleBuilder, anyhow, async_trait,
};
use serde_json::{Value, json};

pub use crate::reply::answer_window;

#[doc(hidden)]
pub struct ChannelsForTests;

impl Module for ChannelsForTests {
    fn manifest(&self) -> &'static str {
        Channels.manifest()
    }
    fn register(&self, m: &mut ModuleBuilder) {
        Channels.register(m);
        m.command_with(|db| SealedWrite { db });
        m.command_with(|db| SeedThread { db });
    }
}

struct SealedWrite {
    db: Db,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SealedWriteInput {
    /// `create`, `update` or `delete`.
    op: String,
    type_: String,
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    version: Option<i64>,
    #[serde(default)]
    data: Option<Value>,
}

#[async_trait]
impl Command for SealedWrite {
    const NAME: &'static str = SEALED_WRITE;
    const DESCRIPTION: &'static str = "Test only: one sealed write of a channels record.";
    const PERMISSION: &'static str = "channels_thread:create";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SealedWriteInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: SealedWriteInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        guard::sealed(tx.conn(), &i.type_).await?;
        let mut out = json!({});
        let id = i.id.clone().unwrap_or_default();
        let version = i.version.unwrap_or(1);
        match i.op.as_str() {
            "create" => {
                let (new_id, _) = tx.create(ctx, &i.type_, i.data.unwrap_or_default()).await?;
                out = json!({ "id": new_id });
            }
            "update" => {
                tx.update(ctx, &i.type_, &id, i.data.unwrap_or_default(), version)
                    .await?;
            }
            "delete" => tx.delete(ctx, &i.type_, &id, version).await?,
            other => {
                return Err(CommandError::Other(karb_core::sdk::anyhow::anyhow!(
                    "unknown op {other}"
                )));
            }
        }
        guard::check_consumed(tx.conn()).await?;
        tx.commit().await?;
        Ok(out)
    }
}

/// The command that writes one sealed record (test only).
pub const SEALED_WRITE: &str = "channels.test.sealed_write";

/// Input of [`SEALED_WRITE`] for a sealed create of `type_`; run it with
/// `site.run(SEALED_WRITE, sealed_create(..))`, the answer holds `id`.
pub fn sealed_create(type_: &str, data: Value) -> Value {
    json!({"op": "create", "type_": type_, "data": data})
}

/// Input of [`SEALED_WRITE`] for a sealed update.
pub fn sealed_update(type_: &str, id: &str, version: i64, data: Value) -> Value {
    json!({"op": "update", "type_": type_, "id": id, "version": version, "data": data})
}

/// Input of [`SEALED_WRITE`] for a sealed delete.
pub fn sealed_delete(type_: &str, id: &str, version: i64) -> Value {
    json!({"op": "delete", "type_": type_, "id": id, "version": version})
}

/// The command that seeds one thread, and maybe one inbound message in it
/// (test only).
pub const SEED_THREAD: &str = "channels.test.seed_thread";

/// Input of [`SEED_THREAD`]: an open thread on `channel` to `address`
/// (stored as the real commands store it), with `last_in_at` as given and,
/// when `inbound` is a body, one message from the customer. The answer
/// holds `thread_id` and `message_id` (null without `inbound`).
pub fn seed_thread(
    channel: &str,
    address: &str,
    contact_id: Option<&str>,
    last_in_at: Option<&str>,
    inbound: Option<&str>,
) -> Value {
    json!({"channel": channel, "address": address, "contact_id": contact_id,
           "last_in_at": last_in_at, "inbound": inbound})
}

struct SeedThread {
    db: Db,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SeedThreadInput {
    channel: String,
    address: String,
    #[serde(default)]
    contact_id: Option<String>,
    #[serde(default)]
    last_in_at: Option<String>,
    #[serde(default)]
    inbound: Option<String>,
}

#[async_trait]
impl Command for SeedThread {
    const NAME: &'static str = SEED_THREAD;
    const DESCRIPTION: &'static str =
        "Test only: one sealed thread, maybe with a customer's message.";
    const PERMISSION: &'static str = "channels_thread:create";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SeedThreadInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: SeedThreadInput) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let country = karb_core::sdk::country_in(tx.conn()).await?;
        let thread = Thread {
            address: crate::send::address_key(&i.channel, &i.address, country),
            channel: i.channel,
            account: String::new(),
            contact_id: i.contact_id,
            state: "open".to_owned(),
            last_in_at: i.last_in_at,
            last_out_at: None,
            unread: 0,
            assignee: None,
        };
        guard::sealed(tx.conn(), Thread::TYPE).await?;
        let data = serde_json::to_value(&thread).map_err(anyhow::Error::from)?;
        let (thread_id, _) = tx.create(ctx, Thread::TYPE, data).await?;
        let mut message_id = None;
        if let Some(body) = i.inbound {
            let message = Message {
                thread_id: thread_id.clone(),
                direction: "in".to_owned(),
                body,
                kind: "text".to_owned(),
                origin: "customer".to_owned(),
                proposal_id: None,
                purpose: None,
                provider_ref: None,
                outbox_id: None,
                refused: None,
            };
            guard::sealed(tx.conn(), Message::TYPE).await?;
            let data = serde_json::to_value(&message).map_err(anyhow::Error::from)?;
            let (id, _) = tx.create(ctx, Message::TYPE, data).await?;
            message_id = Some(id);
        }
        guard::check_consumed(tx.conn()).await?;
        tx.commit().await?;
        Ok(json!({"thread_id": thread_id, "message_id": message_id}))
    }
}
