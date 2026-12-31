//! One reminder by SMS to a tenant who owes: a person sends it (or approves
//! what the assistant proposed), at most one a week, never at night.

use crate::ledger::{now, party};
use crate::{other, refused};
use karb_core::sdk::to_db;
use karb_core::sdk::{
    ActorKind, Audit, Autonomy, Column, Command, CommandError, Ctx, Db, SideTable, Value,
    async_trait, json, outbox, sqlx, toman_number, zone_in,
};
use schemars::JsonSchema;
use serde::Deserialize;

/// Days between two reminders to one tenant.
const EVERY_DAYS: i64 = 7;

/// Hours of the site's day a message may go out in.
const HOURS: std::ops::Range<u32> = 8..21;

/// One row a reminder sent; the week's limit is counted from it.
pub(crate) fn table() -> SideTable {
    // Never stricter than what fills it: a sign-in name may hold spaces.
    let sender = Column::Machine {
        max: 1000,
        made_by: "the staff list: the sign-in name of who sent it",
    };
    SideTable::new("charges_reminder")
        .counted("id")
        .required("tenant_id", Column::Id)
        .required("lease_id", Column::Id)
        .required("by_user", sender)
        .required("at", Column::Moment)
        .kept_for_ever("the record that a reminder was sent")
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemindInput {
    pub lease: String,
}

pub struct Remind {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Remind {
    const NAME: &'static str = "charges.reminder.send";
    const DESCRIPTION: &'static str =
        "Send one SMS to a tenant who owes: their building, unit, amount and how to pay.";
    const PERMISSION: &'static str = "charges_ledger:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = RemindInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: RemindInput) -> Result<Value, CommandError> {
        self.db.read().await?.site().await?.ensure_rial()?;
        use chrono::Timelike;
        if ctx.actor.kind == ActorKind::Visitor {
            return Err(CommandError::Forbidden {
                reason: "not for visitors".into(),
            });
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let hour = ctx
            .clock
            .now()
            .with_timezone(&zone_in(tx.conn()).await?)
            .hour();
        if !HOURS.contains(&hour) {
            return Err(refused("lease", "night", "not between 21:00 and 08:00"));
        }
        let p = party(tx.conn(), &input.lease).await?;
        let owed: i64 = sqlx::query_scalar(
            "SELECT coalesce(SUM(amount_rial), 0) FROM charges_line WHERE lease_id = ?",
        )
        .bind(&input.lease)
        .fetch_one(tx.conn())
        .await
        .map_err(other)?;
        if owed <= 0 {
            return Err(refused("lease", "nothing_owed", "nothing is owed"));
        }
        let since = to_db(ctx.clock.now() - chrono::Duration::days(EVERY_DAYS));
        let recent: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM charges_reminder WHERE tenant_id = ? AND at > ?",
        )
        .bind(&p.tenant)
        .bind(since)
        .fetch_one(tx.conn())
        .await
        .map_err(other)?;
        if recent > 0 {
            return Err(refused("lease", "too_soon", "one reminder a week"));
        }
        let found: Option<(Option<String>, String, String, String)> = sqlx::query_as(
            "SELECT json_extract(t.data, '$.phone'), json_extract(b.data, '$.title'),
                    json_extract(u.data, '$.label'), coalesce(json_extract(b.data, '$.note'), '')
             FROM charges_charges_tenant t, charges_charges_unit u
             JOIN charges_charges_building b ON b.id = json_extract(u.data, '$.building')
             WHERE t.id = ? AND u.id = ?",
        )
        .bind(&p.tenant)
        .bind(&p.unit)
        .fetch_optional(tx.conn())
        .await
        .map_err(other)?;
        let Some((phone, building, unit, note)) = found else {
            return Err(CommandError::EntityNotFound);
        };
        let Some(phone) = phone.filter(|p| !p.is_empty()) else {
            return Err(refused("lease", "no_phone", "the tenant has no number"));
        };
        let body = format!(
            "{building}، واحد {unit}: {} تومان پرداخت‌نشده مانده است.\n{note}",
            toman_number(owed)
        );
        outbox::enqueue(tx.conn(), ctx, "sms", &phone, body.trim_end()).await?;
        let row = [
            ("tenant_id", json!(p.tenant)),
            ("lease_id", json!(input.lease)),
            ("by_user", json!(ctx.actor.username)),
            ("at", json!(now(ctx))),
        ];
        tx.append(&table(), &row).await?;
        tx.audit(
            ctx,
            Audit {
                entity_type: "charges_lease",
                entity_id: &input.lease,
                event: "charges_lease.reminded",
                changed: &[],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(json!({ "queued": true }))
    }
}
