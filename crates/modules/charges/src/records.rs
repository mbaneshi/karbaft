//! The records: building, unit, tenant, lease. A tenant's name and phone are
//! personal data: never written to the event log or the record of an alert.

use crate::{other, person, refused};
use karb_core::sdk::{
    ActorKind, Audit, Autonomy, Command, CommandError, Ctx, Db, Entity, JobDecl, Lane, RecordHook,
    SqliteConnection, Value, anyhow, async_trait, sqlx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Two years after a lease ends, when nothing is owed, the name and phone go.
pub const RETENTION_DAYS: i64 = 730;
/// What stands in a name's place once erased.
pub const ERASED: &str = "مستأجر حذف‌شده";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["title", "note"],
    "x-icon" = "squares",
    "x-section" = "audience",
    "x-description" = "ساختمانی که اجاره و شارژ آن را می‌گیرید."
))]
pub struct Building {
    #[schemars(length(min = 1, max = 80), extend("x-label" = "نام ساختمان", "x-widget" = "text"))]
    pub title: String,
    /// How to pay, and anything else said to tenants.
    #[serde(default)]
    #[schemars(
        length(max = 300),
        extend("x-label" = "شیوهٔ پرداخت (در پیام یادآوری می‌آید)", "x-widget" = "textarea")
    )]
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["label", "building", "area", "active"],
    "x-icon" = "squares",
    "x-section" = "audience",
    "x-description" = "واحدهای ساختمان."
))]
pub struct Unit {
    #[schemars(length(min = 1, max = 40), extend("x-label" = "شماره یا نام واحد", "x-widget" = "text"))]
    pub label: String,
    #[schemars(extend("x-label" = "ساختمان", "x-ref" = "charges_building"))]
    pub building: String,
    #[serde(default)]
    #[schemars(range(min = 0, max = 100_000), extend("x-label" = "متراژ (متر مربع)"))]
    pub area: f64,
    #[serde(default)]
    #[schemars(extend("x-label" = "فعال است"))]
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["name", "phone", "unit", "from", "until"],
    "x-icon" = "envelope",
    "x-section" = "audience",
    "x-description" = "مستأجران. نام و شمارهٔ آن‌ها دادهٔ شخصی است."
))]
pub struct Tenant {
    #[schemars(length(min = 1, max = 80), extend("x-label" = "نام", "x-widget" = "text"))]
    pub name: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "موبایل", "x-widget" = "text", "x-type" = "phone"))]
    pub phone: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "واحد", "x-ref" = "charges_unit"))]
    pub unit: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "از تاریخ", "x-widget" = "date"))]
    pub from: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "تا تاریخ", "x-widget" = "date"))]
    pub until: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["unit", "tenant", "from", "until", "rent_rial", "deposit_rial", "pay_day"],
    "x-icon" = "squares",
    "x-section" = "audience",
    "x-description" = "قراردادهای اجاره. اجارهٔ هر ماه از روی قرارداد ثبت می‌شود."
))]
pub struct Lease {
    #[serde(default)]
    #[schemars(extend("x-label" = "قرارداد", "x-widget" = "text", "x-hidden" = true))]
    pub title: String,
    #[schemars(extend("x-label" = "واحد", "x-ref" = "charges_unit"))]
    pub unit: String,
    #[schemars(extend("x-label" = "مستأجر", "x-ref" = "charges_tenant"))]
    pub tenant: String,
    #[schemars(extend("x-label" = "آغاز", "x-widget" = "date"))]
    pub from: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "پایان", "x-widget" = "date"))]
    pub until: Option<String>,
    #[schemars(range(min = 0, max = 1_000_000_000_000_000_i64), extend("x-label" = "اجارهٔ ماهانه (ریال)"))]
    pub rent_rial: i64,
    #[serde(default)]
    #[schemars(range(min = 0, max = 1_000_000_000_000_000_i64), extend("x-label" = "ودیعه (ریال)"))]
    pub deposit_rial: i64,
    #[serde(default)]
    #[schemars(range(min = 0, max = 31), extend("x-label" = "روز پرداخت در ماه"))]
    pub pay_day: u32,
}

