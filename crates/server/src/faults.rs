//! A handler that panics is a fault of ours: its caller gets a 500 like any
//! other, and the program goes on. The one place that says so, for every
//! route. What the panic said goes to the log as it always did (the panic
//! hook), never to the caller.

use crate::app::AppState;
use crate::problem::Problem;
use crate::public::server_error;
use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use futures_util::FutureExt;
use std::panic::AssertUnwindSafe;

pub async fn answer(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let api = req.uri().path().starts_with("/v1/");
    // Nothing of the request is used again after a panic.
    if let Ok(res) = AssertUnwindSafe(next.run(req)).catch_unwind().await {
        return res;
    }
    let why = "the handler panicked";
    match api {
        true => Problem::internal(&anyhow::anyhow!(why)).into_response(),
        false => server_error(&state, "a request", &why),
    }
}
