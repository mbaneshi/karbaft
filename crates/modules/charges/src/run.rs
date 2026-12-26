//! The month's run: the rent of each lease in force on the 1st, plus each
//! unit's share of one shared charge. A preview first, then posted once.
//!
//! A lease that begins or ends inside the month is not split: whoever held
//! the unit on the 1st owes the whole month.

use crate::ledger::now;
use crate::{MAX_RIAL, month, month_name, other, person, refused};
use karb_core::sdk::{
    Audit, Autonomy, Command, CommandError, Ctx, Db, Value, anyhow, async_trait, jalali, json, sqlx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MonthInput {
    pub building: String,
    /// The Jalali month, `1405-10`.
    pub month: String,
    /// One shared cost, split equally between the units; the shares add up
    /// to it exactly.
    #[serde(default)]
    pub shared_total_rial: Option<i64>,
    /// Or each unit's own shared charge, by unit id.
    #[serde(default)]
    pub per_unit_rial: Option<BTreeMap<String, i64>>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PostInput {
    pub building: String,
    pub month: String,
    #[serde(default)]
    pub shared_total_rial: Option<i64>,
    #[serde(default)]
    pub per_unit_rial: Option<BTreeMap<String, i64>>,
    /// Made by the screen: sent twice, the month is posted once.
    pub request_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub unit: String,
    pub unit_label: String,
    /// Empty for a unit with no lease on the 1st: its share is the owner's.
    pub lease: Option<String>,
    pub tenant: Option<String>,
    pub rent_rial: i64,
    pub share_rial: i64,
}

#[derive(Debug, Serialize)]
struct Month {
    month: String,
    items: Vec<Item>,
    /// What tenants are charged.
    billed_rial: i64,
    /// The shares of units with no tenant.
    owner_rial: i64,
    posted: bool,
}

/// `total` in `n` whole parts that add up to it: the first parts take the
/// rials left over.
pub(crate) fn split(total: i64, n: usize) -> Vec<i64> {
    let n64 = i64::try_from(n).unwrap_or(i64::MAX).max(1);
    (0..n64.min(i64::try_from(n).unwrap_or(0)))
        .map(|i| total / n64 + i64::from(i < total % n64))
        .collect()
}

fn in_range(field: &str, rial: i64) -> Result<i64, CommandError> {
    if (0..=MAX_RIAL).contains(&rial) {
        Ok(rial)
    } else {
        Err(refused(field, "amount", "a whole amount, not below zero"))
    }
}

/// A unit: id, label, and the lease on the 1st with its tenant and rent.
type UnitRow = (String, String, Option<String>, Option<String>, Option<i64>);

async fn compute(
    conn: &mut sqlx::SqliteConnection,
    input: &MonthInput,
) -> Result<Month, CommandError> {
    let (year, m) = month("month", &input.month)?;
    let first = jalali::from_jalali(year, m, 1)
        .ok_or_else(|| refused("month", "month", "a month, as 1405-10"))?
        .to_string();
    let found: Option<String> =
        sqlx::query_scalar("SELECT id FROM charges_charges_building WHERE id = ?")
            .bind(&input.building)
            .fetch_optional(&mut *conn)
            .await
            .map_err(other)?;
    if found.is_none() {
        return Err(CommandError::EntityNotFound);
    }
    // Every active unit, and any unit someone holds.
    let rows: Vec<UnitRow> = sqlx::query_as(
        "SELECT u.id, json_extract(u.data, '$.label'), l.id, json_extract(l.data, '$.tenant'),
                json_extract(l.data, '$.rent_rial')
         FROM charges_charges_unit u
         LEFT JOIN charges_charges_lease l ON json_extract(l.data, '$.unit') = u.id
              AND json_extract(l.data, '$.from') <= ?2
              AND coalesce(nullif(json_extract(l.data, '$.until'), ''), '9999-12-31') >= ?2
         WHERE json_extract(u.data, '$.building') = ?1
           AND (json_extract(u.data, '$.active') = 1 OR l.id IS NOT NULL)
         ORDER BY length(json_extract(u.data, '$.label')), json_extract(u.data, '$.label'), u.id",
    )
    .bind(&input.building)
    .bind(&first)
    .fetch_all(&mut *conn)
    .await
    .map_err(other)?;
    let shares = match (input.shared_total_rial, &input.per_unit_rial) {
        (Some(_), Some(_)) => {
            return Err(refused(
                "per_unit_rial",
                "both",
                "one shared total or each unit's own, not both",
            ));
        }
        (Some(total), None) => split(in_range("shared_total_rial", total)?, rows.len()),
        (None, Some(each)) => {
            if each.keys().any(|u| !rows.iter().any(|r| &r.0 == u)) {
                return Err(refused("per_unit_rial", "unit", "not a unit of this month"));
            }
            let mut out = Vec::with_capacity(rows.len());
            for r in &rows {
                let rial = each.get(&r.0).copied().unwrap_or(0);
                out.push(in_range("per_unit_rial", rial)?);
            }
            out
        }
        (None, None) => vec![0; rows.len()],
    };
    let items: Vec<Item> = rows
        .into_iter()
        .zip(shares)
        .map(
            |((unit, unit_label, lease, tenant, rent), share_rial)| Item {
                unit,
                unit_label,
                rent_rial: rent.unwrap_or(0),
                lease,
                tenant,
                share_rial,
            },
        )
        .collect();
    let mut billed_rial: i64 = 0;
    let mut owner_rial: i64 = 0;
    for i in &items {
        let sum = i.rent_rial.checked_add(i.share_rial);
        let total = if i.lease.is_some() {
            &mut billed_rial
        } else {
            &mut owner_rial
        };
        *total = sum
            .and_then(|s| total.checked_add(s))
            .ok_or_else(|| refused("shared_total_rial", "amount", "too much"))?;
    }
    let posted: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM charges_run WHERE building_id = ? AND month = ?")
            .bind(&input.building)
            .bind(month_name((year, m)))
            .fetch_one(&mut *conn)
            .await
            .map_err(other)?;
    Ok(Month {
        month: month_name((year, m)),
        items,
        billed_rial,
        owner_rial,
        posted: posted > 0,
    })
}

pub struct Preview {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Preview {
    const NAME: &'static str = "charges.month.preview";
    const DESCRIPTION: &'static str = "What a month's run would charge each unit. Writes nothing.";
    const PERMISSION: &'static str = "charges_ledger:read";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = MonthInput;
    type Output = Value;

    async fn execute(&self, _ctx: &Ctx, input: MonthInput) -> Result<Value, CommandError> {
        karb_core::sdk::ensure_rial(self.db.read().await?.conn()).await?;
        let mut read = self.db.read().await?;
        let month = compute(read.conn(), &input).await?;
        Ok(serde_json::to_value(month).map_err(anyhow::Error::from)?)
    }
}

pub struct Post {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Post {
    const NAME: &'static str = "charges.month.post";
    const DESCRIPTION: &'static str = "Charge every lease its rent and its unit's share for a \
         month, once.";
    const PERMISSION: &'static str = "charges_ledger:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = PostInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: PostInput) -> Result<Value, CommandError> {
        karb_core::sdk::ensure_rial(self.db.read().await?.conn()).await?;
        person(ctx)?;
        let request_id = input.request_id.trim().to_owned();
        if !(8..=64).contains(&request_id.len()) {
            return Err(refused("request_id", "request_id", "8 to 64 characters"));
        }
        let wanted = MonthInput {
            building: input.building,
            month: input.month,
            shared_total_rial: input.shared_total_rial,
            per_unit_rial: input.per_unit_rial,
        };
        let period = month_name(month("month", &wanted.month)?);
        let mut tx = self.db.write(Self::NAME).await?;
        let held: Option<(i64, String, String)> =
            sqlx::query_as("SELECT id, building_id, month FROM charges_run WHERE request_id = ?")
                .bind(&request_id)
                .fetch_optional(tx.conn())
                .await
                .map_err(other)?;
        if let Some((run, building, was)) = held {
            if building != wanted.building || was != period {
                return Err(refused(
                    "request_id",
                    "reused",
                    "this id posted another month",
                ));
            }
            return Ok(json!({ "run": run, "again": true }));
        }
        let month = compute(tx.conn(), &wanted).await?;
        if month.posted {
            return Err(refused("month", "posted", "this month is already posted"));
        }
        if !month.items.iter().any(|i| i.lease.is_some()) {
            return Err(refused(
                "month",
                "no_lease",
                "no lease is in force on the 1st",
            ));
        }
        let at = now(ctx);
        let run = sqlx::query(
            "INSERT INTO charges_run (building_id, month, request_id, items, posted_by, posted_at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&wanted.building)
        .bind(&month.month)
        .bind(&request_id)
        .bind(serde_json::to_string(&month.items).map_err(anyhow::Error::from)?)
        .bind(&ctx.actor.username)
        .bind(&at)
        .execute(tx.conn())
        .await
        .map_err(other)?
        .last_insert_rowid();
        let mut lines = 0;
        for item in &month.items {
            let (Some(lease), Some(tenant)) = (&item.lease, &item.tenant) else {
                continue;
            };
            for (kind, title, rial) in [
                ("rent", "اجاره", item.rent_rial),
                ("charge", "شارژ مشترک", item.share_rial),
            ] {
                if rial == 0 {
                    continue;
                }
                sqlx::query(
                    "INSERT INTO charges_line (kind, unit_id, lease_id, tenant_id, month,
                         amount_rial, title, run_id, by_user, at, building_id)
                     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                )
                .bind(kind)
                .bind(&item.unit)
                .bind(lease)
                .bind(tenant)
                .bind(&month.month)
                .bind(rial)
                .bind(title)
                .bind(run)
                .bind(&ctx.actor.username)
                .bind(&at)
                .bind(&wanted.building)
                .execute(tx.conn())
                .await
                .map_err(other)?;
                lines += 1;
            }
        }
        tx.audit(
            ctx,
            Audit {
                entity_type: "charges_building",
                entity_id: &wanted.building,
                event: "charges_building.month_posted",
                changed: &[],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(json!({ "run": run, "again": false, "lines": lines }))
    }
}

#[cfg(test)]
mod tests {
    use super::split;

    #[test]
    fn shares_add_up_exactly_and_differ_by_one_rial_at_most() {
        for (total, n) in [(10, 3), (1, 25), (0, 4), (999_999_999_999, 25), (7, 1)] {
            let parts = split(total, n);
            assert_eq!(parts.len(), n);
            assert_eq!(parts.iter().sum::<i64>(), total);
            assert!(parts.iter().max().unwrap() - parts.iter().min().unwrap() <= 1);
        }
        assert!(split(10, 0).is_empty());
    }
}
