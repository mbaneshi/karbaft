//! What a dashboard page may read by name, each with the right its command
//! asks (`views.rs`). A page's filters come as text.

use crate::{refused, views};
use karb_core::sdk::{CommandError, ModuleBuilder, NamedRead, Read, Value, json};

const RIGHT: &str = "charges_ledger:read";

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.named_read(
        NamedRead::new("charges.month")
            .value("month")
            .gives(&[
                "month",
                "posted",
                "expected_rial",
                "received_rial",
                "owed_rial",
            ])
            .rows("owing")
            .gives(&[
                "lease",
                "unit",
                "unit_label",
                "tenant_name",
                "has_phone",
                "owed_rial",
                "reminded_at",
            ])
            .narrow_by(&["building", "month"])
            .screen("شارژ یک ماه", RIGHT)
            .load(|read, asked| Box::pin(month(read, asked))),
    );
    m.named_read(
        NamedRead::new("charges.unit_account")
            .value("account")
            .gives(&["balance_rial"])
            .rows("lines")
            .gives(&[
                "id",
                "kind",
                "lease",
                "month",
                "amount_rial",
                "title",
                "paid_on",
                "tracking",
                "reverses",
                "reversed",
            ])
            .narrow_by(&["unit"])
            .screen("حساب یک واحد", RIGHT)
            .load(|read, asked| Box::pin(unit_account(read, asked))),
    );
    m.named_read(
        NamedRead::new("charges.expenses")
            .value("sum")
            .gives(&["total_rial"])
            .rows("expenses")
            .gives(&[
                "id",
                "category",
                "title",
                "amount_rial",
                "spent_on",
                "reverses",
                "reversed",
            ])
            .narrow_by(&["building", "month"])
            .screen("هزینه‌های ساختمان", RIGHT)
            .load(|read, asked| Box::pin(expenses(read, asked))),
    );
    m.named_read(
        NamedRead::new("charges.leases_ending")
            .rows("leases")
            .gives(&["lease", "unit_label", "tenant_name", "until"])
            .narrow_by(&["days"])
            .screen("اجاره‌های رو به پایان", RIGHT)
            .load(|read, asked| Box::pin(leases_ending(read, asked))),
    );
}

/// A filter without which there is nothing to answer.
fn needed<'a>(asked: &'a Value, field: &str) -> Result<&'a str, CommandError> {
    let given = asked[field].as_str().filter(|s| !s.is_empty());
    given.ok_or_else(|| refused(field, "required", "say which"))
}

async fn month(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let (building, month) = (needed(&asked, "building")?, needed(&asked, "month")?);
    let all = views::month_view(read, building, month).await?;
    Ok(json!({"month": all, "owing": all["owing"]}))
}

async fn unit_account(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let all = views::account(read, needed(&asked, "unit")?).await?;
    Ok(json!({"account": all, "lines": all["lines"]}))
}

async fn expenses(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let month = asked["month"].as_str().filter(|m| !m.is_empty());
    let all = views::expenses(read, needed(&asked, "building")?, month).await?;
    Ok(json!({"sum": all, "expenses": all["expenses"]}))
}

async fn leases_ending(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let days = match asked["days"].as_str().filter(|d| !d.is_empty()) {
        Some(d) => Some(d.parse().map_err(|_| refused("days", "days", "a number"))?),
        None => None,
    };
    views::leases_ending(read, days, chrono::Utc::now()).await
}
