//! What the screens read: the month, one unit's account, expenses, and
//! leases near their end. Nothing here writes. Each is a command and, for a
//! dashboard page, a named read (`reads.rs`): one function answers both.

use crate::{month, month_name, other, refused};
use chrono::{DateTime, Utc};
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Read, Value, async_trait, json, sqlx, zone_in,
};
use schemars::JsonSchema;
use serde::Deserialize;

/// Lease, unit, label, tenant's name and phone, balance, last reminder.
type OwingRow = (
    String,
    String,
    String,
    String,
    Option<String>,
    i64,
    Option<String>,
);

/// A line's kind, or for a reversal the kind it takes back.
const KIND: &str = "coalesce(o.kind, l.kind)";

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MonthViewInput {
    pub building: String,
    /// The Jalali month, `1405-10`.
    pub month: String,
}

pub struct MonthView {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for MonthView {
    const NAME: &'static str = "charges.month.view";
    const DESCRIPTION: &'static str = "A building's month: expected, received, still owed, and \
         who owes.";
    const PERMISSION: &'static str = "charges_ledger:read";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = MonthViewInput;
    type Output = Value;

    async fn execute(&self, _ctx: &Ctx, input: MonthViewInput) -> Result<Value, CommandError> {
        month_view(&mut self.db.read().await?, &input.building, &input.month).await
    }
}

pub(crate) async fn month_view(
    read: &mut Read,
    building: &str,
    month_asked: &str,
) -> Result<Value, CommandError> {
    let period = month_name(month("month", month_asked)?);
    let sql = format!(
        "SELECT coalesce(SUM(CASE WHEN {KIND} <> 'payment' THEN l.amount_rial END), 0),
                coalesce(-SUM(CASE WHEN {KIND} = 'payment' THEN l.amount_rial END), 0)
         FROM charges_line l LEFT JOIN charges_line o ON o.id = l.reverses
         JOIN charges_charges_unit u ON u.id = l.unit_id
         WHERE json_extract(u.data, '$.building') = ? AND l.month = ?"
    );
    let (expected, received): (i64, i64) = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(building)
        .bind(&period)
        .fetch_one(read.conn())
        .await
        .map_err(other)?;
    // Who owes, over all months: a balance is the sum of the lines.
    let rows: Vec<OwingRow> = sqlx::query_as(
        "SELECT l.lease_id, u.id, json_extract(u.data, '$.label'),
                    coalesce(json_extract(t.data, '$.name'), ''),
                    json_extract(t.data, '$.phone'), SUM(l.amount_rial),
                    (SELECT MAX(r.at) FROM charges_reminder r WHERE r.tenant_id = l.tenant_id)
             FROM charges_line l
             JOIN charges_charges_unit u ON u.id = l.unit_id
             LEFT JOIN charges_charges_tenant t ON t.id = l.tenant_id
             WHERE json_extract(u.data, '$.building') = ?
             GROUP BY l.lease_id HAVING SUM(l.amount_rial) > 0
             ORDER BY SUM(l.amount_rial) DESC, l.lease_id",
    )
    .bind(building)
    .fetch_all(read.conn())
    .await
    .map_err(other)?;
    let owed: i64 = rows.iter().fold(0, |sum, r| sum.saturating_add(r.5));
    let owing: Vec<Value> = rows
        .into_iter()
        .map(|(lease, unit, label, tenant, phone, rial, reminded)| {
            json!({
                "lease": lease, "unit": unit, "unit_label": label, "tenant_name": tenant,
                "has_phone": phone.is_some_and(|p| !p.is_empty()),
                "owed_rial": rial, "reminded_at": reminded,
            })
        })
        .collect();
    let posted: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM charges_run WHERE building_id = ? AND month = ?")
            .bind(building)
            .bind(&period)
            .fetch_one(read.conn())
            .await
            .map_err(other)?;
    Ok(json!({
        "month": period, "posted": posted > 0, "expected_rial": expected,
        "received_rial": received, "owed_rial": owed, "owing": owing,
    }))
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AccountInput {
    pub unit: String,
}

pub struct Account {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Account {
    const NAME: &'static str = "charges.unit.account";
    const DESCRIPTION: &'static str =
        "Every money line of one unit, newest first, and its balance.";
    const PERMISSION: &'static str = "charges_ledger:read";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = AccountInput;
    type Output = Value;

    async fn execute(&self, _ctx: &Ctx, input: AccountInput) -> Result<Value, CommandError> {
        account(&mut self.db.read().await?, &input.unit).await
    }
}

pub(crate) async fn account(read: &mut Read, unit: &str) -> Result<Value, CommandError> {
    type Row = (
        i64,
        String,
        String,
        String,
        i64,
        String,
        String,
        String,
        Option<i64>,
        bool,
    );
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT l.id, l.kind, l.lease_id, l.month, l.amount_rial, l.title, l.paid_on,
                l.tracking, l.reverses,
                EXISTS (SELECT 1 FROM charges_line r WHERE r.reverses = l.id)
         FROM charges_line l WHERE l.unit_id = ? ORDER BY l.id DESC LIMIT 500",
    )
    .bind(unit)
    .fetch_all(read.conn())
    .await
    .map_err(other)?;
    let balance: i64 = sqlx::query_scalar(
        "SELECT coalesce(SUM(amount_rial), 0) FROM charges_line WHERE unit_id = ?",
    )
    .bind(unit)
    .fetch_one(read.conn())
    .await
    .map_err(other)?;
    let lines: Vec<Value> = rows
        .into_iter()
        .map(
            |(id, kind, lease, month, rial, title, paid_on, tracking, reverses, reversed)| {
                json!({
                    "id": id, "kind": kind, "lease": lease, "month": month,
                    "amount_rial": rial, "title": title, "paid_on": paid_on,
                    "tracking": tracking, "reverses": reverses, "reversed": reversed,
                })
            },
        )
        .collect();
    Ok(json!({ "balance_rial": balance, "lines": lines }))
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExpensesInput {
    pub building: String,
    /// One Jalali month; every month when left out.
    #[serde(default)]
    pub month: Option<String>,
}

pub struct Expenses {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Expenses {
    const NAME: &'static str = "charges.expense.list";
    const DESCRIPTION: &'static str = "A building's expenses and their total.";
    const PERMISSION: &'static str = "charges_ledger:read";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ExpensesInput;
    type Output = Value;

    async fn execute(&self, _ctx: &Ctx, input: ExpensesInput) -> Result<Value, CommandError> {
        expenses(
            &mut self.db.read().await?,
            &input.building,
            input.month.as_deref(),
        )
        .await
    }
}

pub(crate) async fn expenses(
    read: &mut Read,
    building: &str,
    month_asked: Option<&str>,
) -> Result<Value, CommandError> {
    type Row = (i64, String, String, i64, String, Option<i64>, bool);
    let period = match month_asked {
        Some(m) => month_name(month("month", m)?),
        None => String::new(),
    };
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT id, category, title, amount_rial, spent_on, reverses,
                EXISTS (SELECT 1 FROM charges_expense r WHERE r.reverses = e.id)
         FROM charges_expense e WHERE building_id = ?1 AND (?2 = '' OR month = ?2)
         ORDER BY spent_on DESC, id DESC LIMIT 500",
    )
    .bind(building)
    .bind(&period)
    .fetch_all(read.conn())
    .await
    .map_err(other)?;
    let total: i64 = sqlx::query_scalar(
        "SELECT coalesce(SUM(amount_rial), 0) FROM charges_expense
         WHERE building_id = ?1 AND (?2 = '' OR month = ?2)",
    )
    .bind(building)
    .bind(&period)
    .fetch_one(read.conn())
    .await
    .map_err(other)?;
    let expenses: Vec<Value> = rows
        .into_iter()
        .map(
            |(id, category, title, rial, spent_on, reverses, reversed)| {
                json!({
                    "id": id, "category": category, "title": title, "amount_rial": rial,
                    "spent_on": spent_on, "reverses": reverses, "reversed": reversed,
                })
            },
        )
        .collect();
    Ok(json!({ "total_rial": total, "expenses": expenses }))
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EndingInput {
    /// How far ahead to look; 60 days when left out.
    #[serde(default)]
    pub days: Option<u32>,
}

pub struct LeasesEnding {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for LeasesEnding {
    const NAME: &'static str = "charges.leases.ending";
    const DESCRIPTION: &'static str = "Leases that end soon.";
    const PERMISSION: &'static str = "charges_ledger:read";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = EndingInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: EndingInput) -> Result<Value, CommandError> {
        leases_ending(&mut self.db.read().await?, input.days, ctx.clock.now()).await
    }
}

/// `days`: how far ahead to look; 60 when left out.
pub(crate) async fn leases_ending(
    read: &mut Read,
    days: Option<u32>,
    now: DateTime<Utc>,
) -> Result<Value, CommandError> {
    let days = days.unwrap_or(60);
    if days > 366 {
        return Err(refused("days", "days", "at most a year"));
    }
    let today = now.with_timezone(&zone_in(read.conn()).await?).date_naive();
    let last = today + chrono::Duration::days(days.into());
    let rows: Vec<(String, String, String, String)> = sqlx::query_as(
        "SELECT l.id, coalesce(json_extract(u.data, '$.label'), ''),
                coalesce(json_extract(t.data, '$.name'), ''),
                json_extract(l.data, '$.until')
         FROM charges_charges_lease l
         LEFT JOIN charges_charges_unit u ON u.id = json_extract(l.data, '$.unit')
         LEFT JOIN charges_charges_tenant t ON t.id = json_extract(l.data, '$.tenant')
         WHERE json_extract(l.data, '$.until') BETWEEN ?1 AND ?2
         ORDER BY json_extract(l.data, '$.until'), l.id",
    )
    .bind(today.to_string())
    .bind(last.to_string())
    .fetch_all(read.conn())
    .await
    .map_err(other)?;
    let leases: Vec<Value> = rows
        .into_iter()
        .map(|(lease, unit, tenant, until)| {
            json!({"lease": lease, "unit_label": unit, "tenant_name": tenant, "until": until})
        })
        .collect();
    Ok(json!({ "leases": leases }))
}
