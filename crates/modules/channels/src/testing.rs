//! Helpers for tests, here and in later tasks. Not part of the module's
//! surface: [`ChannelsForTests`] is the module plus one command that writes
//! the two record types through the same sealed path the real commands use.

use crate::{Channels, guard};
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Module, ModuleBuilder, async_trait,
};
use serde_json::{Value, json};

#[doc(hidden)]
pub struct ChannelsForTests;

impl Module for ChannelsForTests {
    fn manifest(&self) -> &'static str {
        Channels.manifest()
    }
    fn register(&self, m: &mut ModuleBuilder) {
        Channels.register(m);
        m.command_with(|db| SealedWrite { db });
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
