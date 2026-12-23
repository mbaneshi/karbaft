//! Payment for a module's own record (spec 2026-12-23-payment-for-a-record).
//!
//! A module declares a [`Payable`] record type and opens a payment with
//! [`crate::module_db::Tx::commit_for_payment`]. Such an intent has purpose
//! `purchase` plus `record_type` and `record_id`.
//!
//! - One open attempt per record; asking again returns it.
//! - Money the gateway has captured is marked `verified`, whatever the record
//!   says. Where the record does not take it (the amount or reference differs,
//!   the hook refuses, the module is off, the record is gone), the payment is
//!   held for the owner with the reason (`payment_intent.held`).
//! - An attempt nobody paid expires after 15 minutes and stays settleable for
//!   a day, by callback and by the reconcile pass.
//! - Money the gateway has sent back never marks a record paid.
//! - Asking and recording are the kernel's: they run with the module switched
//!   off, and `payment.held` lists what the owner has to look at.
//! - An open attempt of a gateway the site no longer uses is listed too, and a
//!   person may close it (`payment.close_attempt`). A site has one gateway.

use super::*;
use crate::auth::ActorKind;
use crate::capability::{Inquiry, Verified};
use crate::module_db::{Db, Tx};
use sqlx::SqliteConnection;
use std::future::Future;
use std::pin::Pin;

/// How long an unpaid attempt stays open.
const OPEN_MINUTES: i64 = 15;
/// Zibal's inquiry statuses for refunded, being refunded and reversed.
const SENT_BACK: [i64; 3] = [15, 16, 18];
/// The gateway's own internal error: ask again later.
const GATEWAY_ERROR: i64 = -2;

/// What the owner reads beside an attempt of a gateway no longer in use:
/// "first check the old gateway's own panel".
const CHECK_OLD_GATEWAY: &str =
    "اول پنل درگاه قبلی را بررسی کنید: این پرداخت دیگر از آن درگاه پیگیری نمی‌شود.";

/// The latest event of the intent in the outer query.
const LAST_EVENT: &str = "(SELECT e.event FROM event_log e
    WHERE e.entity_type = 'payment_intent' AND e.entity_id = payment_intent.id
    ORDER BY e.seq DESC LIMIT 1)";

/// What a [`PaidHook`] is told: a verified payment of `amount_rial` for
/// `record_id`. The hook compares the amount with the record's own.
#[derive(Debug, Clone, Copy)]
pub struct Paid<'a> {
    pub payment_id: &'a str,
    pub record_id: &'a str,
    pub amount_rial: i64,
    /// The gateway's reference number.
    pub ref_number: &'a str,
}

pub type PaidFuture<'a> = Pin<Box<dyn Future<Output = Result<(), CommandError>> + Send + 'a>>;

/// Marks the record paid, inside the verifying transaction. It reads the
/// record again and uses only `tx`: no command, no network. To refuse the
/// payment, return `CommandError::Invalid` with a code (e.g. `cancelled`):
/// its writes are rolled back and the owner sees the code.
pub type PaidHook = for<'a> fn(&'a mut Tx, &'a Ctx, Paid<'a>) -> PaidFuture<'a>;

/// A record type of a module that can be paid for.
#[derive(Debug, Clone, Copy)]
pub struct Payable {
    /// One of the module's own entity types.
    pub type_: &'static str,
    pub paid: PaidHook,
    /// The page the payer returns to, for a record id.
    pub return_path: fn(&str) -> String,
}

/// A [`Payable`] with what the kernel needs to call it.
pub(crate) struct Record {
    pub(crate) payable: Payable,
    pub(crate) table: String,
    pub(crate) db: Db,
    pub(crate) enabled: Box<dyn Fn() -> bool + Send + Sync>,
}

/// One payment attempt for a record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, sqlx::FromRow)]
pub struct RecordPayment {
    pub id: String,
    pub record_type: String,
    pub record_id: String,
    pub at: String,
    pub amount_rial: i64,
    /// `created`, `redirected`, `verified`, `failed` or `expired`.
    pub state: String,
    pub verified_at: Option<String>,
    pub ref_number: Option<String>,
    /// Why the record was not marked paid: `amount_mismatch`,
    /// `reference_mismatch`, `module_off`, `record_gone`, the hook's refusal
    /// code, `sent_back` (the gateway returned the money), or
    /// `gateway_changed` (open with a gateway the site no longer uses).
    pub note: Option<String>,
    /// For `gateway_changed`: what to do first.
    pub advice: Option<String>,
}

