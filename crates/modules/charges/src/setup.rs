//! Setting a building up at once: units 1 to N, and tenants with their
//! leases from a pasted table. Either all of it is made or none of it.

use crate::{other, person, refused};
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, FieldErrors, Value, anyhow, async_trait, json, sqlx,
};
use schemars::JsonSchema;
use serde::Deserialize;

/// The most units or leases one run makes.
pub const MAX_ROWS: usize = 500;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UnitsInput {
    pub building: String,
    pub from: u32,
    pub to: u32,
}

pub struct Units {
    pub(crate) db: Db,
}

/// The building's units: (id, label in Latin digits).
async fn units_of(
    tx: &mut karb_core::sdk::Tx,
    building: &str,
) -> Result<Vec<(String, String)>, CommandError> {
    let found: Option<i64> =
        sqlx::query_scalar("SELECT 1 FROM charges_charges_building WHERE id = ?")
            .bind(building)
            .fetch_optional(tx.conn())
            .await
            .map_err(other)?;
    if found.is_none() {
        return Err(CommandError::EntityNotFound);
    }
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT id, json_extract(data, '$.label') FROM charges_charges_unit
         WHERE json_extract(data, '$.building') = ?",
    )
    .bind(building)
    .fetch_all(tx.conn())
    .await
    .map_err(other)?;
    Ok(rows
        .into_iter()
        .map(|(id, label)| (id, plain(&label)))
        .collect())
}

fn plain(label: &str) -> String {
    karb_core::sdk::jalali::latin_digits(label.trim())
}

#[async_trait]
impl Command for Units {
    const NAME: &'static str = "charges.setup.units";
    const DESCRIPTION: &'static str =
        "Add a building's units numbered from one number to another; a number already there stays.";
    const PERMISSION: &'static str = "charges_unit:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = UnitsInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: UnitsInput) -> Result<Value, CommandError> {
        person(ctx)?;
        if input.from == 0 || input.to < input.from || (input.to - input.from) as usize >= MAX_ROWS
        {
            return Err(refused("to", "range", "from 1, at most 500 units"));
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let there = units_of(&mut tx, &input.building).await?;
        let mut added = 0;
        for n in input.from..=input.to {
            let label = n.to_string();
            if there.iter().any(|(_, l)| *l == label) {
                continue;
            }
            tx.create(
                ctx,
                "charges_unit",
                json!({"label": label, "building": input.building, "active": true}),
            )
            .await?;
            added += 1;
        }
        if added > 0 {
            tx.commit().await?;
        }
        Ok(json!({"added": added}))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LeaseRow {
    /// The unit's number or name.
    pub unit: String,
    pub name: String,
    #[serde(default)]
    pub phone: String,
    pub rent_rial: i64,
    /// `YYYY-MM-DD`.
    pub from: String,
    #[serde(default)]
    pub until: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LeasesInput {
    pub building: String,
    pub rows: Vec<LeaseRow>,
}

pub struct Leases {
    pub(crate) db: Db,
}

/// A refusal of row `i`, with the field and code under `/rows/{i}`. The
/// record's own words are left out: they may carry the row's values.
fn in_row(i: usize, e: CommandError) -> CommandError {
    let fields = match e {
        CommandError::Invalid(f) => f,
        CommandError::Other(err) => match err.downcast::<CommandError>() {
            Ok(CommandError::Invalid(f)) => f,
            Ok(e) => return e,
            Err(err) => return CommandError::Other(err),
        },
        e => return e,
    };
    let mut out = FieldErrors::default();
    for (pointer, code) in &fields.codes {
        let field = pointer.rsplit('/').next().unwrap_or("");
        out.insert(
            format!("/rows/{i}/{field}"),
            code.clone(),
            "this row is refused".to_owned(),
        );
    }
    CommandError::Invalid(out)
}

#[async_trait]
impl Command for Leases {
    const NAME: &'static str = "charges.setup.leases";
    const DESCRIPTION: &'static str = "Add tenants and their leases to a building's units, one row \
         each; a refused row stops the whole run.";
    const PERMISSION: &'static str = "charges_lease:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = LeasesInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: LeasesInput) -> Result<Value, CommandError> {
        karb_core::sdk::ensure_rial(self.db.read().await?.conn()).await?;
        person(ctx)?;
        if input.rows.is_empty() || input.rows.len() > MAX_ROWS {
            return Err(refused("rows", "range", "1 to 500 rows"));
        }
        let mut tx = self.db.write(Self::NAME).await?;
        let units = units_of(&mut tx, &input.building).await?;
        for (i, row) in input.rows.iter().enumerate() {
            let at =
                |field: &str, code: &str| in_row(i, refused(field, code, "this row is refused"));
            let label = plain(&row.unit);
            let Some((unit, _)) = units.iter().find(|(_, l)| *l == label) else {
                return Err(at("unit", "no_unit"));
            };
            if crate::real_day(&row.from).is_none() {
                return Err(at("from", "date"));
            }
            let phone = row.phone.trim();
            let (tenant, _) = tx
                .create(
                    ctx,
                    "charges_tenant",
                    json!({
                        "name": row.name.trim(),
                        "phone": (!phone.is_empty()).then_some(phone),
                    }),
                )
                .await
                .map_err(|e| in_row(i, e))?;
            let until = row.until.trim();
            tx.create(
                ctx,
                "charges_lease",
                json!({
                    "unit": unit,
                    "tenant": tenant,
                    "from": row.from,
                    "until": (!until.is_empty()).then_some(until),
                    "rent_rial": row.rent_rial,
                }),
            )
            .await
            .map_err(|e| in_row(i, e))?;
        }
        let added = input.rows.len();
        tx.commit()
            .await
            .map_err(|e| CommandError::Other(anyhow::anyhow!("the rows were not saved: {e}")))?;
        Ok(json!({"added": added}))
    }
}
