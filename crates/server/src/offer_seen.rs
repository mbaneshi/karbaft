//! Notes the first time a sent offer's page is opened. It is the server's: it
//! asks who is signed in, and it stands over the public pages.

use crate::app::AppState;
use axum::{
    extract::{FromRequestParts, Request, State},
    http::{Method, StatusCode, header},
    middleware::Next,
    response::Response,
};
use karb_core::auth::Actor;
use karb_core::ctx::Ctx;
use serde_json::json;

/// The token of an offer's page address, in the base language or a second.
fn offer_token(path: &str) -> Option<&str> {
    let (before, token) = path.rsplit_once("/proposal/")?;
    let plain = before.matches('/').count() <= 1
        && token.len() == 32
        && token.bytes().all(|b| b.is_ascii_hexdigit());
    plain.then_some(token)
}

/// Notes the first time a sent offer's page is opened: not by a link preview
/// or a bot, and not by someone signed in to the dashboard.
pub async fn offer_seen(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let token = offer_token(req.uri().path())
        .filter(|_| req.method() == Method::GET)
        .map(str::to_owned);
    let Some(token) = token else {
        return next.run(req).await;
    };
    let ua = req
        .headers()
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let person = !ua.is_empty() && !karb_core::address::Request::is_preview(ua);
    let (mut parts, body) = req.into_parts();
    let signed_in = crate::api::auth::CurrentUser::from_request_parts(&mut parts, &state)
        .await
        .is_ok();
    let res = next.run(Request::from_parts(parts, body)).await;
    if person && !signed_in && res.status() == StatusCode::OK {
        // The server's own note, not a command a visitor may run.
        let server = Ctx {
            lang: None,
            actor: Actor::job(&["crm:offer_open"]),
            clock: state.clock.clone(),
            ids: state.ids.clone(),
            cause: None,
        };
        if let Err(e) = state
            .commands
            .run(&server, "crm.offer.opened", json!({"token": token}))
            .await
        {
            tracing::warn!(code = e.code(), "an offer's opening was not noted");
        }
    }
    res
}