/// What the gateway says now about a recorded payment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GatewayAnswer {
    /// The gateway holds the money.
    Paid,
    /// Refunded, being refunded or reversed.
    SentBack,
    /// Neither.
    Unknown,
}

/// The errors of a hook that pass by themselves: the payment is tried again.
fn passing(e: &CommandError) -> bool {
    let CommandError::Other(e) = e else {
        return false;
    };
    e.chain()
        .filter_map(|c| c.downcast_ref::<sqlx::Error>())
        .any(|e| match e {
            sqlx::Error::Io(_) | sqlx::Error::PoolTimedOut | sqlx::Error::WorkerCrashed => true,
            // SQLite's primary result codes: busy, locked, no memory, I/O, full.
            sqlx::Error::Database(d) => d
                .code()
                .and_then(|c| c.parse::<i64>().ok())
                .is_some_and(|c| matches!(c & 0xff, 5 | 6 | 7 | 10 | 13)),
            _ => false,
        })
}

async fn log(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    id: &str,
    event: &str,
    after: serde_json::Value,
) -> Result<(), CommandError> {
    let new = NewEvent {
        entity_type: "payment_intent",
        entity_id: id,
        event,
        before: None,
        after: Some(after),
        changed: Some(vec!["state".into()]),
    };
    eventlog::append(tx, ctx, None, new).await?;
    Ok(())
}

async fn exists(tx: &mut SqliteConnection, table: &str, id: &str) -> Result<bool, sqlx::Error> {
    let sql = format!("SELECT COUNT(*) FROM {table} WHERE id = ?");
    let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_one(tx)
        .await?;
    Ok(n > 0)
}

impl Payments {
    pub(crate) fn set_records(&self, records: Vec<Record>) {
        // Set once, at boot.
        let _ = self.records.set(records);
    }

    fn record(&self, type_: &str) -> Option<&Record> {
        let all = self.records.get()?;
        all.iter().find(|r| r.payable.type_ == type_)
    }

    /// The page a payer of this record returns to.
    pub(super) fn return_to(&self, type_: &str, id: &str) -> Option<String> {
        self.record(type_).map(|r| (r.payable.return_path)(id))
    }

    /// Writes the attempt on the module's transaction, commits it, then asks
    /// the gateway. Returns where to send the payer.
    pub(crate) async fn commit_record(
        &self,
        mut tx: Tx,
        ctx: &Ctx,
        type_: &str,
        record_id: &str,
        amount_rial: i64,
    ) -> Result<String, CommandError> {
        // People only: an assistant never opens a payment.
        if ctx.actor.kind == ActorKind::Agent {
            return Err(CommandError::Forbidden {
                reason: "agents may not open a payment".into(),
            });
        }
        let provider = self.provider()?;
        let record = self
            .record(type_)
            .filter(|r| r.db.module() == tx.module())
            .ok_or_else(|| anyhow::anyhow!("{type_} is not a payable type of this module"))?;
        if !exists(tx.conn(), &record.table, record_id)
            .await
            .map_err(db)?
        {
            return Err(CommandError::EntityNotFound);
        }
        let open: Option<(String, Option<String>)> = sqlx::query_as(
            "SELECT provider, (SELECT json_extract(e.after, '$.redirect_url') FROM event_log e
                 WHERE e.entity_type = 'payment_intent' AND e.entity_id = payment_intent.id
                   AND e.event = 'payment_intent.redirected' LIMIT 1)
             FROM payment_intent
             WHERE record_type = ? AND record_id = ? AND state IN ('created', 'redirected')",
        )
        .bind(type_)
        .bind(record_id)
        .fetch_optional(tx.conn())
        .await
        .map_err(db)?;
        if let Some((opened_with, url)) = open {
            tx.commit().await?;
            // No page to give: the first request is still with the gateway, or
            // the attempt is of a gateway no longer in use (`payment.held`).
            return url
                .filter(|_| opened_with == provider.id())
                .ok_or(CommandError::PaymentUnavailable);
        }
        if amount_rial <= 0 {
            return Err(amount_error("minimum", "must be more than 0 rial".into()));
        }
        let id = ctx.ids.new_id();
        let reference = format!("record:{id}");
        sqlx::query(
            "INSERT INTO payment_intent
                 (id, at, amount_rial, ref, provider, state, purpose, record_type, record_id)
             VALUES (?, ?, ?, ?, ?, 'created', 'purchase', ?, ?)",
        )
        .bind(&id)
        .bind(to_db(ctx.clock.now()))
        .bind(amount_rial)
        .bind(&reference)
        .bind(provider.id())
        .bind(type_)
        .bind(record_id)
        .execute(tx.conn())
        .await
        .map_err(db)?;
        let after = json!({ "state": "created", "amount_rial": amount_rial,
                            "record_type": type_, "record_id": record_id });
        log(tx.conn(), ctx, &id, "payment_intent.created", after).await?;
        tx.logged();
        tx.commit().await?;

