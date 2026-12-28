use super::{SettingsError, SettingsStore};
use crate::command::{Autonomy, Command, CommandError, Commands};
use crate::ctx::Ctx;
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// `settings.update`: delegates to the store, which owns optimistic locking,
/// the single transaction, revision, event-log row and the event after commit.
pub struct UpdateSettings(SettingsStore);

impl UpdateSettings {
    pub fn new(store: SettingsStore) -> UpdateSettings {
        UpdateSettings(store)
    }
}

impl SettingsStore {
    /// Saving a group: the store's own command.
    pub fn register_commands(&self, commands: &mut Commands) {
        commands.register(UpdateSettings(self.clone()));
    }
}

#[derive(Deserialize, JsonSchema)]
pub struct UpdateSettingsInput {
    pub group: String,
    pub value: Value,
    /// The version the caller last saw (0 if never saved).
    pub version: i64,
}

#[derive(Serialize)]
pub struct UpdateSettingsOutput {
    pub version: i64,
}

#[async_trait]
impl Command for UpdateSettings {
    const NAME: &'static str = "settings.update";
    const DESCRIPTION: &'static str = "Update one settings group (optimistic lock by version).";
    const PERMISSION: &'static str = "settings:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = UpdateSettingsInput;
    type Output = UpdateSettingsOutput;

    async fn execute(
        &self,
        ctx: &Ctx,
        input: UpdateSettingsInput,
    ) -> Result<UpdateSettingsOutput, CommandError> {
        let saved = self.0.put(ctx, &input.group, input.value, input.version);
        let version = saved.await?;
        Ok(UpdateSettingsOutput { version })
    }
}

impl From<SettingsError> for CommandError {
    fn from(e: SettingsError) -> CommandError {
        match e {
            SettingsError::UnknownGroup => CommandError::UnknownGroup,
            SettingsError::Conflict { current } => CommandError::Conflict { current },
            SettingsError::Invalid(errs) => CommandError::Invalid(errs),
            SettingsError::Other(err) => CommandError::Other(err),
        }
    }
}
