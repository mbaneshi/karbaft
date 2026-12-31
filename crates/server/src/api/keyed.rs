//! What the keys screen asks of a signed-in person. The doors for keys
//! themselves are module `mcp`'s own addresses.
//!
//! - `GET /v1/api/names`: what a key of this person could be given.
//! - `GET /v1/mcp/types`: the record types one could reach.

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{Json, Router, extract::State, routing::get};
use karb_core::{agent_door::Offered, auth::Actor, policy::Decision};
use karb_modules::{Grantable, MCP_API_ALSO as also, mcp_surface};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub use karb_modules::MCP_API_VERSION as API_VERSION;

/// The module that holds the keys and switches this door on for a site.
const MODULE: &str = "mcp";

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/mcp/types", get(types))
        .route("/api/names", get(names))
}

/// Every command a key could be given on this site, for a caller who is
/// `agent`: the agent door's offer, the reviewed commands with it. Without
/// `unpublished`, a record type with no public rule has no read at all.
pub fn surface(state: &AppState, agent: &Actor, unpublished: bool) -> BTreeMap<String, Grantable> {
    let door = state.agent_door();
    let published: Option<Vec<Offered>> =
        unpublished.then(|| door.offered(agent, None, false, &[]));
    let offered = door.offered(agent, None, unpublished, &also());
    mcp_surface(offered, published.as_deref())
}

/// `GET /v1/mcp/types`, for the keys screen: the record types a key of the
/// signed-in person could reach, each with its label and whether an agent
/// may read it and propose changes to it. Session only; a key never sees it.
async fn types(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Value>, Problem> {
    if !state.modules.is_enabled(MODULE) {
        return Err(Problem::module_disabled());
    }
    if let Decision::Deny { .. } = state.policy.check(&user, "mcp:manage") {
        return Err(Problem::forbidden());
    }
    let agent = Actor::agent_for(&user);
    let names: BTreeSet<String> = state
        .agent_door()
        .offered(&agent, None, true, &[])
        .into_iter()
        .map(|o| o.command)
        .collect();
    let has = |type_: &str, verb: &str| names.contains(&format!("{type_}.{verb}"));
    let mut labels = BTreeMap::new();
    for def in state
        .modules
        .agent_readable()
        .into_iter()
        .chain(state.modules.agent_proposed())
    {
        labels.insert(def.type_.clone(), def.label_plural.clone());
    }
    let items: Vec<Value> = labels
        .iter()
        .map(|(type_, label)| {
            json!({
                "type": type_,
                "label": label,
                "read": has(type_, "read"),
                "propose": has(type_, "create") || has(type_, "update"),
            })
        })
        .filter(|t| t["read"] == true || t["propose"] == true)
        .collect();
    Ok(Json(json!({ "items": items })))
}

/// `GET /v1/api/names`: what a key of the signed-in person could be given.
async fn names(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Value>, Problem> {
    if !state.modules.is_enabled(MODULE) {
        return Err(Problem::module_disabled());
    }
    if let Decision::Deny { .. } = state.policy.check(&user, "mcp:manage") {
        return Err(Problem::forbidden());
    }
    let items: Vec<Value> = surface(&state, &Actor::agent_for(&user), true)
        .into_iter()
        .map(|(name, g)| {
            json!({"name": name, "label": g.label, "waits": g.waits,
                "unpublished_only": g.unpublished_only})
        })
        .collect();
    Ok(Json(json!({ "items": items })))
}
