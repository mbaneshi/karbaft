//! Daftar, the data dashboard: the HTTP API.
//!
//! The contract types were frozen in W0 and now live in
//! `karb_daftar::types` (re-exported here unchanged), so daftar
//! builds them directly. Spec:
//! `docs/superpowers/specs/2026-12-08-three-boxes-dashboard-kit-design.md`,
//! Part 4 and rulings 1–5. TypeScript mirror:
//! `web/dashboard/src/lib/api/daftar.ts`.
//!
//! Routes (signed-in, relative to `/v1`):
//!
//! | Method and path | Request | Response | Permission |
//! |---|---|---|---|
//! | `GET /daftar/tables` | | [`Catalogue`] | signed in |
//! | `GET /daftar/tables/{table}/rows` | [`BrowseQuery`] | [`BrowsePage`] | signed in |
//! | `GET /daftar/tables/{table}/rows/{key}` | | [`Row`] | signed in |
//! | `GET /daftar/tables/{table}/rows/{key}/history` | | [`RowHistory`] | signed in |
//! | `POST /daftar/reveal` | [`RevealRequest`] | [`RevealResponse`] | [`PERM_REVEAL`] |
//! | `POST /daftar/export` | [`ExportRequest`] | `text/csv` | [`PERM_EXPORT`] |
//! | `POST /daftar/query` | [`QueryRequest`] | [`QueryResponse`] | [`PERM_QUERY`] |
//!
//! Entity tables also need `<type>:read`, as on `/v1/entities`. Reveal,
//! export and query hard-refuse `ActorKind::Agent` whatever its
//! permissions (ruling 2); they are routes, not commands, so they never
//! appear in an agent's tool list. Writes are not here: Daftar edits
//! entities through their existing commands (`POST /v1/commands/<type>.update`,
//! …; ruling 4).

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{Path, Query, State, rejection::JsonRejection},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use karb_core::{auth::Actor, ctx::Ctx, entity::EntityDef, policy::Decision};
use karb_daftar::{self as daftar, DaftarError, TableSpec, browse, catalogue, history, query};
use std::sync::Arc;

pub use karb_daftar::types::*;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/daftar/tables", get(tables))
        .route("/daftar/tables/{table}/rows", get(rows))
        .route("/daftar/tables/{table}/rows/{key}", get(row))
        .route(
            "/daftar/tables/{table}/rows/{key}/history",
            get(row_history),
        )
        .route("/daftar/reveal", post(reveal))
        .route("/daftar/export", post(export))
        .route("/daftar/query", post(run_query))
}

impl From<DaftarError> for Problem {
    fn from(e: DaftarError) -> Problem {
        match e {
            DaftarError::TableNotFound => Problem::new(
                StatusCode::NOT_FOUND,
                "data.table_not_found",
                "unknown table",
            ),
            DaftarError::RowNotFound => {
                Problem::new(StatusCode::NOT_FOUND, "data.row_not_found", "row not found")
            }
            DaftarError::Invalid {
                pointer,
                code,
                message,
            } => Problem::invalid_field(&pointer, &code, &message),
            DaftarError::Forbidden(why) => {
                Problem::new(StatusCode::FORBIDDEN, "data.forbidden", why)
            }
            why @ DaftarError::QueryJoin => Problem::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "data.query_join",
                why.to_string(),
            ),
            DaftarError::QueryRejected(why) => {
                Problem::new(StatusCode::UNPROCESSABLE_ENTITY, "data.query_rejected", why)
            }
            DaftarError::QueryTimeout => Problem::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "data.query_timeout",
                "the query took longer than 2 seconds",
            ),
            DaftarError::QueryFailed(why) => {
                Problem::new(StatusCode::UNPROCESSABLE_ENTITY, "data.query_failed", why)
            }
            DaftarError::Other(err) => Problem::internal(&err),
        }
    }
}

/// Every registered entity, enabled or not.
fn entities(state: &AppState) -> Vec<Arc<EntityDef>> {
    state
        .modules
        .list()
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|m| m["entities"].as_array().cloned().unwrap_or_default())
        .filter_map(|e| e["type"].as_str().and_then(|t| state.modules.entity(t)))
        .collect()
}

fn allowed(state: &AppState, user: &Actor, perm: &str) -> bool {
    matches!(state.policy.check(user, perm), Decision::Allow)
}

/// Opens the tables that belong to no record type.
const PERM_TABLES: &str = "data:read";

/// Who may open a table. The price list is for someone who may see the wallet
/// and pay from it, the ledger for someone who may see the wallet; a record
/// type's table follows the type (checked beside this); every other table asks
/// for `data:read`. The query box (`data:query`) has its own permission.
fn may_open(state: &AppState, user: &Actor, table: &str, of_a_record_type: bool) -> bool {
    match table {
        "wallet_price_list" => {
            allowed(state, user, "wallet:read") && super::wallet::may_spend(state, user)
        }
        "ledger_entry" => allowed(state, user, "wallet:read"),
        _ => of_a_record_type || allowed(state, user, PERM_TABLES),
    }
}

