//! Approving a waiting booking and telling the patient, in one step. The
//! approval message stands for the day-before reminder, so the patient never
//! gets two messages the evening before. The SMS goes through the CRM's one
//! outreach door: do-not-contact, quiet hours and the opt-out line apply.

use crate::confirm::hook_error;
use crate::hold::root;
use crate::messages;
use crate::occupancy::db_time;
use crate::own::booking;
use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Ctx, Db, Read, Records, Value, async_trait, json,
};
use karb_module_crm::direct;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::de::DeserializeOwned;

/// The message a patient gets when their booking is approved.
pub async fn approval_text(read: &mut Read, booking: &Value) -> Result<String, CommandError> {
    let here = messages::here(read.conn()).await;
    let f = messages::facts(&mut read.records(), &here, booking).await?;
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
    records: &mut Records<'_>,
    here: &messages::Here,
    ctx: &Ctx,
    input: &ApproveInput,
) -> Result<(Value, i64, String), CommandError> {
    let found = booking(records, &input.booking).await?;
    let (data, version) = found.ok_or_else(stale)?;
    let now = db_time(ctx.clock.now());
    if data["status"] != "pending_approval"
        || data["start_at"].as_str().is_none_or(|t| t <= now.as_str())
    {
        return Err(stale());
    }
    let f = messages::facts(records, here, &data).await?;
    if messages::booked_body(&f, None) != input.body {
        return Err(stale());
    }
    let mobile = data["mobile"].as_str().unwrap_or_default().to_owned();
    Ok((data, version, mobile))
}

/// What a CRM step answered.
fn answered<T: DeserializeOwned>(ran: Option<Value>) -> Result<T, CommandError> {
    let ran = ran.unwrap_or_default();
    serde_json::from_value(ran).map_err(|e| CommandError::Other(e.into()))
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
        let here = messages::here(tx.conn()).await;
        let (mut data, version, mobile) = waiting(&mut tx.records(), &here, ctx, &input).await?;
        let message = json!({"source": "appointments", "channel": "sms",
            "to": &mobile, "body": &input.body});
        let ran = tx.run(ctx, "crm.message.send", message).await?;
        let sent: Result<String, String> = answered(ran)?;
        let queued = match sent {
            Ok(id) => id,
            Err(code) => {
                return Err(root(
                    &code,
                    "the outreach rules do not allow this message now",
                ));
            }
        };
        data["status"] = Value::from("booked");
        // Only the evening before does it stand for the reminder; approved
        // earlier, the booking still gets its own.
        if crate::due::is_eve(&mut tx, &data, ctx.clock.now()).await {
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
        let here = messages::here(read.conn()).await;
        let (data, _, mobile) = waiting(&mut read.records(), &here, ctx, &input).await?;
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
