//! What a signed-in person does to an order, and the daily blanking of old
//! buyers' details, once the shop's settings give a period for it. Every write goes through the module's [`Db`], so it is
//! logged with the caller's cause; the trigger (`order::SETUP`) holds the
//! allowed moves under them too.

use crate::order::{Order, OrderState, PaymentState, Step, StepBack, moved, moving, timestamp};
use chrono::{DateTime, NaiveDate};
use karb_core::sdk::{
    ActorKind, Audit, Autonomy, Command, CommandError, Ctx, Db, FieldErrors, Tx, async_trait, json,
    sqlx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Orders blanked in one run; the rest wait for the next day.
const BATCH: i64 = 200;

fn refused(field: &str, code: &str, message: &str) -> CommandError {
    let mut errors = FieldErrors::default();
    errors.insert(format!("/{field}"), code.to_owned(), message.to_owned());
    CommandError::Invalid(errors)
}

fn other(e: impl std::error::Error + Send + Sync + 'static) -> CommandError {
    CommandError::Other(e.into())
}

/// Whether `day` is a real `YYYY-MM-DD` day, no earlier than the day before
/// `placed` and no later than the day after `now` (both RFC 3339, read in UTC).
fn day_fits(day: &str, now: &str, placed: &str) -> bool {
    let utc_day = |at: &str| DateTime::parse_from_rfc3339(at).map(|t| t.to_utc().date_naive());
    let (Ok(d), Ok(now), Ok(placed)) = (
        NaiveDate::parse_from_str(day, "%Y-%m-%d"),
        utc_day(now),
        utc_day(placed),
    ) else {
        return false;
    };
    // chrono also reads `2026-1-5`: only the day's own spelling counts.
    d.format("%Y-%m-%d").to_string() == day
        && now.succ_opt().is_some_and(|latest| d <= latest)
        && placed.pred_opt().is_some_and(|earliest| d >= earliest)
}

/// The order and its version, inside the write transaction.
async fn load(tx: &mut Tx, id: &str) -> Result<(Order, i64), CommandError> {
    let row: Option<(String, i64)> =
        sqlx::query_as("SELECT data, version FROM shop_shop_order WHERE id = ?")
            .bind(id)
            .fetch_optional(tx.conn())
            .await
            .map_err(other)?;
    let (data, version) = row.ok_or(CommandError::EntityNotFound)?;
    Ok((serde_json::from_str(&data).map_err(other)?, version))
}

/// Where an order now stands.
#[derive(Debug, Serialize)]
pub struct Standing {
    pub state: OrderState,
    pub payment_state: PaymentState,
}

/// What the screen showed when a person chose an action: it is done only
/// while the order still stands there. The version alone does not say so, for
/// a buyer's claim moves the payment without raising it.
fn still(order: &Order, state: OrderState, payment: PaymentState) -> Result<(), CommandError> {
    if order.state == state && order.payment_state == payment {
        return Ok(());
    }
    Err(refused(
        "seen_state",
        "stale",
        "the order has changed since it was shown; nothing was done",
    ))
}

/// Loads the order, lets `change` move it and saves it, unless it has moved
/// from `seen`.
async fn change(
    db: &Db,
    ctx: &Ctx,
    command: &str,
    id: &str,
    seen: (OrderState, PaymentState),
    change: impl FnOnce(&mut Order) -> Result<(), CommandError>,
) -> Result<Standing, CommandError> {
    let mut tx = db.write(command).await?;
    let (mut order, version) = load(&mut tx, id).await?;
    still(&order, seen.0, seen.1)?;
    change(&mut order)?;
    // The version this write makes, for a step back to be found by.
    if let Some(back) = order.backs.last_mut()
        && back.version == 0
    {
        back.version = version + 1;
    }
    let standing = Standing {
        state: order.state,
        payment_state: order.payment_state,
    };
    let data = serde_json::to_value(&order).map_err(other)?;
    moving(tx.conn(), id).await.map_err(other)?;
    tx.update(ctx, "shop_order", id, data, version).await?;
    moved(tx.conn(), id).await.map_err(other)?;
    tx.commit().await?;
    Ok(standing)
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OrderInput {
    /// The order's id.
    pub id: String,
    /// The order's `state` as the caller last saw it.
    pub seen_state: OrderState,
    /// Its `payment_state` as the caller last saw it.
    pub seen_payment: PaymentState,
}

pub struct ConfirmPayment {
    pub db: Db,
}

#[async_trait]
impl Command for ConfirmPayment {
    const NAME: &'static str = "shop_order.confirm_payment";
    const DESCRIPTION: &'static str = "Record that an order's money was received.";
    const PERMISSION: &'static str = "shop_order:write";
    /// People only: an assistant may not place an order or claim a payment,
    /// so it does not propose what follows from one either.
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = OrderInput;
    type Output = Standing;

    async fn execute(&self, ctx: &Ctx, input: OrderInput) -> Result<Standing, CommandError> {
        let seen = (input.seen_state, input.seen_payment);
        change(&self.db, ctx, Self::NAME, &input.id, seen, |order| {
            let open = matches!(
                order.payment_state,
                PaymentState::Unpaid | PaymentState::Claimed
            );
            if !open || order.state == OrderState::Cancelled {
                return Err(refused("id", "move", "this order takes no payment now"));
            }
            order.payment_state = PaymentState::Paid;
            Ok(())
        })
        .await
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetStateInput {
    pub id: String,
    /// `confirmed`, `packed`, `sent` or `delivered`; cancelling is
    /// `shop_order.cancel`.
    pub state: OrderState,
    /// The postal tracking number, with `sent` only; may be left out.
    #[serde(default)]
    #[schemars(length(max = 40))]
    pub tracking_code: Option<String>,
    pub seen_state: OrderState,
    pub seen_payment: PaymentState,
}

/// The forward moves: each step in turn; a packed order may be handed over
/// without being sent (pick up).
fn may_move(from: OrderState, to: OrderState) -> bool {
    use OrderState::{Confirmed, Delivered, New, Packed, Sent};
    matches!(
        (from, to),
        (New, Confirmed) | (Confirmed, Packed) | (Packed, Sent | Delivered) | (Sent, Delivered)
    )
}

pub struct SetState {
    pub db: Db,
}

#[async_trait]
impl Command for SetState {
    const NAME: &'static str = "shop_order.set_state";
    const DESCRIPTION: &'static str =
        "Move an order one step: confirmed, packed, sent or delivered.";
    const PERMISSION: &'static str = "shop_order:write";
    /// People only: an assistant may not place an order or claim a payment,
    /// so it does not propose what follows from one either.
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SetStateInput;
    type Output = Standing;

    async fn execute(&self, ctx: &Ctx, input: SetStateInput) -> Result<Standing, CommandError> {
        let tracking = input.tracking_code.unwrap_or_default().trim().to_owned();
        if tracking.chars().count() > 40 {
            return Err(refused(
                "tracking_code",
                "maxLength",
                "at most 40 characters",
            ));
        }
        if !tracking.is_empty() && input.state != OrderState::Sent {
            return Err(refused(
                "tracking_code",
                "move",
                "only for an order being sent",
            ));
        }
        let seen = (input.seen_state, input.seen_payment);
        change(&self.db, ctx, Self::NAME, &input.id, seen, |order| {
            if !may_move(order.state, input.state) {
                return Err(refused("state", "move", "not an allowed move"));
            }
            order.state = input.state;
            order.was_sent |= input.state == OrderState::Sent;
            if input.state == OrderState::Sent {
                order.tracking_code = tracking;
            }
            Ok(())
        })
        .await
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CancelInput {
    pub id: String,
    /// Why; kept on the order, not logged.
    #[schemars(length(min = 1, max = 200))]
    pub reason: String,
    pub seen_state: OrderState,
    pub seen_payment: PaymentState,
}

pub struct Cancel {
    pub db: Db,
}

#[async_trait]
impl Command for Cancel {
    const NAME: &'static str = "shop_order.cancel";
    const DESCRIPTION: &'static str = "Cancel an order that is not yet delivered, with a reason.";
    const PERMISSION: &'static str = "shop_order:write";
    /// People only: an assistant may not place an order or claim a payment,
    /// so it does not propose what follows from one either.
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = CancelInput;
    type Output = Standing;

    async fn execute(&self, ctx: &Ctx, input: CancelInput) -> Result<Standing, CommandError> {
        let reason = input.reason.trim().to_owned();
        if reason.is_empty() || reason.chars().count() > 200 {
            return Err(refused("reason", "required", "give a reason"));
        }
        let seen = (input.seen_state, input.seen_payment);
        change(&self.db, ctx, Self::NAME, &input.id, seen, |order| {
            if matches!(order.state, OrderState::Delivered | OrderState::Cancelled) {
                return Err(refused(
                    "id",
                    "move",
                    "this order can no longer be cancelled",
                ));
            }
            order.state = OrderState::Cancelled;
            order.cancel_reason = reason;
            Ok(())
        })
        .await
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StepBackInput {
    pub id: String,
    /// `state`: the order goes back one step. `payment`: the confirmation
    /// that the money arrived is taken back.
    pub step: Step,
    /// Why; shown in the order's history, not logged.
    #[schemars(length(min = 1, max = 200))]
    pub reason: String,
    pub seen_state: OrderState,
    pub seen_payment: PaymentState,
}

/// Takes back one step a person tapped by mistake. A cancelled order stays
/// cancelled and a returned payment stays returned; no money is recorded as
/// returned here.
pub struct GoBack {
    pub db: Db,
}

#[async_trait]
impl Command for GoBack {
    const NAME: &'static str = "shop_order.step_back";
    const DESCRIPTION: &'static str =
        "Take an order back one step, or take back that its money arrived, with a reason.";
    const PERMISSION: &'static str = "shop_order:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = StepBackInput;
    type Output = Standing;

    async fn execute(&self, ctx: &Ctx, input: StepBackInput) -> Result<Standing, CommandError> {
        let reason = input.reason.trim().to_owned();
        if reason.is_empty() || reason.chars().count() > 200 {
            return Err(refused("reason", "required", "give a reason"));
        }
        // What an unconfirmed payment goes back to: claimed, if the buyer said so.
        let claimed: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM shop_shop_payment_claim
             WHERE json_extract(data, '$.order') = ?)",
        )
        .bind(&input.id)
        .fetch_one(self.db.read().await?.conn())
        .await
        .map_err(other)?;
        let seen = (input.seen_state, input.seen_payment);
        change(&self.db, ctx, Self::NAME, &input.id, seen, |order| {
            use OrderState::{Confirmed, Delivered, New, Packed, Sent};
            let no = || refused("id", "move", "there is no step to take back");
            // Its history is closed: a reason here would never be blanked.
            if order.blanked_at.is_some() {
                return Err(no());
            }
            match input.step {
                Step::Payment if order.payment_state == PaymentState::Paid => {
                    order.payment_state = if claimed {
                        PaymentState::Claimed
                    } else {
                        PaymentState::Unpaid
                    };
                }
                Step::Payment => return Err(no()),
                Step::State => {
                    order.state = match order.state {
                        Confirmed => New,
                        Packed => Confirmed,
                        // The parcel did not leave after all.
                        Sent => {
                            order.tracking_code.clear();
                            Packed
                        }
                        Delivered if order.was_sent => Sent,
                        Delivered => Packed,
                        New | OrderState::Cancelled => return Err(no()),
                    };
                    order.was_sent &= order.state == Sent;
                }
            }
            order.backs.push(StepBack {
                version: 0,
                step: input.step,
                reason,
            });
            Ok(())
        })
        .await
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MoneyOutcome {
    /// The money was given back to the buyer.
    Returned,
    /// The buyer said they paid and nothing came.
    NothingArrived,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CloseMoneyInput {
    pub id: String,
    pub outcome: MoneyOutcome,
    /// The day the money was given back (`YYYY-MM-DD`), for `returned`.
    #[serde(default)]
    pub day: Option<String>,
    pub seen_state: OrderState,
    pub seen_payment: PaymentState,
}

/// Ends the money of a cancelled order, by a person who looked at the account.
pub struct CloseMoney {
    pub db: Db,
}

#[async_trait]
impl Command for CloseMoney {
    const NAME: &'static str = "shop_order.close_money";
    const DESCRIPTION: &'static str =
        "On a cancelled order, record the money as returned, or as never arrived.";
    const PERMISSION: &'static str = "shop_order:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = CloseMoneyInput;
    type Output = Standing;

    async fn execute(&self, ctx: &Ctx, input: CloseMoneyInput) -> Result<Standing, CommandError> {
        let day = input.day.unwrap_or_default();
        let now = timestamp(ctx);
        let mut tx = self.db.write(Self::NAME).await?;
        let (mut order, version) = load(&mut tx, &input.id).await?;
        still(&order, input.seen_state, input.seen_payment)?;
        let owed = order.state == OrderState::Cancelled
            && match input.outcome {
                MoneyOutcome::Returned => matches!(
                    order.payment_state,
                    PaymentState::Claimed | PaymentState::Paid
                ),
                MoneyOutcome::NothingArrived => order.payment_state == PaymentState::Claimed,
            };
        if !owed {
            return Err(refused("id", "move", "no money is open on this order"));
        }
        if input.outcome == MoneyOutcome::Returned {
            // A real day, from the order's to today (a day's room for the clock's zone).
            let placed = order.placed_at.as_deref().unwrap_or(&now);
            if !day_fits(&day, &now, placed) {
                return Err(refused("day", "day", "choose the day it was returned"));
            }
            order.payment_state = PaymentState::Refunded;
            order.returned_on = day;
        } else {
            order.payment_state = PaymentState::Unpaid;
        }
        let standing = Standing {
            state: order.state,
            payment_state: order.payment_state,
        };
        let data = serde_json::to_value(&order).map_err(other)?;
        moving(tx.conn(), &input.id).await.map_err(other)?;
        tx.update(ctx, "shop_order", &input.id, data, version)
            .await?;
        moved(tx.conn(), &input.id).await.map_err(other)?;
        tx.commit().await?;
        Ok(standing)
    }
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RetentionInput {
    /// Blank orders older than this many days, for this run only; without it
    /// the period in the shop's settings, and with neither, nothing.
    #[serde(default)]
    #[schemars(range(min = 30, max = 3650))]
    pub older_than_days: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct RetentionOutput {
    pub blanked: u64,
}

/// The daily job: a finished order (delivered or cancelled) placed more than
/// the shop's `blank_after_days` ago loses what says who bought, and its
/// claims their digits. Number, lines and totals stay. An open order is left
/// alone, whatever its age, as is a cancelled one whose money is not yet
/// returned or found never to have arrived; with no period set so is every
/// order.
pub struct Retention {
    pub db: Db,
}

#[async_trait]
impl Command for Retention {
    const NAME: &'static str = "shop_order.retention";
    const DESCRIPTION: &'static str =
        "Blank buyers' details on finished orders older than the retention period.";
    const PERMISSION: &'static str = "shop_order:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = RetentionInput;
    type Output = RetentionOutput;

    async fn execute(
        &self,
        ctx: &Ctx,
        input: RetentionInput,
    ) -> Result<RetentionOutput, CommandError> {
        if input
            .older_than_days
            .is_some_and(|d| !(30..=3650).contains(&d))
        {
            return Err(refused("older_than_days", "range", "30 to 3650 days"));
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let set: Option<u32> = sqlx::query_scalar(
            "SELECT json_extract(data, '$.blank_after_days') FROM shop_shop_settings
             WHERE json_extract(data, '$.key') = 'site'",
        )
        .fetch_optional(tx.conn())
        .await
        .map_err(other)?
        .flatten();
        let Some(days) = input.older_than_days.or(set) else {
            return Ok(RetentionOutput { blanked: 0 });
        };
        let cutoff = format!("-{days} days");
        let due: Vec<String> = sqlx::query_scalar(
            "SELECT id FROM shop_shop_order
             WHERE json_extract(data, '$.blanked_at') IS NULL
               AND json_extract(data, '$.state') IN ('delivered', 'cancelled')
               -- Money still open on a cancelled order: whoever returns it
               -- needs the buyer.
               AND NOT (json_extract(data, '$.state') = 'cancelled'
                        AND json_extract(data, '$.payment_state') IN ('claimed', 'paid'))
               AND created_at < strftime('%Y-%m-%dT%H:%M:%fZ', ?, ?)
             ORDER BY created_at LIMIT ?",
        )
        .bind(timestamp(ctx))
        .bind(cutoff)
        .bind(BATCH)
        .fetch_all(tx.conn())
        .await
        .map_err(other)?;
        for id in &due {
            let claims: Vec<(String, String, i64)> = sqlx::query_as(
                "SELECT id, data, version FROM shop_shop_payment_claim
                 WHERE json_extract(data, '$.order') = ?",
            )
            .bind(id)
            .fetch_all(tx.conn())
            .await
            .map_err(other)?;
            let (mut order, version) = load(&mut tx, id).await?;
            for (claim_id, data, claim_version) in claims {
                let mut claim: serde_json::Value = serde_json::from_str(&data).map_err(other)?;
                claim["digits"] = json!("");
                claim["title"] = json!(order.title);
                tx.update(ctx, "shop_payment_claim", &claim_id, claim, claim_version)
                    .await?;
            }
            order.name.clear();
            order.mobile = None;
            order.province.clear();
            order.city.clear();
            order.address.clear();
            order.postal_code.clear();
            order.tracking_code.clear();
            order.note.clear();
            order.cancel_reason.clear();
            order.backs.iter_mut().for_each(|b| b.reason.clear());
            order.blanked_at = Some(timestamp(ctx));
            let data = serde_json::to_value(&order).map_err(other)?;
            moving(tx.conn(), id).await.map_err(other)?;
            tx.update(ctx, "shop_order", id, data, version).await?;
            moved(tx.conn(), id).await.map_err(other)?;
        }
        tx.commit().await?;
        Ok(RetentionOutput {
            blanked: due.len() as u64,
        })
    }
}

/// What the subscription on a new claim hands its command.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)] // a subscription sends all four; only the claim's id is read
pub struct NoteClaimInput {
    pub entity_type: String,
    /// The claim.
    pub entity_id: String,
    pub event: String,
    pub at: String,
}

#[derive(Debug, Serialize)]
pub struct Noted {
    pub noted: bool,
}

/// Writes a buyer's payment claim into the order's own history. The claim's
/// hook moved the order in the claim's transaction but can log nothing; this
/// event follows it, caused by the claim's `created` event, which holds who
/// sent it.
pub struct NoteClaim {
    pub db: Db,
}

#[async_trait]
impl Command for NoteClaim {
    const NAME: &'static str = "shop_order.note_claim";
    const DESCRIPTION: &'static str =
        "System only: writes a buyer's payment claim into the history of its order.";
    const PERMISSION: &'static str = "shop_order:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = NoteClaimInput;
    type Output = Noted;

    async fn execute(&self, ctx: &Ctx, input: NoteClaimInput) -> Result<Noted, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let order: Option<String> = sqlx::query_scalar(
            "SELECT json_extract(data, '$.order') FROM shop_shop_payment_claim WHERE id = ?",
        )
        .bind(&input.entity_id)
        .fetch_optional(tx.conn())
        .await
        .map_err(other)?
        .flatten();
        let Some(order) = order else {
            return Ok(Noted { noted: false });
        };
        // The job may run twice: one line a claim, told by the claim's id.
        let first = sqlx::query("INSERT OR IGNORE INTO shop_claim_noted (claim) VALUES (?)")
            .bind(&input.entity_id)
            .execute(tx.conn())
            .await
            .map_err(other)?
            .rows_affected()
            == 1;
        if !first {
            return Ok(Noted { noted: false });
        }
        tx.audit(
            ctx,
            Audit {
                entity_type: "shop_order",
                entity_id: &order,
                event: "shop_order.payment_claimed",
                changed: &["payment_state"],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(Noted { noted: true })
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WaitingInput {}

/// Counts only: nothing here names an order, an amount or a buyer.
#[derive(Debug, Serialize)]
pub struct WaitingCounts {
    /// Orders nobody has confirmed yet.
    pub new: i64,
    /// Orders whose money waits for a person: a buyer says they paid and
    /// nobody has checked (cancelled or not), or a cancelled order's money
    /// has arrived and is still to be returned.
    pub payment_claimed: i64,
    /// Whole hours since the oldest of either was placed; 0 when none waits.
    pub oldest_hours: i64,
}

pub struct Waiting {
    pub db: Db,
}

#[async_trait]
impl Command for Waiting {
    const NAME: &'static str = "shop_order.waiting";
    const DESCRIPTION: &'static str = "Count the orders waiting for the shop: `new`, `payment_claimed` \
         and `oldest_hours`. Numbers only; no order and no buyer is named.";
    const PERMISSION: &'static str = "shop_order:count";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    fn reads(&self) -> bool {
        true
    }
    type Input = WaitingInput;
    type Output = WaitingCounts;

    async fn execute(
        &self,
        ctx: &Ctx,
        _input: WaitingInput,
    ) -> Result<WaitingCounts, CommandError> {
        if ctx.actor.kind == ActorKind::Visitor {
            return Err(CommandError::Forbidden {
                reason: "not for visitors".into(),
            });
        }
        // A snapshot only: the menu asks often, so it takes no write lock and
        // logs nothing.
        let mut read = self.db.read().await?;
        let (new, payment_claimed, oldest_hours): (i64, i64, i64) = sqlx::query_as(
            "SELECT
               COUNT(*) FILTER (WHERE json_extract(data, '$.state') = 'new'),
               COUNT(*) FILTER (WHERE json_extract(data, '$.payment_state') = 'claimed'
                   OR (json_extract(data, '$.state') = 'cancelled'
                       AND json_extract(data, '$.payment_state') = 'paid')),
               COALESCE(MAX(0, CAST((julianday(?) - julianday(MIN(created_at))) * 24 AS INTEGER)), 0)
             FROM shop_shop_order
             WHERE json_extract(data, '$.state') = 'new'
               OR json_extract(data, '$.payment_state') = 'claimed'
               OR (json_extract(data, '$.state') = 'cancelled'
                   AND json_extract(data, '$.payment_state') = 'paid')",
        )
        .bind(timestamp(ctx))
        .fetch_one(read.conn())
        .await
        .map_err(other)?;
        Ok(WaitingCounts {
            new,
            payment_claimed,
            oldest_hours,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::day_fits;

    #[test]
    fn a_return_day_runs_from_the_day_before_the_order_to_the_day_after_now() {
        let now = "2026-03-01T23:59:59.999Z";
        let placed = "2026-02-10T00:00:00.000Z";
        for day in ["2026-02-09", "2026-02-10", "2026-03-01", "2026-03-02"] {
            assert!(day_fits(day, now, placed), "{day}");
        }
        for day in [
            "2026-02-08",
            "2026-03-03",
            // Not a day, or not in the one spelling.
            "2026-02-30",
            "2026-2-10",
            "2026-02-10 ",
            "2026-02-10T00:00:00Z",
            "",
            "yesterday",
        ] {
            assert!(!day_fits(day, now, placed), "{day}");
        }
        assert!(!day_fits("2026-02-10", now, ""));
        assert!(!day_fits("2026-02-10", "", placed));
    }
}
