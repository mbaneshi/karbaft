//! Where the server meets the visitor numbers (`crate::analytics`,
//! `crate::bazdid`): what only the server knows, a request's client address,
//! its limits and the site's state, is handed to them here, so they name
//! none of it.

use crate::analytics::{self, Visit};
use crate::app::AppState;
use crate::bazdid::beacon;
use crate::forms::ClientKey;
use axum::{
    Router,
    body::Bytes,
    extract::{DefaultBodyLimit, FromRequestParts, State},
    http::{HeaderMap, StatusCode, request::Parts},
    routing::post,
};
use std::convert::Infallible;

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
        analytics::count(&state.analytics, &state.bazdid, visit, state.clock.now());
    }
}

/// `POST /a/e`, outside `/v1`: same origin, no sign-in.
pub fn public_routes() -> Router<AppState> {
    let limit = DefaultBodyLimit::max(beacon::BODY_LIMIT);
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
    beacon::receive(&state.bazdid, &client, &headers, &body, now, allowed)
}
