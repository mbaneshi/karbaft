//! The site's end users for the operator dashboard (#91).
//!
//! - `GET  /v1/end-users?after=&limit=&phone=` → Daftar-shaped page
//!   `{columns, rows, next, total}` — `end_user:read`. The phone cell is
//!   always `{"state":"masked"}` (masked cells never carry a value, as in
//!   Daftar); `phone` finds one exact number without showing any other, or,
//!   given exactly four digits, the accounts whose number ends in them.
//!   `sign_in` says whether visitors can sign up at all: `enabled` (the
//!   `[end_users]` section is present, so `/u/sign-in` exists) and `sms` (an
//!   SMS provider is configured, so codes can go out). Read-only, no values.
//! - `POST /v1/end-users/{id}/erase` → `{erased}` — `end_user:erase`;
//!   records `end_user.erased` with the operator as actor.
//!
//! Both are for people only: an agent is refused whatever its permissions,
//! as Daftar does for personal data.

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::{get, post},
};
use ground_core::{
    auth::{Actor, ActorKind},
    end_user,
    policy::Decision,
};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/end-users", get(list))
        .route("/end-users/{id}/erase", post(erase))
}

fn require(state: &AppState, user: &Actor, perm: &str) -> Result<(), Problem> {
    if user.kind != ActorKind::Human {
        return Err(Problem::forbidden());
    }
    match state.policy.check(user, perm) {
        Decision::Allow => Ok(()),
        Decision::Deny { .. } => Err(Problem::forbidden()),
    }
}

#[derive(Deserialize)]
struct ListQuery {
    after: Option<String>,
    limit: Option<i64>,
    phone: Option<String>,
}

async fn list(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Query(q): Query<ListQuery>,
) -> Result<Json<Value>, Problem> {
    require(&state, &user, "end_user:read")?;
    let limit = q.limit.unwrap_or(50).clamp(1, 200);
    let phone = q.phone.as_deref().filter(|p| !p.trim().is_empty());
    let items = end_user::list(
        &state.pool,
        q.after.as_deref(),
        limit + 1,
        phone,
        state.clock.now(),
    )
    .await
    .map_err(|e| Problem::internal(&e))?;
    let total = end_user::count(&state.pool)
        .await
        .map_err(|e| Problem::internal(&e))?;
    let more = items.len() as i64 > limit;
    let items: Vec<_> = items.into_iter().take(limit as usize).collect();
    let next = more.then(|| items.last().map(|u| u.id.clone())).flatten();
    let rows: Vec<Value> = items
        .into_iter()
        .map(|u| {
            json!({
                "key": u.id,
                "version": null,
                "cells": {
                    "id": {"state": "value", "value": u.id},
                    "phone": {"state": "masked"},
                    "created_at": {"state": "value", "value": u.created_at},
                    "last_seen_at": {"state": "value", "value": u.last_seen_at},
                    "sessions": {"state": "value", "value": u.sessions},
                }
            })
        })
        .collect();
    Ok(Json(json!({
        "columns": ["id", "phone", "created_at", "last_seen_at", "sessions"],
        "rows": rows,
        "next": next,
        "total": total,
        "sign_in": {
            "enabled": state.end_users.enabled(),
            "sms": state.end_users.sms_ready(),
        },
    })))
}

async fn erase(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, Problem> {
    require(&state, &user, "end_user:erase")?;
    let erased = end_user::erase(
        &state.pool,
        &id,
        &user,
        state.clock.now(),
        Some("operator"),
        "end_user.erased",
    )
    .await
    .map_err(|e| Problem::internal(&e))?;
    if !erased {
        return Err(Problem::entity_not_found());
    }
    Ok(Json(json!({ "erased": true })))
}
