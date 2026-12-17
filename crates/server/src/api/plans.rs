//! Plans for the dashboard (#92): the catalogue, purchases, refunds and a
//! subject's entitlements.
//!
//! | Method | Path | Body / query | Answer |
//! |---|---|---|---|
//! | GET | `/v1/plans` | | `{items: Plan[]}` (archived too) |
//! | POST | `/v1/plans` | `plans.save` input | `Plan` |
//! | GET | `/v1/plans/purchases` | `paid=1`, `before=<at>~<id>`, `limit` | `{items: Purchase[], next}` |
//! | POST | `/v1/plans/purchases/{id}/refund` | `{amount_rial, note}` | `Purchase` |
//! | GET | `/v1/plans/entitlements` | `subject=<id>` | `{items: Entitlement[], purchases}` |
//!
//! Writes run through the command registry (`plans.save`, `plans.refund`),
//! so policy and the agent ban apply as for any command.

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{Path, Query, State, rejection::JsonRejection},
    routing::{get, post},
};
use karb_core::{auth::Actor, ctx::Ctx, plans, policy::Decision};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/plans", get(list).post(save))
        .route("/plans/purchases", get(purchases))
        .route("/plans/purchases/{id}/refund", post(refund))
        .route("/plans/entitlements", get(entitlements))
}

fn require_read(state: &AppState, user: &Actor) -> Result<(), Problem> {
    match state.policy.check(user, "plans:read") {
        Decision::Allow => Ok(()),
        Decision::Deny { .. } => Err(Problem::forbidden()),
    }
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

async fn list(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Value>, Problem> {
    require_read(&state, &user)?;
    let items = plans::list_plans(&state.pool, true)
        .await
        .map_err(|e| Problem::internal(&e))?;
    Ok(Json(json!({ "items": items })))
}

async fn save(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    body: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Problem> {
    let Json(input) = body?;
    let ctx = ctx(&state, user);
    Ok(Json(state.commands.run(&ctx, "plans.save", input).await?))
}

#[derive(Deserialize)]
struct PurchasesQuery {
    before: Option<String>,
    paid: Option<String>,
    limit: Option<i64>,
}

/// `{items, next}`, newest first; `next` is the `before` of the next page
/// (`<at>~<id>`, opaque to the client).
async fn purchases(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Query(q): Query<PurchasesQuery>,
) -> Result<Json<Value>, Problem> {
    require_read(&state, &user)?;
    let limit = q.limit.unwrap_or(50).clamp(1, 200);
    let before = q.before.as_deref().and_then(|b| b.split_once('~'));
    let paid = matches!(q.paid.as_deref(), Some("1" | "true"));
    let items = plans::purchases(&state.pool, before, paid, limit + 1)
        .await
        .map_err(|e| Problem::internal(&e))?;
    let more = items.len() as i64 > limit;
    let items: Vec<_> = items.into_iter().take(limit as usize).collect();
    let next = more
        .then(|| items.last().map(|p| format!("{}~{}", p.at, p.id)))
        .flatten();
    Ok(Json(json!({ "items": items, "next": next })))
}

async fn refund(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<String>,
    body: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Problem> {
    let Json(mut input) = body?;
    if let Some(o) = input.as_object_mut() {
        o.insert("purchase_id".into(), Value::String(id));
    }
    let ctx = ctx(&state, user);
    Ok(Json(state.commands.run(&ctx, "plans.refund", input).await?))
}

#[derive(Deserialize)]
struct EntitlementsQuery {
    subject: String,
}

/// What one subject holds now, and their purchases (support lookups).
async fn entitlements(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Query(q): Query<EntitlementsQuery>,
) -> Result<Json<Value>, Problem> {
    require_read(&state, &user)?;
    let subject = q.subject.trim();
    if subject.is_empty() {
        return Err(Problem::invalid_field(
            "/subject",
            "required",
            "a subject id is required",
        ));
    }
    let now = state.clock.now();
    let held = plans::entitlements_for(&state.pool, subject, now)
        .await
        .map_err(|e| Problem::internal(&e))?;
    let bought = plans::purchases_for(&state.pool, subject)
        .await
        .map_err(|e| Problem::internal(&e))?;
    Ok(Json(json!({ "items": held.items, "purchases": bought })))
}
