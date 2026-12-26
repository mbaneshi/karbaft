//! The money tables and the commands that add to them. Nothing here is ever
//! changed or removed: the database refuses it.

use crate::{MAX_RIAL, amount, month, month_name, other, past_day, person, refused};
use karb_core::sdk::{
    Audit, Autonomy, Command, CommandError, Ctx, Db, Value, anyhow, async_trait, jalali, json, sqlx,
};
use schemars::JsonSchema;
use serde::Deserialize;

/// What stands where a line's typed text was blanked.
pub(crate) const BLANKED: &str = "پاک‌شده";

pub(crate) const SETUP: &str = "
    CREATE TABLE IF NOT EXISTS charges_run (
        id INTEGER PRIMARY KEY,
        building_id TEXT NOT NULL,
        month TEXT NOT NULL,
        request_id TEXT NOT NULL UNIQUE,
        items TEXT NOT NULL,
        posted_by TEXT NOT NULL,
        posted_at TEXT NOT NULL,
        UNIQUE (building_id, month)
    );
    CREATE TABLE IF NOT EXISTS charges_line (
        id INTEGER PRIMARY KEY,
        kind TEXT NOT NULL CHECK (kind IN ('rent', 'charge', 'payment', 'reversal')),
        unit_id TEXT NOT NULL,
        building_id TEXT NOT NULL,
        lease_id TEXT NOT NULL,
        tenant_id TEXT NOT NULL,
        month TEXT NOT NULL,
        amount_rial INTEGER NOT NULL CHECK (amount_rial <> 0),
        title TEXT NOT NULL,
        reverses INTEGER,
        method TEXT NOT NULL DEFAULT '',
        paid_on TEXT NOT NULL DEFAULT '',
        tracking TEXT NOT NULL DEFAULT '',
        run_id INTEGER,
        request_id TEXT UNIQUE,
        by_user TEXT NOT NULL,
        at TEXT NOT NULL
    );
    CREATE UNIQUE INDEX IF NOT EXISTS charges_line_once_uq
        ON charges_line (reverses) WHERE reverses IS NOT NULL;
    CREATE INDEX IF NOT EXISTS charges_line_lease_ix ON charges_line (lease_id);
    CREATE TABLE IF NOT EXISTS charges_expense (
        id INTEGER PRIMARY KEY,
        building_id TEXT NOT NULL,
        month TEXT NOT NULL,
        category TEXT NOT NULL,
        title TEXT NOT NULL,
        amount_rial INTEGER NOT NULL CHECK (amount_rial <> 0),
        spent_on TEXT NOT NULL,
        reverses INTEGER,
        request_id TEXT UNIQUE,
        by_user TEXT NOT NULL,
        at TEXT NOT NULL
    );
    CREATE UNIQUE INDEX IF NOT EXISTS charges_expense_once_uq
        ON charges_expense (reverses) WHERE reverses IS NOT NULL;
    CREATE TRIGGER IF NOT EXISTS charges_line_no_update BEFORE UPDATE ON charges_line
    WHEN NOT (NEW.title IN (OLD.title, 'پاک‌شده') AND NEW.tracking IN (OLD.tracking, '')
        AND NEW.id IS OLD.id AND NEW.kind IS OLD.kind AND NEW.unit_id IS OLD.unit_id
        AND NEW.building_id IS OLD.building_id AND NEW.lease_id IS OLD.lease_id
        AND NEW.tenant_id IS OLD.tenant_id AND NEW.month IS OLD.month
        AND NEW.amount_rial IS OLD.amount_rial AND NEW.reverses IS OLD.reverses
        AND NEW.method IS OLD.method AND NEW.paid_on IS OLD.paid_on AND NEW.run_id IS OLD.run_id
        AND NEW.request_id IS OLD.request_id AND NEW.by_user IS OLD.by_user AND NEW.at IS OLD.at)
    BEGIN SELECT RAISE(ABORT, 'charges_line.append_only'); END;
    CREATE TRIGGER IF NOT EXISTS charges_line_no_delete BEFORE DELETE ON charges_line
    BEGIN SELECT RAISE(ABORT, 'charges_line.append_only'); END;
    CREATE TRIGGER IF NOT EXISTS charges_line_shape BEFORE INSERT ON charges_line
    WHEN (NEW.kind IN ('rent', 'charge') AND (NEW.amount_rial < 0 OR NEW.reverses IS NOT NULL))
      OR (NEW.kind = 'payment' AND (NEW.amount_rial > 0 OR NEW.reverses IS NOT NULL))
      OR (NEW.kind = 'reversal' AND NOT EXISTS (
            SELECT 1 FROM charges_line o WHERE o.id = NEW.reverses AND o.kind <> 'reversal'
              AND o.amount_rial = -NEW.amount_rial AND o.lease_id = NEW.lease_id
              AND o.unit_id = NEW.unit_id AND o.tenant_id = NEW.tenant_id AND o.month = NEW.month))
    BEGIN SELECT RAISE(ABORT, 'charges_line.shape'); END;
    CREATE TRIGGER IF NOT EXISTS charges_expense_no_update BEFORE UPDATE ON charges_expense
    BEGIN SELECT RAISE(ABORT, 'charges_expense.append_only'); END;
    CREATE TRIGGER IF NOT EXISTS charges_expense_no_delete BEFORE DELETE ON charges_expense
    BEGIN SELECT RAISE(ABORT, 'charges_expense.append_only'); END;
    CREATE TRIGGER IF NOT EXISTS charges_run_no_update BEFORE UPDATE ON charges_run
    BEGIN SELECT RAISE(ABORT, 'charges_run.append_only'); END;
    CREATE TRIGGER IF NOT EXISTS charges_run_no_delete BEFORE DELETE ON charges_run
    BEGIN SELECT RAISE(ABORT, 'charges_run.append_only'); END;
    CREATE TABLE IF NOT EXISTS charges_reminder (
        id INTEGER PRIMARY KEY,
        tenant_id TEXT NOT NULL,
        lease_id TEXT NOT NULL,
        by_user TEXT NOT NULL,
        at TEXT NOT NULL
    );
