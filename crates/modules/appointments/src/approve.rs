//! Approving a waiting booking and telling the patient, in one step. The
//! approval message stands for the day-before reminder, so the patient never
//! gets two messages the evening before. The SMS goes through the CRM's one
//! outreach door: do-not-contact, quiet hours and the opt-out line apply.

use crate::confirm::hook_error;
use crate::hold::{other, root};
use crate::messages;
use crate::occupancy::db_time;
use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Ctx, Db, SqliteConnection, Value, async_trait,
    json, sqlx,
};
use karb_module_crm::direct;
use schemars::JsonSchema;
use serde::Deserialize;

/// The message a patient gets when their booking is approved.
pub async fn approval_text(
    conn: &mut SqliteConnection,
    booking: &Value,
) -> Result<String, CommandError> {
    let f = messages::facts(conn, booking).await?;
    Ok(messages::booked_body(&f, None))
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ApproveInput {
    /// The booking waiting for approval.
    pub booking: String,
    /// The message the person saw; refused when the booking has changed since.
    pub body: String,
}

pub struct ApproveAndTell {
    pub(crate) db: Db,
}

fn stale() -> CommandError {
    root("stale", "the booking no longer waits for this message")
}

/// The booking, its version and the patient's mobile, if it still waits for
/// approval, has not started and would still get the same words.
async fn waiting(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    input: &ApproveInput,
) -> Result<(Value, i64, String), CommandError> {
    let row: Option<(String, i64)> =
        sqlx::query_as("SELECT data, version FROM appointments_booking WHERE id = ?")
            .bind(&input.booking)
            .fetch_optional(&mut *conn)
            .await
            .map_err(other)?;
    let Some((text, version)) = row else {
        return Err(stale());
    };
    let data: Value = serde_json::from_str(&text).map_err(other)?;
    let now = db_time(ctx.clock.now());
    if data["status"] != "pending_approval"
        || data["start_at"].as_str().is_none_or(|t| t <= now.as_str())
        || approval_text(conn, &data).await? != input.body
    {
        return Err(stale());
    }
    let mobile = data["mobile"].as_str().unwrap_or_default().to_owned();
    Ok((data, version, mobile))
}

#[async_trait]
impl Command for ApproveAndTell {
    const NAME: &'static str = "appointment.approve_and_tell";
    const DESCRIPTION: &'static str = "Approve a booking that waits for approval and send the patient one SMS saying so; on the day before the visit it stands for the reminder. Refused when it no longer waits, has changed, or the outreach rules hold the message back.";
    const PERMISSION: &'static str = "booking:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = ApproveInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: ApproveInput) -> Result<Value, CommandError> {
        if ctx.actor.kind != ActorKind::Human {
            return Err(CommandError::Forbidden {
                reason: format!("only a person may run {}", Self::NAME),
            });
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let (mut data, version, mobile) = waiting(tx.conn(), ctx, &input).await?;
        let sent = direct::send_sms(tx.conn(), ctx, "appointments", &mobile, &input.body).await?;
        let queued = match sent {
            Ok(id) => id,
            Err(code) => {
                return Err(root(
                    code,
                    "the outreach rules do not allow this message now",
                ));
            }
        };
        data["status"] = Value::from("booked");
        // Only the evening before does it stand for the reminder; approved
        // earlier, the booking still gets its own.
        if crate::due::is_eve(tx.conn(), &data, ctx.clock.now()).await {
            data["reminded_at"] = Value::from(db_time(ctx.clock.now()));
            data["reminder"] = messages::reminder_note(Some(queued), true);
        }
        tx.update(ctx, "booking", &input.booking, data, version)
            .await
            .map_err(hook_error)?;
        tx.commit().await?;
        Ok(json!({"queued": true}))
    }

    async fn dry_run(&self, ctx: &Ctx, input: ApproveInput) -> Result<Option<Value>, CommandError> {
        let mut read = self.db.read().await?;
        let (data, _, mobile) = waiting(read.conn(), ctx, &input).await?;
        let mut preview = json!({
            "before": { "status": "pending_approval" },
            "after": { "status": "booked" },
            "sms": { "characters": input.body.chars().count() },
        });
        if ctx.actor.kind == ActorKind::Human {
            preview["sms"]["to"] = data["name"].clone();
        }
        match direct::check_sms(read.conn(), ctx.clock.now(), &mobile, &input.body).await? {
            Ok(text) => preview["sms"]["characters"] = json!(text.chars().count()),
            Err(code) => preview["held"] = json!(code),
        }
        Ok(Some(preview))
    }
}
