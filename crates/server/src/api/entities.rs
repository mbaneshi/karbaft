use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{Path, Query, State, rejection::JsonRejection},
    routing::get,
};
use karb_core::{
    ctx::Ctx,
    entity::{EntityDef, ListOrder},
    policy::Decision,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::HashMap, sync::Arc};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/entities/{type}", get(list).post(create))
        .route(
            "/entities/{type}/{id}",
            get(read).put(update).delete(remove),
        )
        .route("/entities/{type}/{id}/revisions", get(revisions))
}

/// Unknown type, then permission, then module enablement (a caller without
/// `<type>:read` learns nothing about whether the module is on).
fn readable(
    state: &AppState,
    user: &karb_core::auth::Actor,
    type_: &str,
) -> Result<Arc<EntityDef>, Problem> {
    let def = state
        .modules
        .entity(type_)
        .ok_or_else(Problem::entity_not_found)?;
    if let Decision::Deny { .. } = state.policy.check(user, &format!("{type_}:read")) {
        return Err(Problem::forbidden());
    }
    // After a subscription ends, reading stays open; writing is refused.
    if !state.modules.is_enabled(&def.module) && !state.modules.open_to_read(&def.module) {
        return Err(Problem::module_disabled());
    }
    Ok(def)
}

/// Only entity types reach the generated commands: this route is not a
/// second door to other commands (e.g. `settings.update`).
fn entity_type(state: &AppState, type_: &str) -> Result<(), Problem> {
    state
        .modules
        .entity(type_)
        .map(|_| ())
        .ok_or_else(Problem::entity_not_found)
}

fn ctx(state: &AppState, user: karb_core::auth::Actor) -> Ctx {
    Ctx {
        lang: None,
        actor: user,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    }
}

#[derive(Deserialize)]
struct ListQuery {
    q: Option<String>,
    after: Option<String>,
    limit: Option<u32>,
    /// `updated_at` sorts by last change; anything else (or none) is newest first.
    sort: Option<String>,
    desc: Option<bool>,
    /// A closed field to narrow by; its values are the `is` pairs.
    by: Option<String>,
}

async fn list(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(type_): Path<String>,
    Query(query): Query<ListQuery>,
    // `is` may repeat, which the struct above cannot hold.
    Query(pairs): Query<Vec<(String, String)>>,
) -> Result<Json<Value>, Problem> {
    let def = readable(&state, &user, &type_)?;
    let is: Vec<&str> = pairs
        .iter()
        .filter(|(key, _)| key == "is")
        .map(|(_, value)| value.as_str())
        .collect();
    let only = match &query.by {
        Some(by) => Some(def.only(by, &is).map_err(Problem::invalid)?),
        None if is.is_empty() => None,
        None => {
            let message = "`is` needs `by`, the field it is about";
            return Err(Problem::invalid_field("/by", "filter.field", message));
        }
    };
    let order = match (query.sort.as_deref(), query.desc.unwrap_or(false)) {
        (Some("updated_at"), true) => ListOrder::UpdatedDesc,
        (Some("updated_at"), false) => ListOrder::UpdatedAsc,
        _ => ListOrder::Newest,
    };
    let out = state
        .entities
        .list_only(
            &def,
            query.q.as_deref(),
            only.as_ref(),
            query.after.as_deref(),
            query.limit.unwrap_or(50),
            order,
        )
        .await
        .map_err(|e| Problem::internal(&e))?;
    let out = with_ref_titles(&state, &user, &def, out).await?;
    Ok(Json(out))
}

/// Adds `ref_titles: {id: title}` for the rows the listed items' `x-ref`
/// fields point at (only target types the caller may read).
async fn with_ref_titles(
    state: &AppState,
    user: &karb_core::auth::Actor,
    def: &EntityDef,
    mut out: Value,
) -> Result<Value, Problem> {
    if def.refs.is_empty() {
        return Ok(out);
    }
    let items = out["items"].as_array().cloned().unwrap_or_default();
    let titles = state
        .entities
        .ref_titles(
            def,
            &|t| state.modules.entity(t),
            &|t| {
                matches!(
                    state.policy.check(user, &format!("{t}:read")),
                    Decision::Allow
                )
            },
            &items,
        )
        .await
        .map_err(|e| Problem::internal(&e))?;
    out["ref_titles"] = Value::Object(titles);
    Ok(out)
}

async fn read(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path((type_, id)): Path<(String, String)>,
) -> Result<Json<Value>, Problem> {
    let def = readable(&state, &user, &type_)?;
    let row = state
        .entities
        .get(&def, &id)
        .await
        .map_err(|e| Problem::internal(&e))?
        .ok_or_else(Problem::entity_not_found)?;
    Ok(Json(json!({
        "id": row["id"], "version": row["version"], "data": row["data"],
    })))
}

/// `{items: [{at, actor, event, version, data}]}`, newest first.
async fn revisions(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path((type_, id)): Path<(String, String)>,
) -> Result<Json<Value>, Problem> {
    let def = readable(&state, &user, &type_)?;
    let items = state
        .entities
        .revisions(&def, &id)
        .await
        .map_err(|e| Problem::internal(&e))?;
    Ok(Json(json!({ "items": items })))
}

/// Writes are commands: policy, autonomy, enablement and validation all
/// happen in `Commands::run`, before the body's shape is looked at.
async fn create(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(type_): Path<String>,
    body: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Problem> {
    entity_type(&state, &type_)?;
    let Json(body) = body?;
    let input = json!({ "data": body.get("data") });
    let out = state
        .commands
        .run(&ctx(&state, user), &format!("{type_}.create"), input)
        .await?;
    Ok(Json(out))
}

async fn update(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path((type_, id)): Path<(String, String)>,
    body: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Problem> {
    entity_type(&state, &type_)?;
    let Json(body) = body?;
    let input = json!({ "id": id, "data": body.get("data"), "version": body.get("version") });
    let out = state
        .commands
        .run(&ctx(&state, user), &format!("{type_}.update"), input)
        .await?;
    Ok(Json(out))
}

/// `?version=` is required; a missing or non-numeric one reaches the command
/// as-is and fails its input validation (422 `validation.failed`).
async fn remove(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path((type_, id)): Path<(String, String)>,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Value>, Problem> {
    entity_type(&state, &type_)?;
    let version = match query.get("version") {
        Some(v) => v.parse::<i64>().map_or_else(|_| json!(v), |n| json!(n)),
        None => Value::Null,
    };
    let input = json!({ "id": id, "version": version });
    let out = state
        .commands
        .run(&ctx(&state, user), &format!("{type_}.delete"), input)
        .await?;
    Ok(Json(out))
}
