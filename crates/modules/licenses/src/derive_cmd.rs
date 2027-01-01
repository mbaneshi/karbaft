//! `licenses.derive`: recompute the base kit and the families from the
//! stored catalogue, in one transaction. Run it after an import; running it
//! twice changes nothing.

use std::collections::{BTreeMap, BTreeSet};

use karb_core::sdk::{
    Audit, Autonomy, Command, CommandError, Ctx, Db, Find, SideTable, Tx, Value, async_trait, json,
    sqlx,
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::derive::{Recipe, RecipeItem, derive};
use crate::tables;

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeriveInput {}

pub struct Derive {
    pub(crate) db: Db,
}

fn failed(e: sqlx::Error) -> CommandError {
    CommandError::Other(e.into())
}

type LicenceRow = (String, String, Option<String>);
type ItemRow = (String, String, String, Option<String>, Option<String>);

#[async_trait]
impl Command for Derive {
    const NAME: &'static str = "licenses.derive";
    const DESCRIPTION: &'static str = "Recompute the base kit (checks most licences ask for) and the licence families (licences with the same requirements) from the stored catalogue. Run it after an import.";
    const PERMISSION: &'static str = "licenses:manage";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = DeriveInput;
    type Output = serde_json::Value;

    async fn execute(&self, ctx: &Ctx, _input: DeriveInput) -> Result<Self::Output, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;
        let out = run(&mut tx).await?;
        tx.audit(
            ctx,
            Audit {
                entity_type: "licenses_license",
                entity_id: "derive",
                event: "licenses_license.derived",
                changed: &["checks", "families"],
            },
        )
        .await?;
        tx.commit().await?;
        Ok(out)
    }
}

/// Recomputes and stores the derived tables inside the caller's transaction
/// (the caller audits and commits). Shared by `licenses.derive` and by
/// `licenses.import` when its input says `derive: true`.
pub(crate) async fn run(tx: &mut Tx) -> Result<serde_json::Value, CommandError> {
    let conn = tx.conn();
    let licences: Vec<LicenceRow> =
        sqlx::query_as("SELECT id, title, guide FROM licenses_license ORDER BY id")
            .fetch_all(&mut *conn)
            .await
            .map_err(failed)?;
    let item_rows: Vec<ItemRow> = sqlx::query_as(
        "SELECT i.license_id, i.kind, i.label, m.answered_by, m.mode
             FROM licenses_item i
             LEFT JOIN licenses_item_meta m
               ON m.license_id = i.license_id AND m.kind = i.kind AND m.seq = i.seq
             ORDER BY i.license_id, i.kind, i.seq",
    )
    .fetch_all(&mut *conn)
    .await
    .map_err(failed)?;
    let mut items: BTreeMap<String, Vec<RecipeItem>> = BTreeMap::new();
    for (license_id, kind, label, answered_by, mode) in item_rows {
        items.entry(license_id).or_default().push(RecipeItem {
            kind,
            label,
            answered_by,
            mode,
        });
    }
    let recipes: Vec<Recipe> = licences
        .into_iter()
        .map(|(id, title, guide)| Recipe {
            has_guide: guide.as_deref().is_some_and(|g| !g.trim().is_empty()),
            items: items.remove(&id).unwrap_or_default(),
            id,
            title,
        })
        .collect();
    let derived = derive(&recipes);

    // No table is emptied: what is gone goes, and every row that stays is
    // written again, mostly with the values it has.
    let [check, family, meta] = [tables::check(), tables::family(), tables::license_meta()];
    let labels: BTreeSet<&str> = derived.checks.iter().map(|c| c.label.as_str()).collect();
    drop_gone(tx, &check, "label", &labels).await?;
    for c in &derived.checks {
        let row = [
            ("answered_by", json!(c.answered_by)),
            ("offline", json!(c.offline)),
            ("license_count", json!(c.license_count)),
            ("is_base_kit", json!(c.is_base_kit)),
        ];
        if !tx.add_row(&check, &c.label, &row).await? {
            tx.set_row(&check, &c.label, &row).await?;
        }
    }
    let ids: BTreeSet<&str> = derived.families.iter().map(|f| f.id.as_str()).collect();
    drop_gone(tx, &family, "id", &ids).await?;
    for f in &derived.families {
        let row = [
            ("size", json!(f.size)),
            ("sample_title", json!(f.sample_title)),
        ];
        if !tx.add_row(&family, &f.id, &row).await? {
            tx.set_row(&family, &f.id, &row).await?;
        }
    }
    for row in tx.rows(&meta, &Find::all()).await? {
        let id = row["license_id"].as_str().unwrap_or_default();
        if !row["family_id"].is_null() && !derived.family_of.contains_key(id) {
            tx.set_row(&meta, id, &[("family_id", Value::Null)]).await?;
        }
    }
    for (license_id, family_id) in &derived.family_of {
        let of_family = ("family_id", json!(family_id));
        if !tx
            .set_row(&meta, license_id, std::slice::from_ref(&of_family))
            .await?
        {
            // A licence with no receiver types has no row yet.
            let row = [
                ("for_person", json!(false)),
                ("for_company", json!(false)),
                ("for_foreign", json!(false)),
                of_family,
            ];
            tx.add_row(&meta, license_id, &row).await?;
        }
    }
    Ok(serde_json::json!({
        "checks": derived.checks.len(),
        "base_kit": derived.checks.iter().filter(|c| c.is_base_kit).count(),
        "families": derived.families.len(),
        "licences_in_families": derived.family_of.len(),
    }))
}

/// Takes away the rows of `table` whose `key` is not among `kept`.
async fn drop_gone(
    tx: &mut Tx,
    table: &SideTable,
    key: &'static str,
    kept: &BTreeSet<&str>,
) -> Result<(), CommandError> {
    for row in tx.rows(table, &Find::all()).await? {
        let id = row[key].as_str().unwrap_or_default();
        if !kept.contains(id) {
            tx.drop_rows(table, &Find::all().eq(key, id.to_owned()))
                .await?;
        }
    }
    Ok(())
}
