//! What a dashboard page may read by name, each with the right its command
//! asks (`views.rs`). A page's filters come as text.

use crate::{refused, views};
use karb_core::sdk::{CommandError, ModuleBuilder, NamedRead, Read, Value, anyhow, json};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

const RIGHT: &str = "charges_ledger:read";

/// The kinds of a money line, as `charges_line` takes them.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = ["اجاره", "شارژ", "پرداخت", "برگشت"]))]
enum Kind {
    Rent,
    Charge,
    Payment,
    Reversal,
}

/// What an expense was for: `ledger::CATEGORIES`.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = [
    "نظافت", "قبض‌های مشترک", "آسانسور", "تعمیر", "بیمه", "دیگر"
]))]
enum Category {
    Cleaning,
    Utilities,
    Lift,
    Repair,
    Insurance,
    Other,
}

/// A building's month, and what is owed over all months.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Month {
    #[schemars(extend("x-label" = "ماه", "x-month" = true))]
    month: String,
    #[schemars(extend("x-label" = "ثبت شده"))]
    posted: bool,
    #[schemars(extend("x-label" = "باید برسد", "x-money" = true))]
    expected_rial: i64,
    #[schemars(extend("x-label" = "رسیده", "x-money" = true))]
    received_rial: i64,
    #[schemars(extend("x-label" = "مانده، همهٔ ماه‌ها", "x-money" = true))]
    owed_rial: i64,
}

/// A lease that owes.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Owing {
    #[schemars(extend("x-label" = "قرارداد"))]
    lease: String,
    #[schemars(extend("x-label" = "شناسهٔ واحد"))]
    unit: String,
    #[schemars(extend("x-label" = "واحد"))]
    unit_label: String,
    #[schemars(extend("x-label" = "مستأجر"))]
    tenant_name: String,
    #[schemars(extend("x-label" = "موبایل دارد"))]
    has_phone: bool,
    #[schemars(extend("x-label" = "مانده", "x-money" = true))]
    owed_rial: i64,
    #[schemars(extend("x-label" = "آخرین یادآوری", "x-widget" = "datetime"))]
    reminded_at: Option<String>,
}

/// What a unit's lines come to.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Account {
    #[schemars(extend("x-label" = "مانده", "x-money" = true))]
    balance_rial: i64,
}

/// One money line of a unit.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Line {
    #[schemars(extend("x-label" = "شمارهٔ ردیف"))]
    id: i64,
    #[schemars(extend("x-label" = "نوع"))]
    kind: Kind,
    #[schemars(extend("x-label" = "قرارداد"))]
    lease: String,
    #[schemars(extend("x-label" = "ماه", "x-month" = true))]
    month: String,
    #[schemars(extend("x-label" = "مبلغ", "x-money" = true))]
    amount_rial: i64,
    #[schemars(extend("x-label" = "شرح"))]
    title: String,
    #[schemars(extend("x-label" = "روز پرداخت", "x-widget" = "date"))]
    paid_on: String,
    #[schemars(extend("x-label" = "شمارهٔ پیگیری"))]
    tracking: String,
    #[schemars(extend("x-label" = "برگشتِ ردیف"))]
    reverses: Option<i64>,
    #[schemars(extend("x-label" = "برگشت خورده"))]
    reversed: bool,
}

/// What the expenses come to.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Sum {
    #[schemars(extend("x-label" = "جمع", "x-money" = true))]
    total_rial: i64,
}

/// One expense of a building.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Expense {
    #[schemars(extend("x-label" = "شمارهٔ ردیف"))]
    id: i64,
    #[schemars(extend("x-label" = "نوع"))]
    category: Category,
    #[schemars(extend("x-label" = "شرح"))]
    title: String,
    #[schemars(extend("x-label" = "مبلغ", "x-money" = true))]
    amount_rial: i64,
    #[schemars(extend("x-label" = "روز هزینه", "x-widget" = "date"))]
    spent_on: String,
    #[schemars(extend("x-label" = "برگشتِ ردیف"))]
    reverses: Option<i64>,
    #[schemars(extend("x-label" = "برگشت خورده"))]
    reversed: bool,
}