fn day(data: &Value, key: &str) -> Option<Result<chrono::NaiveDate, ()>> {
    let text = data[key].as_str().filter(|t| !t.is_empty())?;
    Some(crate::real_day(text).ok_or(()))
}

/// `from` and `until` are days, in that order.
fn check_dates(data: &Value) -> Vec<(String, String)> {
    let (from, until) = (day(data, "from"), day(data, "until"));
    let mut out = vec![];
    for (key, v) in [("from", &from), ("until", &until)] {
        if matches!(v, Some(Err(()))) {
            out.push((format!("/{key}"), "date".to_owned()));
        }
    }
    if let (Some(Ok(a)), Some(Ok(b))) = (from, until)
        && b < a
    {
        out.push(("/until".to_owned(), "before_from".to_owned()));
    }
    out
}

/// A unit has one lease at a time: no two of its leases share a day.
async fn one_at_a_time(tx: &mut SqliteConnection, id: &str, data: &Value) -> anyhow::Result<()> {
    let overlapping: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM charges_charges_lease
         WHERE id <> ?1 AND json_extract(data, '$.unit') = ?2
           AND json_extract(data, '$.from') <= coalesce(nullif(?4, ''), '9999-12-31')
           AND coalesce(nullif(json_extract(data, '$.until'), ''), '9999-12-31') >= ?3",
    )
    .bind(id)
    .bind(data["unit"].as_str())
    .bind(data["from"].as_str())
    .bind(data["until"].as_str().unwrap_or(""))
    .fetch_one(tx)
    .await?;
    if overlapping > 0 {
        return Err(anyhow::Error::new(refused(
            "from",
            "overlap",
            "the unit has another lease in these days",
        )));
    }
    Ok(())
}

/// A unit or a lease that has money lines stays: the account would lose it.
async fn keeps_its_lines(tx: &mut SqliteConnection, column: &str, id: &str) -> anyhow::Result<()> {
    let sql = match column {
        "unit" => "SELECT COUNT(*) FROM charges_line WHERE unit_id = ?",
        _ => "SELECT COUNT(*) FROM charges_line WHERE lease_id = ?",
    };
    let lines: i64 = sqlx::query_scalar(sql).bind(id).fetch_one(tx).await?;
    if lines > 0 {
        return Err(anyhow::Error::new(refused(
            "id",
            "has_money",
            "it has money lines; it stays",
        )));
    }
    Ok(())
}

/// A unit that has money lines or is in a posted month keeps its building:
/// the month's figures and its one-run-a-month rule go by building.
async fn keeps_its_building(
    tx: &mut SqliteConnection,
    id: &str,
    data: &Value,
) -> anyhow::Result<()> {
    let elsewhere: i64 = sqlx::query_scalar(
        "SELECT (SELECT COUNT(*) FROM charges_line
                 WHERE unit_id = ?1 AND building_id <> ?2)
              + (SELECT COUNT(*) FROM charges_run r, json_each(r.items) i
                 WHERE r.building_id <> ?2 AND json_extract(i.value, '$.unit') = ?1)",
    )
    .bind(id)
    .bind(data["building"].as_str())
    .fetch_one(tx)
    .await?;
    if elsewhere > 0 {
        return Err(anyhow::Error::new(refused(
            "building",
            "has_money",
            "it has money in this building; it stays",
        )));
    }
    Ok(())
}

/// Once a lease has money lines its tenant and unit are fixed: end it and
/// make a new one.
async fn keeps_its_parties(
    tx: &mut SqliteConnection,
    id: &str,
    data: &Value,
) -> anyhow::Result<()> {
    let moved: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM charges_line
         WHERE lease_id = ?1 AND (unit_id <> ?2 OR tenant_id <> ?3)",
    )
    .bind(id)
    .bind(data["unit"].as_str())
    .bind(data["tenant"].as_str())
    .fetch_one(tx)
    .await?;
    if moved > 0 {
        return Err(anyhow::Error::new(refused(
            "tenant",
            "fixed",
            "the lease has money lines; end it and make a new one",
        )));
    }
    Ok(())
}

