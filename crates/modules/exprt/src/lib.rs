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
    // ---- E1 extension: prefetch what predicates may look at, then evaluate purely.
    let today = ctx.clock.now().to_string()[..10].to_owned();
    let mut env = model::Env { actor_id: Some(&ctx.actor.sub), today: Some(&today), ..Default::default() };
    let (mut via, mut ex) = (Vec::new(), Vec::new());
    for c in &def.constraints {
        match c {
            model::Constraint::RequiredWhen { when, .. } | model::Constraint::Deny { when, .. } => {
                model::lookups(when, &mut via, &mut ex)
            }
            model::Constraint::MaxCount { when: Some(w), .. } => model::lookups(w, &mut via, &mut ex),
            _ => {}
        }
    }
    for field in via {
        if let Some(rid) = r.data.get(field).and_then(Value::as_str) {
            let row: Option<(String,)> = sqlx::query_as("SELECT data FROM rt_rt_record WHERE id = ?1")
                .bind(rid)
                .fetch_optional(&mut *tx)
                .await?;
            if let Some((d,)) = row {
                let rec: RtRecord = serde_json::from_str(&d)?;
                env.related.insert(field.to_owned(), rec.data);
            }
        }
    }
    for node in ex {
        let model::Pred::Exists { rtype, link, equals, pred } = node else { continue };
        let key = r.data.get(equals).cloned().unwrap_or(Value::Null);
        let rows: Vec<(String,)> = sqlx::query_as(
            "SELECT data FROM rt_rt_record WHERE json_extract(data, '$.rtype') = ?1 \
             AND json_extract(data, '$.data.' || ?2) = json_extract(?3, '$')",
        )
        .bind(rtype)
        .bind(link)
        .bind(key.to_string())
        .fetch_all(&mut *tx)
        .await?;
        let hit = rows.iter().any(|(d,)| {
            serde_json::from_str::<RtRecord>(d).is_ok_and(|rec| {
                pred.as_ref().is_none_or(|q| model::eval_env(q, &rec.data, &model::Env { today: Some(&today), ..Default::default() }))
            })
        });
        env.exists.insert(model::exists_key(node), hit);
    }
    let mut errors = model::validate_env(def, &r.data, &|p| ctx.actor.can(p), &env);
    for c in &def.constraints {
        match c {
            model::Constraint::UniqueTogether { fields } => {
                let others = same_group(tx, id, &r, fields).await?;
                if !others.is_empty() {
                    errors.push((fields.join("+"), "must be unique together".into()));
                }
            }
            model::Constraint::MaxCount { group, when, max, message } => {
                let mut n = same_group(tx, id, &r, group)
                    .await?
                    .iter()
                    .filter(|d| when.as_ref().is_none_or(|w| model::eval_env(w, d, &model::Env { today: Some(&today), ..Default::default() })))
                    .count() as i64;
                if when.as_ref().is_none_or(|w| model::eval_env(w, &r.data, &env)) {
                    n += 1;
                }
                if n > *max {
                    errors.push(("".into(), message.clone()));
                }
            }
            _ => {}
        }
    }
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

/// Other records of the same runtime type whose `fields` equal this one's.
async fn same_group(tx: &mut SqliteConnection, id: &str, r: &RtRecord, fields: &[String]) -> anyhow::Result<Vec<Value>> {
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT id, data FROM rt_rt_record WHERE json_extract(data, '$.rtype') = ?1")
            .bind(&r.rtype)
            .fetch_all(&mut *tx)
            .await?;
    Ok(rows
        .into_iter()
        .filter(|(rid, _)| rid != id)
        .filter_map(|(_, d)| serde_json::from_str::<RtRecord>(&d).ok().map(|x| x.data))
        .filter(|d| fields.iter().all(|f| d.get(f) == r.data.get(f)))
        .collect())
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