";

/// Who a lease is between.
pub(crate) struct Party {
    pub unit: String,
    pub building: String,
    pub tenant: String,
}

pub(crate) async fn party(
    conn: &mut sqlx::SqliteConnection,
    lease: &str,
) -> Result<Party, CommandError> {
    let found: Option<(String, String, String)> = sqlx::query_as(
        "SELECT u.id, json_extract(u.data, '$.building'), json_extract(l.data, '$.tenant')
         FROM charges_charges_lease l
         JOIN charges_charges_unit u ON u.id = json_extract(l.data, '$.unit')
         WHERE l.id = ?",
    )
    .bind(lease)
    .fetch_optional(conn)
    .await
    .map_err(other)?;
    found
        .map(|(unit, building, tenant)| Party {
            unit,
            building,
            tenant,
        })
        .ok_or(CommandError::EntityNotFound)
}

/// Free text kept with money: bounded, and never a card number.
fn text(field: &str, value: &str, max: usize, needed: bool) -> Result<String, CommandError> {
    let value = value.trim();
    if needed && value.is_empty() {
        return Err(refused(field, "required", "say what it is"));
    }
    if value.chars().count() > max {
        return Err(refused(field, "long", "too long"));
    }
    let mut run = 0;
    for c in jalali::latin_digits(value).chars() {
        match c {
            '0'..='9' => run += 1,
            ' ' | '-' => {}
            _ => run = 0,
        }
        if run >= 16 {
            return Err(refused(field, "card_number", "never a card number"));
        }
    }
    Ok(value.to_owned())
}

fn reused() -> CommandError {
    refused("request_id", "reused", "this id wrote something else")
}

fn request(id: &str) -> Result<&str, CommandError> {
    let id = id.trim();
    if (8..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        Ok(id)
    } else {
        Err(refused(
            "request_id",
            "request_id",
            "8 to 64 letters and digits",
        ))
    }
}