/// The table, or 404; an entity table also needs `<type>:read`.
async fn spec_for(state: &AppState, user: &Actor, table: &str) -> Result<TableSpec, Problem> {
    let spec = catalogue::table(&state.pool, &entities(state), table)
        .await
        .map_err(|e| Problem::internal(&e))?
        .ok_or(DaftarError::TableNotFound)?;
    if let Some(def) = &spec.entity
        && !allowed(state, user, &format!("{}:read", def.type_))
    {
        return Err(Problem::forbidden());
    }
    if !may_open(state, user, &spec.name, spec.entity.is_some()) {
        return Err(Problem::forbidden());
    }
    let withheld = state.modules.withheld_tables();
    if withheld.iter().any(|p| spec.name.starts_with(p)) {
        let why = "این بخش هنوز برای این سایت فعال نشده است.";
        return Err(DaftarError::Forbidden(why.into()).into());
    }
    Ok(spec)
}

/// Ruling 2: agents are refused first, whatever they hold; then the
/// permission.
fn owner_with(state: &AppState, user: &Actor, perm: &str) -> Result<(), Problem> {
    daftar::owner_only(user)?;
    if !allowed(state, user, perm) {
        return Err(Problem::forbidden());
    }
    Ok(())
}

fn ctx(state: &AppState, user: Actor) -> Ctx {
    Ctx {
        lang: None,
        actor: user,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    }
}

/// The tables `user` may open, as `GET /v1/daftar/tables` lists them.
pub(crate) async fn readable_tables(state: &AppState, user: &Actor) -> Result<Vec<Table>, Problem> {
    let specs = daftar::catalogue(&state.pool, &entities(state))
        .await
        .map_err(|e| Problem::internal(&e))?;
    let tables = specs
        .iter()
        .filter(|s| {
            may_open(state, user, &s.name, s.entity.is_some())
                && s.entity
                    .as_ref()
                    .is_none_or(|d| allowed(state, user, &format!("{}:read", d.type_)))
        })
        .map(|s| {
            let editable = s.entity.as_ref().is_some_and(|d| {
                state.modules.is_enabled(&d.module)
                    && allowed(state, user, &format!("{}:write", d.type_))
            });
            s.to_table(editable)
        })
        .collect();
    Ok(tables)
}

async fn tables(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Catalogue>, Problem> {
    let tables = readable_tables(&state, &user).await?;
    Ok(Json(Catalogue { tables }))
}

async fn rows(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(table): Path<String>,
    Query(q): Query<BrowseQuery>,
) -> Result<Json<BrowsePage>, Problem> {
    let spec = spec_for(&state, &user, &table).await?;
    let params = browse::BrowseParams::from_query(&q)?;
    Ok(Json(browse::browse(&state.pool, &spec, &params).await?))
}

async fn row(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path((table, key)): Path<(String, String)>,
) -> Result<Json<Row>, Problem> {
    let spec = spec_for(&state, &user, &table).await?;
    Ok(Json(browse::row(&state.pool, &spec, &key).await?))
}

async fn row_history(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path((table, key)): Path<(String, String)>,
) -> Result<Json<RowHistory>, Problem> {
    let spec = spec_for(&state, &user, &table).await?;
    Ok(Json(history::history(&state.pool, &spec, &key).await?))
}

async fn reveal(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    body: Result<Json<RevealRequest>, JsonRejection>,
) -> Result<Json<RevealResponse>, Problem> {
    owner_with(&state, &user, PERM_REVEAL)?;
    let Json(req) = body?;
    let spec = spec_for(&state, &user, &req.table).await?;
    let value = browse::reveal(
        &state.pool,
        &ctx(&state, user),
        &spec,
        &req.key,
        &req.column,
    )
    .await?;
    Ok(Json(RevealResponse { value }))
}

async fn export(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    body: Result<Json<ExportRequest>, JsonRejection>,
) -> Result<Response, Problem> {
    owner_with(&state, &user, PERM_EXPORT)?;
    let Json(req) = body?;
    let spec = spec_for(&state, &user, &req.table).await?;
    let csv = browse::export_csv(&state.pool, &ctx(&state, user), &spec, &req).await?;
    let disposition = format!("attachment; filename=\"{}.csv\"", spec.name);
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_owned()),
            (header::CONTENT_DISPOSITION, disposition),
            (header::CACHE_CONTROL, "no-store".to_owned()),
        ],
        csv,
    )
        .into_response())
}

async fn run_query(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    body: Result<Json<QueryRequest>, JsonRejection>,
) -> Result<Json<QueryResponse>, Problem> {
    owner_with(&state, &user, PERM_QUERY)?;
    let Json(req) = body?;
    let out = query::run(
        &state.pool,
        &state.config.data_dir,
        &ctx(&state, user),
        &req.sql,
        &state.modules.withheld_tables(),
    )
    .await?;
    Ok(Json(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The wire shape the TypeScript mirror assumes.
    #[test]
    fn shapes_match_the_typescript_mirror() {
        assert_eq!(
            serde_json::to_value(Cell::Masked).unwrap(),
            json!({"state": "masked"})
        );
        assert_eq!(
            serde_json::to_value(Cell::Value { value: json!(3) }).unwrap(),
            json!({"state": "value", "value": 3})
        );
        assert_eq!(
            serde_json::to_value(TableClass::Infrastructure).unwrap(),
            json!("infrastructure")
        );
        let q: BrowseQuery = serde_json::from_value(json!({})).unwrap();
        assert!(!q.desc && q.after.is_none());
        let f: Filter = serde_json::from_value(json!({"column": "a", "op": "is_null"})).unwrap();
        assert_eq!(f.op, FilterOp::IsNull);
    }
}
