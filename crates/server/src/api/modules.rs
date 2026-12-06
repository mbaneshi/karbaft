use crate::{api::auth::CurrentUser, app::AppState};
use axum::{Json, Router, extract::State, routing::get};
use ground_core::policy::Decision;
use serde_json::Value;

pub fn routes() -> Router<AppState> {
    Router::new().route("/modules", get(list))
}

/// Modules the actor may see: `modules:read`, or `<type>:read` on any entity.
async fn list(State(state): State<AppState>, CurrentUser(user): CurrentUser) -> Json<Value> {
    let all = matches!(state.policy.check(&user, "modules:read"), Decision::Allow);
    let mut modules = state.modules.list();
    if let Value::Array(items) = &mut modules {
        items.retain(|m| {
            all || m["entities"].as_array().is_some_and(|es| {
                es.iter().any(|e| {
                    let perm = format!("{}:read", e["type"].as_str().unwrap_or_default());
                    matches!(state.policy.check(&user, &perm), Decision::Allow)
                })
            })
        });
    }
    Json(modules)
}
