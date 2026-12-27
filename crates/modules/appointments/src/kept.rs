//! A count a goal may read: of the bookings that start in a span, how many
//! were kept. Numbers only; no booking, person or time is named.

use karb_core::sdk::{
    ActorKind, Autonomy, Command, CommandError, Ctx, Db, FieldErrors, Value, async_trait, json,
    sqlx,
};
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KeptInput {
    /// Bookings that start at or after this time (RFC 3339).
    pub from: String,
    /// Bookings that start before this time (RFC 3339).
    pub to: String,
    /// Not used by this measure; a goal always sends one.
    #[serde(default)]
    #[allow(dead_code)]
    pub param: u32,
}

/// `hit` = attended, `miss` = no-show, `open` = still to come or not yet
/// marked. Cancelled, expired and held bookings count for neither side.
pub struct Kept {
    pub(crate) db: Db,
}

fn bad_time() -> CommandError {
    CommandError::Invalid(FieldErrors::root(
        "format",
        "a time is not in RFC 3339".to_owned(),
    ))
}

#[async_trait]
impl Command for Kept {
    const NAME: &'static str = "appointment.kept";
    const DESCRIPTION: &'static str = "System only (for the goals job), counts only: of the bookings that start in a span, how many were attended (`hit`), missed (`miss`), or are still to come or unmarked (`open`). Names no booking and no person.";
    const PERMISSION: &'static str = "booking:count";
    const AUTONOMY: Autonomy = Autonomy::Never;
    fn reads(&self) -> bool {
        true
    }
    type Input = KeptInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: KeptInput) -> Result<Value, CommandError> {
        if ctx.actor.kind == ActorKind::Visitor {
            return Err(CommandError::Forbidden {
                reason: "not for visitors".into(),
            });
        }
        let from = chrono::DateTime::parse_from_rfc3339(&input.from).map_err(|_| bad_time())?;
        let to = chrono::DateTime::parse_from_rfc3339(&input.to).map_err(|_| bad_time())?;
        let mut read = self.db.read().await?;
        let (hit, miss, open): (i64, i64, i64) = sqlx::query_as(
            "SELECT
               COUNT(*) FILTER (WHERE json_extract(data, '$.status') = 'attended'),
               COUNT(*) FILTER (WHERE json_extract(data, '$.status') = 'no_show'),
               COUNT(*) FILTER (WHERE json_extract(data, '$.status') IN
                   ('booked', 'confirmed', 'pending_approval', 'pending_payment'))
             FROM appointments_booking
             WHERE julianday(json_extract(data, '$.start_at')) >= julianday(?)
               AND julianday(json_extract(data, '$.start_at')) < julianday(?)",
        )
        .bind(from.to_rfc3339())
        .bind(to.to_rfc3339())
        .fetch_one(read.conn())
        .await
        .map_err(|e| CommandError::Other(e.into()))?;
        Ok(json!({ "hit": hit, "miss": miss, "open": open, "detail": {} }))
    }
}
