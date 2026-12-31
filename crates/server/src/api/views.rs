//! The dashboard's views (UI primitives stage 6b-1, ADR 0047): their
//! Definitions and reads, and the public sources a view may repeat, read by
//! a signed-in person. Descriptions only: no row value is served here
//! except a public source's items, which any visitor of the site sees.

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderName, StatusCode, header::CACHE_CONTROL},
    routing::get,
};
use karb_core::auth::ActorKind;
use karb_core::command::FieldErrors;
use karb_core::policy::Decision;
use karb_core::site::source::{self, Bind};
use karb_core::view;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/views", get(list))
        .route("/reads/{name}", get(screen_read))
        .route("/sources/{name}", get(items))
}

/// `{views, reads}`: every view Definition and every dashboard read; a
/// module's also says how each field of its `parts` is shown.
async fn list(State(state): State<AppState>, CurrentUser(_): CurrentUser) -> Json<Value> {
    let mut reads = view::reads_json();
    for screen in state.modules.screen_reads().screens() {
        for read in reads.iter_mut().filter(|r| r["name"] == screen.name) {
            read["parts"] = screen.parts.clone();
        }
    }
    Json(json!({"views": view::views_json(), "reads": reads}))
}

/// A module's dashboard read (`NamedRead::screen`): signed in, the name, the
/// module on, the person's right, then the load.
async fn screen_read(
    State(state): State<AppState>,
    CurrentUser(actor): CurrentUser,
    Path(name): Path<String>,
    Query(query): Query<BTreeMap<String, String>>,
) -> Result<([(HeaderName, &'static str); 1], Json<Value>), Problem> {
    let found = view::read(&name).filter(|d| d.route == crate::views::MODULE_READ);
    let decl = found.ok_or_else(not_found)?;
    let owner = name.split('.').next().unwrap_or_default();
    if !state.modules.is_enabled(owner) && !state.modules.open_to_read(owner) {
        return Err(Problem::module_disabled());
    }
    if let Decision::Deny { .. } = state.policy.check(&actor, decl.permission) {
        return Err(Problem::forbidden());
    }
    let people_only = state.modules.screen_reads().people_only(&name);
    if people_only && actor.kind != ActorKind::Human {
        return Err(Problem::forbidden());
    }
    if let Some(k) = query.keys().find(|k| !decl.filters.contains(&k.as_str())) {
        return Err(Problem::invalid_field(
            k,
            "bind.where",
            "a filter of the read",
        ));
    }
    let ctx = crate::module_pages::caller_ctx(&state, actor);
    let load =
        state
            .modules
            .screen_reads()
            .load_screen_as(&ctx, &state.read_pool, &name, json!(query));
    Ok(([(CACHE_CONTROL, "no-store")], Json(load.await?)))
}

#[derive(Deserialize)]
struct SourceParams {
    /// A JSON object of literal filters.
    #[serde(default, rename = "where")]
    where_: Option<String>,
    #[serde(default)]
    limit: Option<u32>,
}

fn not_found() -> Problem {
    Problem::new(StatusCode::NOT_FOUND, "source.not_found", "no such source")
}

/// A literal a `where` may hold, as a page's binding.
fn literal(v: &Value) -> bool {
    match v {
        Value::String(s) => s.chars().count() <= 100 && !s.contains("{{"),
        Value::Number(_) | Value::Bool(_) | Value::Null => true,
        _ => false,
    }
}

/// `{items}`: a public source's items, as a page's binding reads them.
async fn items(
    State(state): State<AppState>,
    CurrentUser(_): CurrentUser,
    Path(name): Path<String>,
    Query(p): Query<SourceParams>,
) -> Result<Json<Value>, Problem> {
    let Some((owner, decl)) = source::source(&name) else {
        return Err(not_found());
    };
    if !state.modules.is_enabled(&owner) {
        return Err(not_found());
    }
    let where_: BTreeMap<String, Value> = match &p.where_ {
        None => BTreeMap::new(),
        Some(raw) => serde_json::from_str(raw).map_err(|_| {
            Problem::invalid_field("/bind/where", "bind.where", "where is a JSON object")
        })?,
    };
    let mut errors = FieldErrors::default();
    for (k, v) in &where_ {
        if !decl.filters.contains(&k.as_str()) || !literal(v) {
            let what = "a filter the source declares, with a literal value";
            errors.insert(format!("/bind/where/{k}"), "bind.where".into(), what.into());
        }
    }
    if p.limit.is_some_and(|l| l == 0 || l > decl.max_limit) {
        let what = format!("1 to {}", decl.max_limit);
        errors.insert("/bind/limit".into(), "bind.limit".into(), what);
    }
    if !errors.is_empty() {
        return Err(Problem::invalid(errors));
    }
    let bind = Bind {
        from: name,
        where_,
        limit: p.limit,
    };
    let mut read = karb_core::sdk::Read::begin(&state.read_pool).await?;
    let limit = crate::public::SOURCE_READ_LIMIT;
    let got = tokio::time::timeout(limit, source::read(&mut read, &bind, None)).await;
    match got {
        Ok(Ok(v)) => Ok(Json(json!({"items": v[decl.key]}))),
        Ok(Err(karb_core::sdk::PageError::NotFound)) => Err(not_found()),
        Ok(Err(karb_core::sdk::PageError::Failed(e))) => Err(Problem::internal(&e)),
        Err(_) => Err(Problem::internal(&anyhow::anyhow!(
            "source {} timed out",
            decl.name
        ))),
    }
}
