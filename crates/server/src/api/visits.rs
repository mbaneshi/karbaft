//! Where the server meets the visitor numbers (`karb_visits::analytics`,
//! `karb_visits::bazdid`): what only the server knows, a request's client address,
//! its limits and the site's state, is handed to them here, so they name
//! none of it.

use crate::addresses::counted_as;
use crate::api::auth::Statistics;
use crate::app::AppState;
use crate::limiter::ClientKey;
use crate::problem::Problem;
use axum::{
    Json, Router,
    body::Bytes,
    extract::{DefaultBodyLimit, FromRequestParts, Query, State},
    http::{HeaderMap, StatusCode, request::Parts},
    routing::{get, post},
};
use karb_core::command::CommandError;
use karb_core::db::{WriteTx, begin_write_in};
use karb_visits::analytics::Visit;
use karb_visits::api::bazdid::Numbers;
use karb_visits::bazdid::write::{Begun, Write};
use sqlx::{SqliteConnection, SqlitePool};
use std::convert::Infallible;
use std::pin::Pin;

/// A write of the numbers takes its turn in the site's one queue.
struct Queued(WriteTx);

#[async_trait::async_trait]
impl Write for Queued {
    fn conn(&mut self) -> &mut SqliteConnection {
        &mut self.0
    }
    async fn commit(self: Box<Self>) -> Result<(), sqlx::Error> {
        self.0.commit().await
    }
}

/// How the numbers begin a write.
pub fn begins(pool: &SqlitePool) -> Pin<Box<Begun<'_>>> {
    Box::pin(async move { Ok(Box::new(Queued(begin_write_in(pool).await?)) as Box<dyn Write>) })
}

impl FromRequestParts<AppState> for Visit {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Infallible> {
        let ClientKey(client) = ClientKey::from_request_parts(parts, state).await?;
        let path = counted_as(parts.uri.path()).into_owned();
        Ok(Visit::of(parts, path, client))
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
) -> StatusCode {
    let now = state.clock.now();
    let allowed = || state.beacon_limiter.allow(&client, now);
    state
        .bazdid
        .receive(&client, &headers, &body, now, counted_as, allowed)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_language_is_what_the_server_takes_for_one() {
        for code in ["fa", "ar", "en", "pt", "de", "EN", "Fa", "", "en "] {
            let known = crate::language::parse(code).is_some();
            assert_eq!(karb_visits::analytics::is_language(code), known, "{code:?}");
        }
    }
}
