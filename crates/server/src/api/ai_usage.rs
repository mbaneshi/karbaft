//! `GET /ai/invocations`: one row per model call, content-free (spec §5
//! "Admin view"). Behind `wallet:read`.

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{Query, State},
    routing::get,
};
use chrono::{DateTime, NaiveDate, Utc};
use karb_core::{
    capability::telemetry::{self, InvStatus, InvocationFilter},
    clock::to_db,
    policy::Decision,
};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new().route("/ai/invocations", get(list))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ListQuery {
    status: Option<String>,
    conversation_id: Option<String>,
    /// RFC 3339 instant or a `YYYY-MM-DD` date (midnight UTC).
    since: Option<String>,
    /// 1..=500, default 100.
    limit: Option<i64>,
}

fn parse_since(s: &str) -> Option<String> {
    if let Ok(t) = DateTime::parse_from_rfc3339(s) {
        return Some(to_db(t.with_timezone(&Utc)));
    }
    let d = NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()?;
    Some(to_db(d.and_hms_opt(0, 0, 0)?.and_utc()))
}

/// `{items: [InvocationRow]}`, newest first.
async fn list(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    query: Result<Query<ListQuery>, axum::extract::rejection::QueryRejection>,
) -> Result<Json<Value>, Problem> {
    if let Decision::Deny { .. } = state.policy.check(&user, "wallet:read") {
        return Err(Problem::forbidden());
    }
    let Query(q) = query.map_err(|_| {
        Problem::invalid_field("/query", "invalid", "the query parameters are invalid")
    })?;
    let status = match q.status.as_deref() {
        None => None,
        Some("ok") => Some(InvStatus::Ok),
        Some("error") => Some(InvStatus::Error),
        Some(_) => {
            return Err(Problem::invalid_field(
                "/status",
                "enum",
                "status must be ok or error",
            ));
        }
    };
    let since = match q.since.as_deref() {
        None => None,
        Some(s) => Some(parse_since(s).ok_or_else(|| {
            Problem::invalid_field(
                "/since",
                "format",
                "since must be an RFC 3339 time or YYYY-MM-DD",
            )
        })?),
    };
    let filter = InvocationFilter {
        status,
        conversation_id: q.conversation_id,
        since,
        limit: q.limit.unwrap_or(100),
    };
    let items = telemetry::list(&state.pool, &filter)
        .await
        .map_err(|e| Problem::internal(&e))?;
    Ok(Json(json!({ "items": items })))
}
