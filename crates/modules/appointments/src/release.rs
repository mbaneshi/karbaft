//! `appointment.release_hold`: the server route runs it when the code SMS
//! could not be sent, so a hold nobody can confirm does not keep the slot
//! for its full `hold_min`. A system command: no visitor, agent or person
//! runs it.

use karb_core::sdk::{Autonomy, Command, CommandError, Ctx, Db, Value, anyhow, async_trait, sqlx};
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

fn other(e: impl Into<anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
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
        let row: Option<(String, i64)> =
            sqlx::query_as("SELECT data, version FROM appointments_booking WHERE id = ?")
                .bind(id)
                .fetch_optional(tx.conn())
                .await
                .map_err(other)?;
        let Some((text, version)) = row else {
            return Err(CommandError::EntityNotFound);
        };
        let mut data: Value = serde_json::from_str(&text).map_err(other)?;
        if data["status"].as_str() != Some("held") {
            return Ok(Released { released: false });
        }
        // The update hook frees the cells.
        data["status"] = Value::from("expired");
        tx.update(ctx, "booking", id, data, version).await?;
        sqlx::query("DELETE FROM appointments_hold_code WHERE booking_id = ?")
            .bind(id)
            .execute(tx.conn())
            .await
            .map_err(other)?;
        tx.commit().await?;
        Ok(Released { released: true })
    }
}