impl Entity for Building {
    const TYPE: &'static str = "charges_building";
    const LABEL: &'static str = "ساختمان";
    const LABEL_PLURAL: &'static str = "ساختمان‌ها";
    const TITLE_FIELD: &'static str = "title";
    const AUDIT_VALUES: &'static [&'static str] = &["title"];
}

impl Entity for Unit {
    const TYPE: &'static str = "charges_unit";
    const LABEL: &'static str = "واحد";
    const LABEL_PLURAL: &'static str = "واحدها";
    const TITLE_FIELD: &'static str = "label";
    const AUDIT_VALUES: &'static [&'static str] = &["label", "building", "area", "active"];

    async fn on_updated(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        keeps_its_building(tx, id, data).await
    }

    async fn on_deleted(tx: &mut SqliteConnection, _ctx: &Ctx, id: &str) -> anyhow::Result<()> {
        keeps_its_lines(tx, "unit", id).await
    }
}

impl Entity for Tenant {
    const TYPE: &'static str = "charges_tenant";
    const LABEL: &'static str = "مستأجر";
    const LABEL_PLURAL: &'static str = "مستأجران";
    const TITLE_FIELD: &'static str = "name";
    /// Name and phone are personal: masked (K6).
    const AUDIT_VALUES: &'static [&'static str] = &["unit", "from", "until"];

    fn check(data: &Value) -> Vec<(String, String)> {
        check_dates(data)
    }
}

impl Entity for Lease {
    const TYPE: &'static str = "charges_lease";
    const LABEL: &'static str = "قرارداد";
    const LABEL_PLURAL: &'static str = "قراردادهای اجاره";
    const TITLE_FIELD: &'static str = "title";
    const AUDIT_VALUES: &'static [&'static str] = &[
        "unit",
        "tenant",
        "from",
        "until",
        "rent_rial",
        "deposit_rial",
        "pay_day",
    ];

    /// A lease always says when it began: without a day it would count as in
    /// force for every month.
    fn check(data: &Value) -> Vec<(String, String)> {
        let mut out = check_dates(data);
        if data["from"].as_str().is_none_or(str::is_empty) {
            out.push(("/from".to_owned(), "date".to_owned()));
        }
        out
    }

    /// The list shows the unit, never a person.
    async fn fill(
        hook: &mut RecordHook<'_>,
        _ctx: &Ctx,
        before: Option<&Value>,
        data: &mut Value,
    ) -> anyhow::Result<()> {
        if before.is_none() {
            let unit = data["unit"].as_str().unwrap_or_default();
            let found = hook.records().get(Unit::TYPE, unit).await?;
            let label = found.as_ref().and_then(|u| u["data"]["label"].as_str());
            data["title"] = Value::from(label.unwrap_or_default());
        }
        Ok(())
    }

    async fn on_created(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        one_at_a_time(tx, id, data).await
    }

    async fn on_updated(
        tx: &mut SqliteConnection,
        _ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        keeps_its_parties(tx, id, data).await?;
        one_at_a_time(tx, id, data).await
    }

    async fn on_deleted(tx: &mut SqliteConnection, _ctx: &Ctx, id: &str) -> anyhow::Result<()> {
        keeps_its_lines(tx, "lease", id).await
    }
}

