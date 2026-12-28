//! Where the server meets the visitor numbers (`crate::analytics`,
//! `crate::bazdid`): what only the server knows, a request's client address,
//! its limits and the site's state, is handed to them here, so they name
//! none of it.

use crate::analytics::Visit;
use crate::api::auth::Statistics;
use crate::api::bazdid::Numbers;
use crate::app::AppState;
use crate::forms::{ClientKey, RateLimiter};
use crate::problem::Problem;
use axum::{
    Json, Router,
    body::Bytes,
    extract::{DefaultBodyLimit, FromRequestParts, Query, State},
    http::{HeaderMap, StatusCode, request::Parts},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use karb_core::command::CommandError;
use std::convert::Infallible;
use std::pin::Pin;

impl FromRequestParts<AppState> for Visit {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Infallible> {
        let ClientKey(client) = ClientKey::from_request_parts(parts, state).await?;
        Ok(Visit::of(parts, client))
    }
}

/// Counts a view when the response is a 200 (renders, not 404s or errors).
pub fn count(state: &AppState, visit: &Visit, status: StatusCode) {
    if status == StatusCode::OK {
        visit.count(&state.analytics, &state.bazdid, state.clock.now());
    }
}

impl FromRequestParts<AppState> for Numbers {
    type Rejection = Problem;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Problem> {
        Statistics::from_request_parts(parts, state).await?;
        Ok(Numbers {
            pool: state.pool.clone(),
            analytics: state.analytics.clone(),
            bazdid: state.bazdid.clone(),
            now: state.clock.now(),
        })
    }
}

/// The reports, relative to `/v1`. The list stands here in plain words: the
/// sweeps in `tests/bot_api.rs`, `roles.rs` and `role_reads.rs` read it.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/analytics", get(report(Numbers::views)))
        .route("/bazdid/overview", get(report(Numbers::overview)))
        .route("/bazdid/pages", get(report(Numbers::pages)))
        .route("/bazdid/sources", get(report(Numbers::sources)))
        .route("/bazdid/devices", get(report(Numbers::devices)))
        .route("/bazdid/places", get(report(Numbers::places)))
        .route("/bazdid/clicks", get(report(Numbers::clicks)))
        .route("/bazdid/paths", get(report(Numbers::paths)))
        .route("/bazdid/live", get(async |n: Numbers| Json(n.live().await)))
}

type Sent<T> = Pin<Box<dyn Future<Output = Result<Json<T>, Problem>> + Send>>;

/// The handler of one report.
fn report<Q, T, Fut>(ask: fn(Numbers, Q) -> Fut) -> impl Fn(Numbers, Query<Q>) -> Sent<T> + Clone
where
    Q: 'static,
    T: 'static,
    Fut: Future<Output = Result<T, CommandError>> + Send + 'static,
{
    move |n, Query(q)| {
        let answer = ask(n, q);
        Box::pin(async move { Ok(Json(answer.await?)) })
    }
}

/// A beacon above this is refused with 413.
const BEACON_LIMIT: usize = 2 * 1024;

/// `POST /a/e`, outside `/v1`: same origin, no sign-in.
pub fn public_routes() -> Router<AppState> {
    let limit = DefaultBodyLimit::max(BEACON_LIMIT);
    Router::new().route("/a/e", post(receive).layer(limit))
}

async fn receive(
    State(state): State<AppState>,
    ClientKey(client): ClientKey,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let now = state.clock.now();
    let mut wait = None;
    let allowed = || {
        wait = state.beacon_limiter.take(&client, now).err();
        wait.is_none()
    };
    let status = state.bazdid.receive(&client, &headers, &body, now, allowed);
    match wait {
        Some(wait) => RateLimiter::full(wait, status.into_response()),
        None => status.into_response(),
    }
}