        let Ok(start) = provider
            .request(amount_rial, &self.callback_url, &reference)
            .await
        else {
            self.close(ctx, &id, "failed", "payment_intent.request_failed", None)
                .await?;
            return Err(CommandError::PaymentUnavailable);
        };
        let url = start.redirect_url.to_string();
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await.map_err(db)?;
        sqlx::query(
            "UPDATE payment_intent SET track_id = ?, state = 'redirected'
             WHERE id = ? AND state = 'created'",
        )
        .bind(&start.track_id)
        .bind(&id)
        .execute(&mut *tx)
        .await
        .map_err(db)?;
        let after = json!({ "state": "redirected", "redirect_url": url });
        log(&mut tx, ctx, &id, "payment_intent.redirected", after).await?;
        tx.commit().await.map_err(db)?;
        Ok(url)
    }

    /// One step for a record attempt, from the callback or the pass: asks the
    /// gateway, verifies what it has captured.
    pub(super) async fn settle_record(
        &self,
        ctx: &Ctx,
        intent: &Intent,
    ) -> Result<Settlement, CommandError> {
        let provider = self.provider()?;
        if intent.state == "verified" {
            let sql = format!("SELECT {LAST_EVENT} FROM payment_intent WHERE id = ?");
            let last: Option<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
                .bind(&intent.id)
                .fetch_one(&self.pool)
                .await
                .map_err(db)?;
            return Ok(match last.as_deref() {
                Some("payment_intent.held" | "payment_intent.sent_back") => Settlement::Held,
                _ => Settlement::AlreadySettled,
            });
        }
        let Some(track) = intent.track_id.as_deref() else {
            return Ok(Settlement::Pending);
        };
        let open = matches!(intent.state.as_str(), "created" | "redirected");
        let day_ago = to_db(ctx.clock.now() - chrono::Duration::hours(REOPEN_HOURS));
        if !open && intent.at < day_ago {
            return Ok(Settlement::AlreadySettled);
        }
        match provider.inquire(track).await {
            Ok(Inquiry::Paid(_) | Inquiry::Verified(_)) => match provider.verify(track).await {
                Ok(v) => self.apply(ctx, intent, v).await,
                Err(_) => Ok(Settlement::Pending),
            },
            Ok(Inquiry::Failed(GATEWAY_ERROR)) => Ok(Settlement::Pending),
            Ok(Inquiry::Failed(code)) => {
                let event = if SENT_BACK.contains(&code) {
                    "payment_intent.sent_back"
                } else {
                    NOT_PAID_FINAL
                };
                self.close_record(ctx, &intent.id, "failed", event, false)
                    .await?;
                Ok(Settlement::NotPaid)
            }
            Ok(Inquiry::Pending) | Err(PaymentError::UnknownTrack) => Ok(Settlement::NotPaid),
            Err(_) => Ok(Settlement::Pending),
        }
    }

    /// Records a captured payment, in one transaction: the intent is
    /// `verified`, and the record is marked paid by its hook (in a savepoint)
    /// or the payment is held with the reason.
    async fn apply(
        &self,
        ctx: &Ctx,
        intent: &Intent,
        v: Verified,
    ) -> Result<Settlement, CommandError> {
        let (Some(type_), Some(record_id)) = (&intent.record_type, &intent.record_id) else {
            return Ok(Settlement::Unknown);
        };
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await.map_err(db)?;
        let done = sqlx::query(
            "UPDATE payment_intent
             SET state = 'verified', verified_at = ?, ref_number = ?, card_mask = ?
             WHERE id = ? AND state != 'verified'",
        )
        .bind(to_db(ctx.clock.now()))
        .bind(&v.ref_number)
        .bind(&v.card_mask)
        .bind(&intent.id)
        .execute(&mut *tx)
        .await
        .map_err(db)?
        .rows_affected();
        if done == 0 {
            return Ok(Settlement::AlreadySettled);
        }
        let after = json!({ "state": "verified", "amount_rial": intent.amount_rial,
                            "purpose": "purchase" });
        log(&mut tx, ctx, &intent.id, "payment_intent.verified", after).await?;

        let record = self.record(type_);
        let gone = match record {
            Some(r) => !exists(&mut tx, &r.table, record_id).await.map_err(db)?,
            None => false,
        };
        if gone {
            // Nothing of an erased buyer's is stored again.
            sqlx::query("UPDATE payment_intent SET card_mask = NULL WHERE id = ?")
                .bind(&intent.id)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
        }
        let other_order = v.order_id.as_deref().is_some_and(|o| o != intent.reference);
        let mut emitted = None;
        let held: Option<String> = if v.amount_rial != intent.amount_rial {
            Some("amount_mismatch".into())
        } else if other_order {
            Some("reference_mismatch".into())
        } else if gone {
            Some("record_gone".into())
        } else if let Some(record) = record.filter(|r| (r.enabled)()) {
            sqlx::query("SAVEPOINT record_paid")
                .execute(&mut *tx)
                .await
                .map_err(db)?;
            let paid = Paid {
                payment_id: &intent.id,
                record_id,
                amount_rial: intent.amount_rial,
                ref_number: &v.ref_number,
            };
            let mut hook_tx = Tx::over(tx, record.db.clone(), "payment.paid");
            let result = (record.payable.paid)(&mut hook_tx, ctx, paid).await;
            let (back, changed) = hook_tx.into_parts();
            tx = back;
            let (end, held) = match result {
                Ok(()) => {
                    emitted = Some((record, changed));
                    ("RELEASE record_paid", None)
                }
                // Dropping `tx` rolls everything back: tried again later.
                Err(e) if passing(&e) => return Ok(Settlement::Pending),
                Err(e) => {
                    let code = match &e {
                        CommandError::Invalid(f) => f.codes.values().next().cloned(),
                        _ => None,
                    };
                    tracing::warn!(error = %e, intent = %intent.id, "payment held");
                    sqlx::query("ROLLBACK TO record_paid")
                        .execute(&mut *tx)
                        .await
                        .map_err(db)?;
                    let code = code.unwrap_or_else(|| e.code().to_owned());
                    ("RELEASE record_paid", Some(code))
                }
            };
            sqlx::query(end).execute(&mut *tx).await.map_err(db)?;
            held
        } else {
            Some("module_off".into())
        };
        if let Some(reason) = &held {
            let after = json!({ "state": "verified", "reason": reason,
                                "paid_rial": v.amount_rial });
            log(&mut tx, ctx, &intent.id, "payment_intent.held", after).await?;
        }
        tx.commit().await.map_err(db)?;
        if let Some((record, changed)) = emitted {
            record.db.changed(&changed);
        }
        Ok(match held {
            Some(_) => Settlement::Held,
            None => Settlement::Credited,
        })
    }

    /// Closes an attempt that is not verified (`open_only`: and still open).
    async fn close_record(
        &self,
        ctx: &Ctx,
        id: &str,
        state: &str,
        event: &str,
        open_only: bool,
    ) -> Result<bool, CommandError> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await.map_err(db)?;
        let done = sqlx::query(
            "UPDATE payment_intent SET state = ?1 WHERE id = ?2 AND state != 'verified'
               AND (?3 = 0 OR state IN ('created', 'redirected'))",
        )
        .bind(state)
        .bind(id)
        .bind(open_only)
        .execute(&mut *tx)
        .await
        .map_err(db)?
        .rows_affected();
        if done == 0 {
            return Ok(false);
        }
        log(&mut tx, ctx, id, event, json!({ "state": state })).await?;
        tx.commit().await.map_err(db)?;
        Ok(true)
    }

    /// The pass over record attempts: every open one, young ones too, and the
    /// closed ones still settleable. One that fails does not stop the others.
    pub(super) async fn reconcile_records(
        &self,
        ctx: &Ctx,
        r: &mut Reconciled,
    ) -> Result<(), CommandError> {
        let provider = self.provider()?;
        let now = ctx.clock.now();
        let stale = to_db(now - chrono::Duration::minutes(OPEN_MINUTES));
        let day_ago = to_db(now - chrono::Duration::hours(REOPEN_HOURS));
        // In random order, so no set of attempts keeps the others waiting.
        let intents: Vec<Intent> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT {INTENT_COLUMNS} FROM payment_intent
             WHERE record_type IS NOT NULL AND provider = ?1
               AND (state IN ('created', 'redirected')
                    OR (state IN ('expired', 'failed') AND track_id IS NOT NULL AND at >= ?2
                        AND {LAST_EVENT} NOT IN
                            ('{NOT_PAID_FINAL}', 'payment_intent.sent_back')))
             ORDER BY random() LIMIT 200"
        )))
        .bind(provider.id())
        .bind(&day_ago)
        .fetch_all(&self.pool)
        .await
        .map_err(db)?;
        for intent in intents {
            let expirable =
                matches!(intent.state.as_str(), "created" | "redirected") && intent.at < stale;
            let step = async {
                let s = self.settle_record(ctx, &intent).await?;
                let unpaid = s == Settlement::NotPaid || intent.track_id.is_none();
                let expired = expirable
                    && unpaid
                    && self
                        .close_record(ctx, &intent.id, "expired", "payment_intent.expired", true)
                        .await?;
                Ok::<_, CommandError>((s, expired))
            };
            match step.await {
                Ok((_, true)) => r.expired += 1,
                Ok((Settlement::Credited, _)) => r.credited += 1,
                Ok((Settlement::Held, _)) => r.held += 1,
                Ok((Settlement::Pending, _)) if intent.track_id.is_some() => r.retry += 1,
                Ok(_) => {}
                Err(e) => {
                    tracing::warn!(error = %e, intent = %intent.id, "payment left for the next pass");
                    r.retry += 1;
                }
            }
        }
        Ok(())
    }

    /// Attempts for records (of `type_`, of one `record_id`). Without a
    /// record id, only those the owner has to look at. Newest first.
    pub(crate) async fn record_payments(
        &self,
        type_: Option<&str>,
        record_id: Option<&str>,
    ) -> Result<Vec<RecordPayment>, CommandError> {
        let sql = "SELECT *, CASE WHEN note = 'gateway_changed' THEN ?4 END AS advice FROM (
             SELECT id, record_type, record_id, at, amount_rial, state, verified_at, ref_number,
                    CASE WHEN state IN ('created', 'redirected') AND provider != ?3
                         THEN 'gateway_changed'
                         ELSE (SELECT COALESCE(json_extract(e.after, '$.reason'), 'sent_back')
                               FROM event_log e
                               WHERE e.entity_type = 'payment_intent'
                                 AND e.entity_id = payment_intent.id
                                 AND e.event IN
                                     ('payment_intent.held', 'payment_intent.sent_back')
                               ORDER BY e.seq DESC LIMIT 1) END AS note
             FROM payment_intent
             WHERE record_type IS NOT NULL AND (?1 IS NULL OR record_type = ?1)
               AND (?2 IS NULL OR record_id = ?2))
           WHERE ?2 IS NOT NULL OR note IS NOT NULL
           ORDER BY at DESC, id DESC";
        sqlx::query_as(sql)
            .bind(type_)
            .bind(record_id)
            .bind(self.provider.as_ref().map_or("", |p| p.id()))
            .bind(CHECK_OLD_GATEWAY)
            .fetch_all(&self.pool)
            .await
            .map_err(db)
    }

    /// Closes an open attempt of a gateway the site no longer uses, which
    /// nothing can ask about; the record may then be paid again.
    async fn close_by_hand(
        &self,
        ctx: &Ctx,
        payment_id: &str,
        reason: &str,
    ) -> Result<(), CommandError> {
        let current = self.provider.as_ref().map_or("", |p| p.id());
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await.map_err(db)?;
        let done = sqlx::query(
            "UPDATE payment_intent SET state = 'failed'
             WHERE id = ? AND record_type IS NOT NULL AND provider != ?
               AND state IN ('created', 'redirected')",
        )
        .bind(payment_id)
        .bind(current)
        .execute(&mut *tx)
        .await
        .map_err(db)?
        .rows_affected();
        if done == 0 {
            return Err(CommandError::Invalid(FieldErrors::root(
                "not_closable",
                "only an open attempt of a gateway no longer in use is closed by hand".into(),
            )));
        }
        let event = NewEvent {
            entity_type: "payment_intent",
            entity_id: payment_id,
            event: "payment_intent.closed_by_hand",
            before: None,
            after: Some(json!({ "state": "failed", "reason": reason })),
            changed: Some(vec!["state".into()]),
        };
        eventlog::append(&mut tx, ctx, Some(CloseAttempt::NAME), event).await?;
        tx.commit().await.map_err(db)
    }

    /// Asks the gateway again about a recorded payment of a `type_` record.
    /// Money it has sent back is noted once (`payment_intent.sent_back`).
    pub(crate) async fn ask_again(
        &self,
        ctx: &Ctx,
        type_: &str,
        payment_id: &str,
    ) -> Result<GatewayAnswer, CommandError> {
        if !matches!(ctx.actor.kind, ActorKind::Human | ActorKind::System) {
            return Err(CommandError::Forbidden {
                reason: "only people ask the gateway about a payment".into(),
            });
        }
        let provider = self.provider()?;
        let sql = format!(
            "SELECT track_id, {LAST_EVENT} FROM payment_intent
             WHERE id = ? AND record_type = ? AND provider = ? AND state = 'verified'"
        );
        let row: Option<(String, Option<String>)> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(payment_id)
            .bind(type_)
            .bind(provider.id())
            .fetch_optional(&self.pool)
            .await
            .map_err(db)?;
        let (track, last) = row.ok_or(CommandError::EntityNotFound)?;
        Ok(match provider.inquire(&track).await {
            Ok(Inquiry::Paid(_) | Inquiry::Verified(_)) => GatewayAnswer::Paid,
            Ok(Inquiry::Failed(code)) if SENT_BACK.contains(&code) => {
                if last.as_deref() != Some("payment_intent.sent_back") {
                    let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await.map_err(db)?;
                    let after = json!({ "state": "verified" });
                    log(&mut tx, ctx, payment_id, "payment_intent.sent_back", after).await?;
                    tx.commit().await.map_err(db)?;
                }
                GatewayAnswer::SentBack
            }
            Ok(_) | Err(PaymentError::UnknownTrack) => GatewayAnswer::Unknown,
            Err(_) => return Err(CommandError::PaymentUnavailable),
        })
    }
}