pub(crate) fn now(ctx: &Ctx) -> String {
    ctx.clock.now().format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChargeInput {
    pub lease: String,
    /// The Jalali month it belongs to, `1405-10`.
    pub month: String,
    pub amount_rial: i64,
    pub title: String,
    /// Made by the screen: sent twice, one amount is written.
    pub request_id: String,
}

/// One more amount owed, on top of the month's run: how a mistake is put
/// right after its line is reversed.
pub struct Charge {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Charge {
    const NAME: &'static str = "charges.charge.add";
    const DESCRIPTION: &'static str = "Add one amount a lease owes for a month.";
    const PERMISSION: &'static str = "charges_ledger:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ChargeInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: ChargeInput) -> Result<Value, CommandError> {
        karb_core::sdk::ensure_rial(self.db.read().await?.conn()).await?;
        person(ctx)?;
        let period = month_name(month("month", &input.month)?);
        let rial = amount("amount_rial", input.amount_rial)?;
        let title = text("title", &input.title, 120, true)?;
        let request_id = request(&input.request_id)?;
        let mut tx = self.db.write(Self::NAME).await?;
        let p = party(tx.conn(), &input.lease).await?;
        let held: Option<(i64, String, String, i64)> = sqlx::query_as(
            "SELECT id, kind, lease_id, amount_rial FROM charges_line WHERE request_id = ?",
        )
        .bind(request_id)
        .fetch_optional(tx.conn())
        .await
        .map_err(other)?;
        if let Some((id, kind, lease, was)) = held {
            if kind != "charge" || lease != input.lease || was != rial {
                return Err(reused());
            }
            return Ok(json!({ "line": id, "again": true }));
        }
        let id = sqlx::query(
            "INSERT INTO charges_line (kind, unit_id, lease_id, tenant_id, month, amount_rial,
                 title, by_user, at, building_id, request_id)
             VALUES ('charge', ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&p.unit)
        .bind(&input.lease)
        .bind(&p.tenant)
        .bind(&period)
        .bind(rial)
        .bind(&title)
        .bind(&ctx.actor.username)
        .bind(now(ctx))
        .bind(&p.building)
        .bind(request_id)
        .execute(tx.conn())
        .await
        .map_err(other)?
        .last_insert_rowid();
        tx.audit(ctx, on_lease(&input.lease, "charges_lease.charge_added"))
            .await?;
        tx.commit().await?;
        Ok(json!({ "line": id }))
    }
}

/// An event on a lease; no amount and no text goes into it.
fn on_lease<'a>(lease: &'a str, event: &'a str) -> Audit<'a> {
    Audit {
        entity_type: "charges_lease",
        entity_id: lease,
        event,
        changed: &[],
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PayInput {
    pub lease: String,
    /// What the owner saw arrive, in whole rials.
    pub amount_rial: i64,
    /// `YYYY-MM-DD`.
    pub paid_on: String,
    /// `card`, `cash`, `transfer` or `cheque`.
    pub method: String,
    #[serde(default)]
    pub tracking: String,
    /// The month it is counted in; the day's Jalali month when left out.
    #[serde(default)]
    pub month: Option<String>,
    /// Made by the screen: sent twice, one payment is recorded.
    pub request_id: String,
}

pub struct Pay {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Pay {
    const NAME: &'static str = "charges.payment.record";
    const DESCRIPTION: &'static str =
        "Record money a tenant paid outside the site, with its day and tracking number.";
    const PERMISSION: &'static str = "charges_ledger:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = PayInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: PayInput) -> Result<Value, CommandError> {
        karb_core::sdk::ensure_rial(self.db.read().await?.conn()).await?;
        person(ctx)?;
        let request_id = request(&input.request_id)?;
        let rial = amount("amount_rial", input.amount_rial)?;
        let day = past_day(ctx, "paid_on", &input.paid_on)?;
        if !["card", "cash", "transfer", "cheque"].contains(&input.method.as_str()) {
            return Err(refused(
                "method",
                "method",
                "card, cash, transfer or cheque",
            ));
        }
        let tracking = text("tracking", &input.tracking, 40, false)?;
        let period = match &input.month {
            Some(m) => month("month", m)?,
            None => {
                use chrono::Datelike;
                let (y, m, _) = jalali::to_jalali(day.year(), day.month(), day.day());
                (y, m)
            }
        };
        let mut tx = self.db.write(Self::NAME).await?;
        let p = party(tx.conn(), &input.lease).await?;
        let held: Option<(i64, String, i64)> = sqlx::query_as(
            "SELECT id, lease_id, amount_rial FROM charges_line WHERE request_id = ?",
        )
        .bind(request_id)
        .fetch_optional(tx.conn())
        .await
        .map_err(other)?;
        if let Some((id, lease, was)) = held {
            if lease != input.lease || was != -rial {
                return Err(reused());
            }
            return Ok(json!({ "line": id, "again": true }));
        }
        let id = sqlx::query(
            "INSERT INTO charges_line (kind, unit_id, lease_id, tenant_id, month, amount_rial,
                 title, method, paid_on, tracking, request_id, by_user, at, building_id)
             VALUES ('payment', ?, ?, ?, ?, ?, 'پرداخت', ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&p.unit)
        .bind(&input.lease)
        .bind(&p.tenant)
        .bind(month_name(period))
        .bind(-rial)
        .bind(&input.method)
        .bind(day.to_string())
        .bind(&tracking)
        .bind(request_id)
        .bind(&ctx.actor.username)
        .bind(now(ctx))
        .bind(&p.building)
        .execute(tx.conn())
        .await
        .map_err(other)?
        .last_insert_rowid();
        tx.audit(
            ctx,
            on_lease(&input.lease, "charges_lease.payment_recorded"),
        )
        .await?;
        tx.commit().await?;
        Ok(json!({ "line": id, "again": false }))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReverseInput {
    pub line: i64,
    pub reason: String,
}

pub struct Reverse {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Reverse {
    const NAME: &'static str = "charges.line.reverse";
    const DESCRIPTION: &'static str = "Take back a money line entered by mistake, with the reason. \
         The line stays; its exact opposite is added.";
    const PERMISSION: &'static str = "charges_ledger:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ReverseInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: ReverseInput) -> Result<Value, CommandError> {
        karb_core::sdk::ensure_rial(self.db.read().await?.conn()).await?;
        person(ctx)?;
        let reason = text("reason", &input.reason, 200, true)?;
        let mut tx = self.db.write(Self::NAME).await?;
        let found: Option<(String, String, String, String, String, i64, i64)> = sqlx::query_as(
            "SELECT kind, unit_id, lease_id, tenant_id, month, amount_rial,
                    (SELECT COUNT(*) FROM charges_line r WHERE r.reverses = l.id)
             FROM charges_line l WHERE id = ?",
        )
        .bind(input.line)
        .fetch_optional(tx.conn())
        .await
        .map_err(other)?;
        let Some((kind, unit, lease, tenant, period, rial, reversed)) = found else {
            return Err(CommandError::EntityNotFound);
        };
        if kind == "reversal" {
            return Err(refused("line", "is_reversal", "a reversal is not reversed"));
        }
        if reversed > 0 {
            return Err(refused("line", "reversed", "already reversed"));
        }
        let id = sqlx::query(
            "INSERT INTO charges_line (kind, unit_id, lease_id, tenant_id, month, amount_rial,
                 title, reverses, by_user, at, building_id)
             VALUES ('reversal', ?, ?, ?, ?, ?, ?, ?, ?, ?,
                     (SELECT building_id FROM charges_line WHERE id = ?))",
        )
        .bind(unit)
        .bind(&lease)
        .bind(tenant)
        .bind(period)
        .bind(-rial)
        .bind(&reason)
        .bind(input.line)
        .bind(&ctx.actor.username)
        .bind(now(ctx))
        .bind(input.line)
        .execute(tx.conn())
        .await
        .map_err(other)?
        .last_insert_rowid();
        tx.audit(ctx, on_lease(&lease, "charges_lease.line_reversed"))
            .await?;
        tx.commit().await?;
        Ok(json!({ "line": id }))
    }
}

const CATEGORIES: [&str; 6] = [
    "cleaning",
    "utilities",
    "lift",
    "repair",
    "insurance",
    "other",
];

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExpenseInput {
    pub building: String,
    /// `cleaning`, `utilities`, `lift`, `repair`, `insurance` or `other`.
    pub category: String,
    pub title: String,
    pub amount_rial: i64,
    /// `YYYY-MM-DD`; the expense is counted in this day's Jalali month.
    pub spent_on: String,
    /// Made by the screen: sent twice, one expense is written.
    pub request_id: String,
}

pub struct AddExpense {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for AddExpense {
    const NAME: &'static str = "charges.expense.add";
    const DESCRIPTION: &'static str = "Record money spent on the building.";
    const PERMISSION: &'static str = "charges_ledger:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ExpenseInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: ExpenseInput) -> Result<Value, CommandError> {
        karb_core::sdk::ensure_rial(self.db.read().await?.conn()).await?;
        use chrono::Datelike;
        person(ctx)?;
        if !CATEGORIES.contains(&input.category.as_str()) {
            return Err(refused("category", "category", "not a category"));
        }
        let title = text("title", &input.title, 120, true)?;
        let rial = amount("amount_rial", input.amount_rial)?;
        let day = past_day(ctx, "spent_on", &input.spent_on)?;
        let request_id = request(&input.request_id)?;
        let (y, m, _) = jalali::to_jalali(day.year(), day.month(), day.day());
        let mut tx = self.db.write(Self::NAME).await?;
        let building: Option<String> =
            sqlx::query_scalar("SELECT id FROM charges_charges_building WHERE id = ?")
                .bind(&input.building)
                .fetch_optional(tx.conn())
                .await
                .map_err(other)?;
        if building.is_none() {
            return Err(CommandError::EntityNotFound);
        }
        let held: Option<(i64, String, i64)> = sqlx::query_as(
            "SELECT id, building_id, amount_rial FROM charges_expense WHERE request_id = ?",
        )
        .bind(request_id)
        .fetch_optional(tx.conn())
        .await
        .map_err(other)?;
        if let Some((id, building, was)) = held {
            if building != input.building || was != rial {
                return Err(reused());
            }
            return Ok(json!({ "expense": id, "again": true }));
        }
        let id = sqlx::query(
            "INSERT INTO charges_expense (building_id, month, category, title, amount_rial,
                 spent_on, by_user, at, request_id) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&input.building)
        .bind(month_name((y, m)))
        .bind(&input.category)
        .bind(&title)
        .bind(rial)
        .bind(day.to_string())
        .bind(&ctx.actor.username)
        .bind(now(ctx))
        .bind(request_id)
        .execute(tx.conn())
        .await
        .map_err(other)?
        .last_insert_rowid();
        tx.audit(
            ctx,
            Audit {
                entity_type: "charges_building",
                entity_id: &input.building,
                event: "charges_building.expense_added",
                changed: &[],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(json!({ "expense": id }))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReverseExpenseInput {
    pub expense: i64,
    pub reason: String,
}

pub struct ReverseExpense {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for ReverseExpense {
    const NAME: &'static str = "charges.expense.reverse";
    const DESCRIPTION: &'static str = "Take back an expense entered by mistake, with the reason.";
    const PERMISSION: &'static str = "charges_ledger:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ReverseExpenseInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: ReverseExpenseInput) -> Result<Value, CommandError> {
        karb_core::sdk::ensure_rial(self.db.read().await?.conn()).await?;
        person(ctx)?;
        let reason = text("reason", &input.reason, 100, true)?;
        let mut tx = self.db.write(Self::NAME).await?;
        let found: Option<(String, String, String, i64, String, Option<i64>, i64)> =
            sqlx::query_as(
                "SELECT building_id, month, category, amount_rial, spent_on, reverses,
                        (SELECT COUNT(*) FROM charges_expense r WHERE r.reverses = e.id)
                 FROM charges_expense e WHERE id = ?",
            )
            .bind(input.expense)
            .fetch_optional(tx.conn())
            .await
            .map_err(other)?;
        let Some((building, period, category, rial, day, reverses, reversed)) = found else {
            return Err(CommandError::EntityNotFound);
        };
        if reverses.is_some() {
            return Err(refused(
                "expense",
                "is_reversal",
                "a reversal is not reversed",
            ));
        }
        if reversed > 0 {
            return Err(refused("expense", "reversed", "already reversed"));
        }
        if !(-MAX_RIAL..=MAX_RIAL).contains(&rial) {
            return Err(anyhow::anyhow!("an expense out of range").into());
        }
        let id = sqlx::query(
            "INSERT INTO charges_expense (building_id, month, category, title, amount_rial,
                 spent_on, reverses, by_user, at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&building)
        .bind(period)
        .bind(category)
        .bind(&reason)
        .bind(-rial)
        .bind(day)
        .bind(input.expense)
        .bind(&ctx.actor.username)
        .bind(now(ctx))
        .execute(tx.conn())
        .await
        .map_err(other)?
        .last_insert_rowid();
        tx.audit(
            ctx,
            Audit {
                entity_type: "charges_building",
                entity_id: &building,
                event: "charges_building.expense_reversed",
                changed: &[],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(json!({ "expense": id }))
    }
}