/// A lease that ends soon.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Ending {
    #[schemars(extend("x-label" = "قرارداد"))]
    lease: String,
    #[schemars(extend("x-label" = "واحد"))]
    unit_label: String,
    #[schemars(extend("x-label" = "مستأجر"))]
    tenant_name: String,
    #[schemars(extend("x-label" = "پایان", "x-widget" = "date"))]
    until: String,
}

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.named_read(
        NamedRead::new("charges.month")
            .value("month")
            .of::<Month>()
            .rows("owing")
            .of::<Owing>()
            .narrow_by(&["building", "month"])
            .screen("شارژ یک ماه", RIGHT)
            .load(|read, asked| Box::pin(month(read, asked))),
    );
    m.named_read(
        NamedRead::new("charges.unit_account")
            .value("account")
            .of::<Account>()
            .rows("lines")
            .of::<Line>()
            .narrow_by(&["unit"])
            .screen("حساب یک واحد", RIGHT)
            .load(|read, asked| Box::pin(unit_account(read, asked))),
    );
    m.named_read(
        NamedRead::new("charges.expenses")
            .value("sum")
            .of::<Sum>()
            .rows("expenses")
            .of::<Expense>()
            .narrow_by(&["building", "month"])
            .screen("هزینه‌های ساختمان", RIGHT)
            .load(|read, asked| Box::pin(expenses(read, asked))),
    );
    m.named_read(
        NamedRead::new("charges.leases_ending")
            .rows("leases")
            .of::<Ending>()
            .narrow_by(&["days"])
            .screen("اجاره‌های رو به پایان", RIGHT)
            .load(|read, asked| Box::pin(leases_ending(read, asked))),
    );
}

/// `answer` as `T`, the type its part is declared `of`: what that lacks is left
/// out, what it has must be there.
fn filled<T: Serialize + DeserializeOwned>(answer: &Value) -> Result<Value, CommandError> {
    let typed = T::deserialize(answer).map_err(anyhow::Error::from)?;
    Ok(serde_json::to_value(typed).map_err(anyhow::Error::from)?)
}

/// A filter without which there is nothing to answer.
fn needed<'a>(asked: &'a Value, field: &str) -> Result<&'a str, CommandError> {
    let given = asked[field].as_str().filter(|s| !s.is_empty());
    given.ok_or_else(|| refused(field, "required", "say which"))
}

async fn month(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let (building, month) = (needed(&asked, "building")?, needed(&asked, "month")?);
    let all = views::month_view(read, building, month).await?;
    let owing = filled::<Vec<Owing>>(&all["owing"])?;
    Ok(json!({"month": filled::<Month>(&all)?, "owing": owing}))
}

async fn unit_account(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let all = views::account(read, needed(&asked, "unit")?).await?;
    let lines = filled::<Vec<Line>>(&all["lines"])?;
    Ok(json!({"account": filled::<Account>(&all)?, "lines": lines}))
}

async fn expenses(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let month = asked["month"].as_str().filter(|m| !m.is_empty());
    let all = views::expenses(read, needed(&asked, "building")?, month).await?;
    let expenses = filled::<Vec<Expense>>(&all["expenses"])?;
    Ok(json!({"sum": filled::<Sum>(&all)?, "expenses": expenses}))
}

async fn leases_ending(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let days = match asked["days"].as_str().filter(|d| !d.is_empty()) {
        Some(d) => Some(d.parse().map_err(|_| refused("days", "days", "a number"))?),
        None => None,
    };
    let all = views::leases_ending(read, days, chrono::Utc::now()).await?;
    Ok(json!({"leases": filled::<Vec<Ending>>(&all["leases"])?}))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choices<T: JsonSchema>() -> Vec<String> {
        let schema = serde_json::to_value(schemars::schema_for!(T)).unwrap();
        let names = schema["enum"].as_array().unwrap();
        assert_eq!(names.len(), schema["x-labels"].as_array().unwrap().len());
        let text = |v: &Value| v.as_str().unwrap().to_owned();
        names.iter().map(text).collect()
    }

    /// A line or an expense of a kind this file does not know would fail the
    /// whole page.
    #[test]
    fn the_kinds_and_categories_are_the_ledgers() {
        assert_eq!(choices::<Category>(), crate::ledger::CATEGORIES);
        let kinds: Vec<String> = choices::<Kind>().iter().map(|k| format!("'{k}'")).collect();
        let check = format!("CHECK (kind IN ({}))", kinds.join(", "));
        assert!(crate::ledger::SETUP.contains(&check), "{check}");
    }
}
