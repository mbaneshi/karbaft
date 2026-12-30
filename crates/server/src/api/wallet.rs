//! The site's wallet over HTTP (#59): balance, open holds, per-capability
//! totals, the ledger and the price list. Read-only: credit is added by a
//! verified payment or the `karb wallet topup` CLI, and prices are the
//! operator's (config file or `karb wallet prices set`), never set here.

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{Query, State},
    routing::get,
};
use karb_core::{auth::Actor, command::Command, entitlement, policy::Decision, wallet};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/wallet", get(status))
        .route("/wallet/ledger", get(ledger))
}

fn require_read(state: &AppState, user: &Actor) -> Result<(), Problem> {
    match state.policy.check(user, "wallet:read") {
        Decision::Allow => Ok(()),
        Decision::Deny { .. } => Err(Problem::forbidden()),
    }
}

/// Whether `user` may unlock a feature from the wallet.
pub(crate) fn may_spend(state: &AppState, user: &Actor) -> bool {
    let permission = <entitlement::Purchase as Command>::PERMISSION;
    matches!(state.policy.check(user, permission), Decision::Allow)
}

async fn status(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Value>, Problem> {
    require_read(&state, &user)?;
    let s = wallet::status(&state.pool)
        .await
        .map_err(|e| Problem::internal(&e))?;
    let config_prices = state.config.wallet.as_ref().and_then(|w| w.prices.as_ref());
    let (mut prices, source) = wallet::prices(&state.pool, config_prices)
        .await
        .map_err(|e| Problem::internal(&e))?;
    // A feature's price is for someone who may pay it, and only for a
    // feature this build has.
    let spends = may_spend(&state, &user);
    let modules = state.modules.list();
    let has = |f: &str| {
        let id = f.strip_prefix("module:");
        let mut all = modules.as_array().into_iter().flatten();
        id.is_some_and(|id| !state.modules.is_built_in(id) && all.any(|m| m["id"] == id))
    };
    prices.units.retain(|u| {
        u.capability
            .strip_prefix("feature:")
            .is_none_or(|f| spends && has(f))
    });
    let mut body = json!(s);
    body["prices"] = json!(prices);
    body["prices_source"] = json!(source);
    Ok(Json(body))
}

#[derive(Deserialize)]
struct LedgerQuery {
    before: Option<i64>,
    limit: Option<i64>,
}

/// `{items, next}`, newest first; `next` is the `before` of the next page.
async fn ledger(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Query(q): Query<LedgerQuery>,
) -> Result<Json<Value>, Problem> {
    require_read(&state, &user)?;
    let limit = q.limit.unwrap_or(50).clamp(1, 200);
    let items = wallet::ledger(&state.pool, q.before, limit + 1)
        .await
        .map_err(|e| Problem::internal(&e))?;
    let more = items.len() as i64 > limit;
    let items: Vec<_> = items.into_iter().take(limit as usize).collect();
    let next = more.then(|| items.last().map(|e| e.id)).flatten();
    Ok(Json(json!({ "items": items, "next": next })))
}
