//! A module's named reads and screens (`karb_core::named_read`). A read is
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
use karb_core::module_db::Read;
use karb_core::site::{node::Node, source::source};
use karb_core::view::{self, Writer};
use karb_core::{named_read, records};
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

/// At boot, after the server's views and the page sources: no module's read
/// has the name of one of those, and every module's screen is a tree the view
/// check accepts, each name used once. An error stops the boot.
pub(crate) fn check() -> anyhow::Result<()> {
    for r in named_read::all() {
        anyhow::ensure!(
            view::read(r.name).is_none() && source(r.name).is_none(),
            "read {}: another read has this name",
            r.name
        );
    }
    let mut names = std::collections::HashSet::new();
    for (_, text) in named_read::screens() {
        let s: Screen = serde_json::from_str(text)?;
        let errors = view::check_view(&s.root, Writer::Person);
        anyhow::ensure!(errors.is_empty(), "screen {}: {errors:?}", s.screen);
        anyhow::ensure!(names.insert(s.screen.clone()), "screen {} twice", s.screen);
    }
    Ok(())
}

/// `{screens, reads}` of the modules this site has on: the documents and, per
/// read, its record and filters. Declarations only: no row is served here.
async fn dashboard(
    State(state): State<AppState>,
    CurrentUser(_): CurrentUser,
) -> Result<Json<Value>, Problem> {
    let here = |m: &str| state.modules.is_enabled(m) || state.modules.open_to_read(m);
    let screens = named_read::screens()
        .into_iter()
        .filter(|(m, _)| here(m))
        .map(|(_, text)| serde_json::from_str::<Value>(text))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| Problem::internal(&e.into()))?;
    let reads: Vec<Value> = named_read::all()
        .into_iter()
        .filter(|r| r.name.split_once('.').is_some_and(|(m, _)| here(m)))
        .map(|r| json!({"name": r.name, "record": r.record, "filters": r.narrow}))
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
    let Some(decl) = named_read::named(&name) else {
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
    let find = decl
        .narrowed(&asked)
        .map_err(|field| refused(&format!("/where/{field}")))?;
    let q = p.q.as_deref().filter(|q| !q.trim().is_empty());
    let internal = |e: anyhow::Error| Problem::internal(&e);
    // One snapshot: the page and its two numbers belong together.
    let mut read = Read::begin(&state.pool)
        .await
        .map_err(|e| internal(anyhow::anyhow!("{e:?}")))?;
    let mut out = records::page(read.conn(), &def, &find, q, p.after.as_deref())
        .await
        .map_err(internal)?;
    if p.count == Some(true) {
        let count = records::count(read.conn(), &def, &find, q)
            .await
            .map_err(internal)?;
        // Nothing narrows the list: the two numbers are one, counted once.
        out["total"] = if asked.is_empty() && q.is_none() {
            count.into()
        } else {
            records::count(read.conn(), &def, &decl.find, None)
                .await
                .map_err(internal)?
                .into()
        };
        out["count"] = count.into();
    }
    drop(read);
    Ok(Json(with_ref_titles(&state, &user, &def, out).await?))
}
