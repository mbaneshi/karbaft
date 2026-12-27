//! The step of the goal "bookings kept": which bookings are at risk of being
//! forgotten, and the early reminder that may help one. The goals job calls
//! them through its catalogue (`karb_module_goals::catalogue`).
//!
//! The early reminder is the day-before reminder, sent sooner: the same text,
//! the same `reminded_at` mark, so the evening's own reminder sees it done and
//! sends nothing. Unlike the evening's, it goes through the outreach rules
//! (do not contact, opt-out line, quiet hours, the daily cap): it is a step
//! the business chose, not the booking's own confirmation.

use crate::due::load;
use crate::messages::{reminder_note, reminder_text};
use crate::occupancy::db_time;
use crate::schedule::REMINDED;
use crate::switches::Effective;
use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Ctx, Db, FieldErrors, Value, anyhow, async_trait,
    json, sqlx,
};
use karb_module_crm::direct;
use schemars::JsonSchema;
use serde::Deserialize;

/// The early reminder's right: the goals job holds it, nothing else needs it.
pub const PERM: &str = "booking:remind";

fn other(e: impl Into<anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

fn bad_time() -> CommandError {
    CommandError::Invalid(FieldErrors::root(
        "format",
        "a time is not in RFC 3339".to_owned(),
    ))
}

fn system_only(ctx: &Ctx, name: &str) -> Result<(), CommandError> {
    if ctx.actor.kind == ActorKind::System {
        return Ok(());
    }
    Err(CommandError::Forbidden {
        reason: format!("only the goals job may run {name}"),
    })
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AtRiskInput {
    /// The goal's period: bookings that start at or after this time (RFC 3339).
    pub from: String,
    /// ... and before this time.
    pub to: String,
    /// Not used by this step; a goal always sends one.
    #[serde(default)]
    #[allow(dead_code)]
    pub param: u32,
    /// Hours: bookings that start within this many hours from now.
    pub before: u32,
}

/// Bookings of the period that start within `before` hours, are booked or
/// confirmed, have a mobile and have not been reminded: `{acts: [{booking,
/// before}]}`. A booking made inside those hours is left out: it has just had
/// its confirmation, and a reminder is for somebody who may have forgotten.
/// Names no person; the id is the step's input.
pub struct KeptAtRisk {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for KeptAtRisk {
    const NAME: &'static str = "appointment.kept_at_risk";
    const DESCRIPTION: &'static str = "System only (for the goals job): the bookings of a span that start within `before` hours and have not been reminded yet, as the inputs of `appointment.remind_early`. Ids only.";
    const PERMISSION: &'static str = "booking:count";
    const AUTONOMY: Autonomy = Autonomy::Never;
    fn reads(&self) -> bool {
        true
    }
    type Input = AtRiskInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: AtRiskInput) -> Result<Value, CommandError> {
        system_only(ctx, Self::NAME)?;
        let from = chrono::DateTime::parse_from_rfc3339(&i.from).map_err(|_| bad_time())?;
        let to = chrono::DateTime::parse_from_rfc3339(&i.to).map_err(|_| bad_time())?;
        let now = ctx.clock.now();
        let until = now + chrono::Duration::hours(i64::from(i.before));
        let mut read = self.db.read().await?;
        let ids: Vec<String> = sqlx::query_scalar(
            "SELECT id FROM appointments_booking
             WHERE json_extract(data, '$.status') IN ('booked', 'confirmed')
               AND json_extract(data, '$.reminded_at') IS NULL
               AND COALESCE(json_extract(data, '$.mobile'), '') != ''
               AND julianday(json_extract(data, '$.start_at')) >= julianday(?1)
               AND julianday(json_extract(data, '$.start_at')) < julianday(?2)
               AND julianday(json_extract(data, '$.start_at')) > julianday(?3)
               AND julianday(json_extract(data, '$.start_at')) <= julianday(?4)
               AND julianday(created_at)
                   <= julianday(json_extract(data, '$.start_at')) - ?5 / 24.0
             ORDER BY json_extract(data, '$.start_at'), id",
        )
        .bind(from.to_rfc3339())
        .bind(to.to_rfc3339())
        .bind(now.to_rfc3339())
        .bind(until.to_rfc3339())
        .bind(f64::from(i.before))
        .fetch_all(read.conn())
        .await
        .map_err(other)?;
        let acts: Vec<Value> = ids
            .into_iter()
            .map(|id| json!({ "booking": id, "before": i.before }))
            .collect();
        Ok(json!({ "acts": acts }))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemindEarlyInput {
    pub booking: String,
    /// The goal's hours: a booking made within them before its start is
    /// left alone (checked again here, as in `appointment.kept_at_risk`).
    pub before: u32,
}

/// Sends one booking's reminder now, through the outreach rules, and marks it
/// reminded: `{asked: true}`. `{asked: false}` (with `held`, the rule's code,
/// when one held it back) when there is nothing to do: gone, not booked or
/// confirmed, already reminded, past, made within `before` hours of its
/// start, reminders off, or no text to send.
/// Safe to call twice: the second call finds the mark.
pub struct RemindEarly {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for RemindEarly {
    const NAME: &'static str = "appointment.remind_early";
    const DESCRIPTION: &'static str = "System only (the goals job's step): send one booking's day-before reminder now, through the outreach rules, once. Nothing when it is no longer booked or confirmed, already reminded, past, reminders are off, or a rule holds it back.";
    const PERMISSION: &'static str = PERM;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = RemindEarlyInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: RemindEarlyInput) -> Result<Value, CommandError> {
        system_only(ctx, Self::NAME)?;
        let id = i.booking.trim();
        let now = ctx.clock.now();
        let now_db = db_time(now);
        let mut tx = self.db.write(Self::NAME).await?;
        let skip = json!({ "asked": false });
        let Some((mut data, version)) = load(&mut tx, id).await? else {
            return Ok(skip);
        };
        let due = data["status"]
            .as_str()
            .is_some_and(|s| REMINDED.contains(&s))
            && data["reminded_at"].is_null()
            && data["start_at"]
                .as_str()
                .is_some_and(|t| t > now_db.as_str());
        let reminders_on =
            serde_json::from_value::<Effective>(data["switches"].clone()).is_ok_and(|e| e.reminder);
        if !due || !reminders_on {
            return Ok(skip);
        }
        let made_late: bool = sqlx::query_scalar(
            "SELECT julianday(created_at)
                    > julianday(json_extract(data, '$.start_at')) - ? / 24.0
             FROM appointments_booking WHERE id = ?",
        )
        .bind(f64::from(i.before))
        .bind(id)
        .fetch_one(tx.conn())
        .await
        .map_err(other)?;
        if made_late {
            return Ok(skip);
        }
        let Some((mobile, body)) = reminder_text(tx.conn(), &data).await? else {
            return Ok(skip);
        };
        let queued = match direct::send_sms(tx.conn(), ctx, "appointments", &mobile, &body).await? {
            Ok(outbox_id) => outbox_id,
            // Held back: not marked, so the evening's reminder stays as it was.
            Err(code) => return Ok(json!({ "asked": false, "held": code })),
        };
        data["reminder"] = reminder_note(Some(queued), false);
        data["reminded_at"] = Value::from(now_db.as_str());
        tx.update(ctx, "booking", id, data, version).await?;
        tx.commit().await?;
        Ok(json!({ "asked": true }))
    }
}
