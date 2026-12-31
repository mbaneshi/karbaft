//! `appointment.release_hold`: the server route runs it when the code SMS
//! could not be sent, so a hold nobody can confirm does not keep the slot
//! for its full `hold_min`. A system command: no visitor, agent or person
//! runs it.

use crate::due::load;
use crate::hold::drop_code;
use karb_core::sdk::{Autonomy, Command, CommandError, Ctx, Db, Value, async_trait};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReleaseInput {
    pub booking: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Released {
    /// True when a `held` booking was set to `expired` by this call.
    pub released: bool,
}

pub struct ReleaseHold {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for ReleaseHold {
    const NAME: &'static str = "appointment.release_hold";
    const DESCRIPTION: &'static str = "Release a held booking whose code could not be sent: it becomes expired and its time is free again. Any other status is left as it is. System only.";
    const PERMISSION: &'static str = "appointment:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ReleaseInput;
    type Output = Released;

    async fn execute(&self, ctx: &Ctx, input: ReleaseInput) -> Result<Released, CommandError> {
        let id = input.booking.trim();
        let mut tx = self.db.write(Self::NAME).await?;
        let row = load(&mut tx, id).await?;
        let (mut data, version) = row.ok_or(CommandError::EntityNotFound)?;
        if data["status"].as_str() != Some("held") {
            return Ok(Released { released: false });
        }
        // The update hook frees the cells.
        data["status"] = Value::from("expired");
        tx.update(ctx, "booking", id, data, version).await?;
        drop_code(&mut tx, id).await?;
        tx.commit().await?;
        Ok(Released { released: true })
    }
}
