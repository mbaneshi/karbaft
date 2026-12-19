//! `licenses.derive`: recompute the base kit and the families from the
//! stored catalogue, in one transaction. Run it after an import; running it
//! twice changes nothing.

use std::collections::BTreeMap;

use karb_core::sdk::{Audit, Autonomy, Command, CommandError, Ctx, Db, Tx, async_trait, sqlx};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::derive::{Recipe, RecipeItem, derive};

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

    for sql in [
        "DELETE FROM licenses_check",
        "DELETE FROM licenses_family",
        "UPDATE licenses_license_meta SET family_id = NULL",
    ] {
        sqlx::query(sql).execute(&mut *conn).await.map_err(failed)?;
    }
    for c in &derived.checks {
        sqlx::query(
            "INSERT INTO licenses_check (label, answered_by, offline, license_count, is_base_kit)
                 VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&c.label)
        .bind(&c.answered_by)
        .bind(c.offline)
        .bind(c.license_count)
        .bind(c.is_base_kit)
        .execute(&mut *conn)
        .await
        .map_err(failed)?;
    }
    for f in &derived.families {
        sqlx::query("INSERT INTO licenses_family (id, size, sample_title) VALUES (?, ?, ?)")
            .bind(&f.id)
            .bind(f.size)
            .bind(&f.sample_title)
            .execute(&mut *conn)
            .await
            .map_err(failed)?;
    }
    for (license_id, family_id) in &derived.family_of {
        sqlx::query(
            "INSERT INTO licenses_license_meta (license_id, family_id) VALUES (?, ?)
                 ON CONFLICT(license_id) DO UPDATE SET family_id = excluded.family_id",
        )
        .bind(license_id)
        .bind(family_id)
        .execute(&mut *conn)
        .await
        .map_err(failed)?;
    }
    Ok(serde_json::json!({
        "checks": derived.checks.len(),
        "base_kit": derived.checks.iter().filter(|c| c.is_base_kit).count(),
        "families": derived.families.len(),
        "licences_in_families": derived.family_of.len(),
    }))
}
