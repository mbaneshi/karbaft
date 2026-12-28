//! A module's dashboard reads and screens (`karb_core::dashboard`). A read is
//! answered under the caller's own right on its record, by the same check as
//! `/v1/entities/{type}`, and with the same fields: nothing is masked for who
//! may read the record, and nothing at all is read for who may not.

use crate::api::{
    auth::CurrentUser,
    entities::{readable, with_ref_titles},
};
use crate::{app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
};
use karb_core::module::ModuleRegistry;
use karb_core::site::node::Node;
use karb_core::view::{self, ReadDecl, Shape, Writer};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/dashboard", get(dashboard))
        .route("/reads/{name}", get(read))
}

#[derive(Deserialize)]
struct Screen {
    screen: String,
    root: Node,
}

/// At boot, after the server's views: every module's reads and views become
/// known to the view check, then every screen must be a tree it accepts, each
/// name used once. An error stops the boot.
pub(crate) fn register(modules: &ModuleRegistry) -> anyhow::Result<()> {
    let mut names = std::collections::HashSet::new();
    for (module, d) in modules.dashboards() {
        for r in &d.reads {
            let decl = ReadDecl {
                name: r.name,
                label: r.label,
                shape: Shape::Records,
                filters: r.filters,
                fields: &[],
                route: "GET /v1/reads/{name}",
                permission: "signed in; <type>:read of the record",
            };
            view::register_record_read(module, decl)?;
        }
        for json in d.views {
            view::register(module, serde_json::from_str(json)?)?;
        }
    }
    for text in modules.dashboards().flat_map(|(_, d)| d.screens) {
        let s: Screen = serde_json::from_str(text)?;
        let errors = view::check_view(&s.root, Writer::Person);
        anyhow::ensure!(errors.is_empty(), "screen {}: {errors:?}", s.screen);
        anyhow::ensure!(names.insert(s.screen.clone()), "screen {} twice", s.screen);
    }
    Ok(())
}

/// `{screens, reads}`: the documents and, per read, its record and filters.
/// Declarations only: no row is served here.
async fn dashboard(
    State(state): State<AppState>,
    CurrentUser(_): CurrentUser,
) -> Result<Json<Value>, Problem> {
    let screens = state
        .modules
        .dashboards()
        .flat_map(|(_, d)| d.screens.iter().copied())
        .map(serde_json::from_str::<Value>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| Problem::internal(&e.into()))?;
    let reads: Vec<Value> = state
        .modules
        .dashboards()
        .flat_map(|(_, d)| &d.reads)
        .map(|r| json!({"name": r.name, "record": r.record, "filters": r.filters}))
        .collect();
    Ok(Json(json!({"screens": screens, "reads": reads})))
}

#[derive(Deserialize)]
struct ReadQuery {
    q: Option<String>,
    after: Option<String>,
    /// A JSON object: a declared filter and the one value it must have.
    #[serde(rename = "where")]
    where_: Option<String>,
    /// Ask for `count` (what matches now) and `total` (all the read holds).
    count: Option<bool>,
}

fn refused(field: &str) -> Problem {
    Problem::invalid_field(
        field,
        "bind.where",
        "a filter the read declares, with one value",
    )
}

async fn read(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(name): Path<String>,
    Query(p): Query<ReadQuery>,
) -> Result<Json<Value>, Problem> {
    let mut reads = state.modules.dashboards().flat_map(|(_, d)| &d.reads);
    let Some(decl) = reads.find(|r| r.name == name) else {
        return Err(Problem::new(
            StatusCode::NOT_FOUND,
            "read.not_found",
            "no such read",
        ));
    };
    // Who may read the record, before anything about the request is judged.
    let def = readable(&state, &user, decl.record)?;
    let asked: BTreeMap<String, Value> = match &p.where_ {
        None => BTreeMap::new(),
        Some(raw) => serde_json::from_str(raw).map_err(|_| refused("/where"))?,
    };
    let mut find = decl.find.clone();
    for (field, value) in &asked {
        let plain = matches!(value, Value::String(_) | Value::Number(_) | Value::Bool(_));
        if !decl.filters.contains(&field.as_str()) || !plain {
            return Err(refused(&format!("/where/{field}")));
        }
        find = find.eq(field, value.clone());
    }
    let q = p.q.as_deref().filter(|q| !q.trim().is_empty());
    let internal = |e: anyhow::Error| Problem::internal(&e);
    let entities = &state.entities;
    let out = entities
        .find_records(&def, &find, q, p.after.as_deref())
        .await
        .map_err(internal)?;
    let mut out = with_ref_titles(&state, &user, &def, out).await?;
    if p.count == Some(true) {
        let count = entities
            .count_records(&def, &find, q)
            .await
            .map_err(internal)?;
        // Nothing narrows the list: the two numbers are one, counted once.
        out["total"] = if asked.is_empty() && q.is_none() {
            count.into()
        } else {
            entities
                .count_records(&def, &decl.find, None)
                .await
                .map_err(internal)?
                .into()
        };
        out["count"] = count.into();
    }
    Ok(Json(out))
}