/// `payment.held`: the site's record payments a person has to look at,
/// whatever module they belong to and whether it is on.
pub struct HeldPayments {
    payments: Payments,
}

impl HeldPayments {
    pub fn new(payments: Payments) -> HeldPayments {
        HeldPayments { payments }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HeldInput {}

#[async_trait]
impl Command for HeldPayments {
    const NAME: &'static str = "payment.held";
    const DESCRIPTION: &'static str = "List the online payments the owner has to check or return.";
    const PERMISSION: &'static str = "payment:read";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = HeldInput;
    type Output = Vec<RecordPayment>;

    async fn execute(
        &self,
        _ctx: &Ctx,
        _input: HeldInput,
    ) -> Result<Vec<RecordPayment>, CommandError> {
        self.payments.record_payments(None, None).await
    }
}

/// `payment.close_attempt`: a person closes an attempt of a gateway the site
/// no longer uses, with a reason, after checking that gateway's panel.
pub struct CloseAttempt {
    payments: Payments,
}

impl CloseAttempt {
    pub fn new(payments: Payments) -> CloseAttempt {
        CloseAttempt { payments }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CloseAttemptInput {
    pub payment_id: String,
    /// Why it is closed; kept in the event log.
    pub reason: String,
    /// The person has checked the old gateway's own panel and confirms.
    pub confirm: bool,
}

#[async_trait]
impl Command for CloseAttempt {
    const NAME: &'static str = "payment.close_attempt";
    const DESCRIPTION: &'static str = "Close a payment attempt of a gateway this site no longer \
        uses. Check the old gateway's own panel first.";
    const PERMISSION: &'static str = "payment:close";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = CloseAttemptInput;
    type Output = serde_json::Value;

    async fn execute(
        &self,
        ctx: &Ctx,
        input: CloseAttemptInput,
    ) -> Result<serde_json::Value, CommandError> {
        // A signed-in person only; an access key acts as an agent.
        if ctx.actor.kind != ActorKind::Human {
            return Err(CommandError::Forbidden {
                reason: "only a person closes a payment attempt".into(),
            });
        }
        let reason = input.reason.trim();
        if reason.is_empty() || reason.chars().count() > 300 {
            return Err(CommandError::Invalid(FieldErrors::root(
                "reason",
                "1 to 300 characters".into(),
            )));
        }
        if !input.confirm {
            return Err(CommandError::Invalid(FieldErrors::root(
                "confirm",
                "confirm after checking the old gateway's own panel".into(),
            )));
        }
        self.payments
            .close_by_hand(ctx, &input.payment_id, reason)
            .await?;
        Ok(json!({}))
    }
}
