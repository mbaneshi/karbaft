//! E1 experiment (exp/e1-boundary, never merged): runtime-defined types built
//! only on the module SDK. Two compiled entities carry everything:
//! `rt_type` (a type definition, as data) and `rt_record` (a record of a
//! runtime type). Their write hooks typecheck definitions and validate
//! records inside the engine's own transaction, so no caller — UI, API or
//! agent — can bypass them.

pub mod model;

use karb_core::sdk::{Ctx, Entity, Module, ModuleBuilder, SqliteConnection, Value, anyhow, sqlx};
use model::{Known, TypeDef, typecheck_type, validate};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RtType {
    pub name: String,
    /// A `model::TypeDef`, as JSON.
    pub def: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RtRecord {
    pub rtype: String,
    /// Fields of the runtime type.
    pub data: Value,
}

async fn compiled_types(tx: &mut SqliteConnection) -> anyhow::Result<HashSet<String>> {
    let tables: Vec<(String,)> =
        sqlx::query_as("SELECT name FROM sqlite_master WHERE type = 'table'").fetch_all(&mut *tx).await?;
    // `<module>_<type>`: offer every suffix after an underscore as a type name.
    Ok(tables
        .into_iter()
        .flat_map(|(t,)| {
            t.match_indices('_').map(|(i, _)| t[i + 1..].to_owned()).collect::<Vec<_>>()
        })
        .collect())
}

async fn runtime_types(tx: &mut SqliteConnection) -> anyhow::Result<BTreeMap<String, TypeDef>> {
    let rows: Vec<(String,)> = sqlx::query_as("SELECT data FROM rt_rt_type").fetch_all(&mut *tx).await?;
    let mut out = BTreeMap::new();
    for (d,) in rows {
        let t: RtType = serde_json::from_str(&d)?;
        out.insert(t.name.clone(), serde_json::from_value(t.def)?);
    }
    Ok(out)
}

async fn check_type(tx: &mut SqliteConnection, data: &Value) -> anyhow::Result<()> {
    let t: RtType = serde_json::from_value(data.clone())?;
    let def: TypeDef = serde_json::from_value(t.def).map_err(|e| anyhow::anyhow!("definition: {e}"))?;
    anyhow::ensure!(def.name == t.name, "definition name {:?} differs from {:?}", def.name, t.name);
    let compiled = compiled_types(tx).await?;
    let runtime = runtime_types(tx).await?;
    let errors = typecheck_type(&def, &Known { compiled_types: &compiled, runtime_types: &runtime });
    anyhow::ensure!(errors.is_empty(), "type {:?}: {}", def.name, errors.join("; "));
    Ok(())
}

async fn check_record(tx: &mut SqliteConnection, ctx: &Ctx, id: &str, data: &Value) -> anyhow::Result<()> {
    let r: RtRecord = serde_json::from_value(data.clone())?;
    let types = runtime_types(tx).await?;
    let def = types.get(&r.rtype).ok_or_else(|| anyhow::anyhow!("unknown runtime type {:?}", r.rtype))?;
    let mut errors = validate(def, &r.data, &|p| ctx.actor.can(p));
    for f in &def.fields {
        let Some(v) = r.data.get(&f.name).filter(|v| !v.is_null()) else { continue };
        if f.unique {
            let (n,): (i64,) = sqlx::query_as(
                "SELECT count(*) FROM rt_rt_record WHERE id != ?1 AND json_extract(data, '$.rtype') = ?2 \
                 AND json_extract(data, '$.data.' || ?3) = json_extract(?4, '$')",
            )
            .bind(id)
            .bind(&r.rtype)
            .bind(&f.name)
            .bind(v.to_string())
            .fetch_one(&mut *tx)
            .await?;
            if n > 0 {
                errors.push((f.name.clone(), "must be unique".into()));
            }
        }
        if let model::Kind::Ref { target } = &f.kind {
            let found = if types.contains_key(target) {
                let (n,): (i64,) = sqlx::query_as(
                    "SELECT count(*) FROM rt_rt_record WHERE id = ?1 AND json_extract(data, '$.rtype') = ?2",
                )
                .bind(v.as_str().unwrap_or_default())
                .bind(target)
                .fetch_one(&mut *tx)
                .await?;
                n > 0
            } else {
                let tables: Vec<(String,)> =
                    sqlx::query_as("SELECT name FROM sqlite_master WHERE type = 'table' AND name LIKE '%\\_' || ?1 ESCAPE '\\'")
                        .bind(target)
                        .fetch_all(&mut *tx)
                        .await?;
                let mut hit = false;
                for (t,) in tables {
                    let q = format!("SELECT count(*) FROM \"{t}\" WHERE id = ?1");
                    let (n,): (i64,) = sqlx::query_as(sqlx::AssertSqlSafe(q))
                        .bind(v.as_str().unwrap_or_default())
                        .fetch_one(&mut *tx)
                        .await?;
                    hit |= n > 0;
                }
                hit
            };
            if !found {
                errors.push((f.name.clone(), format!("no {target} with this id")));
            }
        }
    }
    anyhow::ensure!(
        errors.is_empty(),
        "{}",
        errors.iter().map(|(f, m)| format!("{f}: {m}")).collect::<Vec<_>>().join("; ")
    );
    Ok(())
}

impl Entity for RtType {
    const TYPE: &'static str = "rt_type";
    const LABEL: &'static str = "نوع";
    const LABEL_PLURAL: &'static str = "انواع";
    const TITLE_FIELD: &'static str = "name";
    const AUDIT_VALUES: &'static [&'static str] = &["name", "def"];

    async fn on_created(tx: &mut SqliteConnection, _: &Ctx, _: &str, data: &Value) -> anyhow::Result<()> {
        check_type(tx, data).await
    }
    async fn on_updated(tx: &mut SqliteConnection, _: &Ctx, _: &str, data: &Value) -> anyhow::Result<()> {
        check_type(tx, data).await
    }
}

impl Entity for RtRecord {
    const TYPE: &'static str = "rt_record";
    const LABEL: &'static str = "رکورد";
    const LABEL_PLURAL: &'static str = "رکوردها";
    const TITLE_FIELD: &'static str = "rtype";

    async fn on_created(tx: &mut SqliteConnection, ctx: &Ctx, id: &str, data: &Value) -> anyhow::Result<()> {
        check_record(tx, ctx, id, data).await
    }
    async fn on_updated(tx: &mut SqliteConnection, ctx: &Ctx, id: &str, data: &Value) -> anyhow::Result<()> {
        check_record(tx, ctx, id, data).await
    }
}

pub struct Rt;

impl Module for Rt {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<RtType>();
        m.entity::<RtRecord>();
    }
}