/// Puts [`ERASED`] in the name's place and drops the phone, on the given
/// transaction. The row stays, so leases and money lines still point at it.
async fn blank(
    tx: &mut karb_core::sdk::Tx,
    ctx: &Ctx,
    id: &str,
    event: &str,
) -> Result<(), CommandError> {
    let row: Option<(String, i64)> =
        sqlx::query_as("SELECT data, version FROM charges_charges_tenant WHERE id = ?")
            .bind(id)
            .fetch_optional(tx.conn())
            .await
            .map_err(other)?;
    let Some((data, version)) = row else {
        return Err(CommandError::EntityNotFound);
    };
    let mut data: Value = serde_json::from_str(&data).map_err(anyhow::Error::from)?;
    data["name"] = Value::from(ERASED);
    data["phone"] = Value::Null;
    tx.update(ctx, Tenant::TYPE, id, data, version).await?;
    // What a person typed on their money lines may name them; the database
    // allows this blanking and no other change to a line.
    sqlx::query(
        "UPDATE charges_line SET tracking = '',
             title = CASE WHEN kind = 'reversal' OR (kind = 'charge' AND run_id IS NULL)
                          THEN ?2 ELSE title END
         WHERE tenant_id = ?1",
    )
    .bind(id)
    .bind(crate::ledger::BLANKED)
    .execute(tx.conn())
    .await
    .map_err(other)?;
    tx.audit(
        ctx,
        Audit {
            entity_type: Tenant::TYPE,
            entity_id: id,
            event,
            changed: &["name", "phone"],
        },
    )
    .await
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EraseInput {
    pub tenant: String,
}

pub struct EraseTenant {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for EraseTenant {
    const NAME: &'static str = "charges.tenant.erase";
    const DESCRIPTION: &'static str = "Blank a tenant's name and phone in the tenant's record, and the typed text on their money \
         lines. Their leases and amounts stay.";
    const PERMISSION: &'static str = "charges_tenant:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = EraseInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: EraseInput) -> Result<Value, CommandError> {
        person(ctx)?;
        let mut tx = self.db.write(Self::NAME).await?;
        blank(&mut tx, ctx, &input.tenant, "charges_tenant.erased").await?;
        tx.commit().await?;
        Ok(karb_core::sdk::json!({"erased": true}))
    }
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
pub struct RetentionInput {}

pub struct Retention {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Retention {
    const NAME: &'static str = "charges.retention";
    const DESCRIPTION: &'static str = "Blank the name and phone in the record of tenants whose last \
         lease ended (or, with no lease, who were recorded) more than two years ago and who owe \
         nothing.";
    const PERMISSION: &'static str = "charges_tenant:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = RetentionInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _input: RetentionInput) -> Result<Value, CommandError> {
        if ctx.actor.kind == ActorKind::Visitor {
            return Err(CommandError::Forbidden {
                reason: "not for visitors".into(),
            });
        }
        let cutoff = (ctx.clock.now() - chrono::Duration::days(RETENTION_DAYS))
            .date_naive()
            .to_string();
        let mut tx = self.db.write(Self::NAME).await?;
        // The last day anything of theirs ran to; a lease with no end keeps.
        let due: Vec<String> = sqlx::query_scalar(
            "SELECT t.id FROM charges_charges_tenant t
             LEFT JOIN charges_charges_lease l ON json_extract(l.data, '$.tenant') = t.id
             WHERE json_extract(t.data, '$.name') <> ?2
             GROUP BY t.id
             HAVING MAX(CASE
                       WHEN l.id IS NULL THEN
                           coalesce(nullif(json_extract(t.data, '$.until'), ''), t.created_at)
                       ELSE coalesce(nullif(json_extract(l.data, '$.until'), ''), '9999-12-31')
                    END) < ?1
                AND coalesce((SELECT SUM(amount_rial) FROM charges_line
                              WHERE tenant_id = t.id), 0) = 0
             LIMIT 500",
        )
        .bind(cutoff)
        .bind(ERASED)
        .fetch_all(tx.conn())
        .await
        .map_err(other)?;
        for id in &due {
            blank(&mut tx, ctx, id, "charges_tenant.retention").await?;
        }
        tx.commit().await?;
        Ok(karb_core::sdk::json!({"erased": due.len()}))
    }
}

pub(crate) fn retention_job() -> JobDecl {
    JobDecl {
        name: "charges.retention",
        command: Retention::NAME,
        every: std::time::Duration::from_secs(24 * 3_600),
        lane: Lane::Default,
        perms: &["charges_tenant:system", "charges_tenant:write"],
    }
}
