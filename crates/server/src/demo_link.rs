//! The public demo tracking link `GET /d/{tag}` (revenue circulation S3).
//!
//! The route checks the tag's shape itself, so a junk tag never reaches the
//! write lock, then runs the visitor command `crm.demo_link.open` and sends a
//! `302` to exactly the `demo_url` it returned: nothing from the request
//! (`?next=`, `Host`) can change the target. A `HEAD` or a link-preview agent
//! is redirected but not recorded.

use crate::app::AppState;
use crate::public::{not_found, server_error};
use axum::{
    Router,
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use karb_core::{auth::Actor, command::CommandError, ctx::Ctx};
use serde_json::json;

/// The permission the visitor actor carries.
const OPEN: &str = "crm:demo_open";

/// Substrings (lower case) of agents that only fetch a link to show a preview.
/// `curl` is deliberately absent: the founder tests the link with it.
const PREVIEW_AGENTS: &[&str] = &[
    "bot",
    "whatsapp",
    "facebookexternalhit",
    "telegrambot",
    "bale",
    "preview",
    "crawler",
    "spider",
    "slack",
];

pub fn routes() -> Router<AppState> {
    Router::new().route("/d/{tag}", get(open))
}

pub(crate) fn is_preview(user_agent: &str) -> bool {
    let ua = user_agent.to_ascii_lowercase();
    PREVIEW_AGENTS.iter().any(|p| ua.contains(p))
}

fn tag_shape_ok(tag: &str) -> bool {
    tag.len() == 12 && tag.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn visitor(state: &AppState) -> Ctx {
    Ctx {
        lang: None,
        actor: Actor::visitor(vec![OPEN.to_owned()]),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    }
}

pub(crate) async fn with_headers(mut res: Response) -> Response {
    let h = res.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    h.insert("x-robots-tag", HeaderValue::from_static("noindex"));
    res
}

async fn open(
    State(state): State<AppState>,
    Path(tag): Path<String>,
    method: Method,
    headers: HeaderMap,
) -> Response {
    if !tag_shape_ok(&tag) {
        return with_headers(not_found(&state).await).await;
    }
    let ua = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    // A public sample notes nothing about a visitor.
    let record =
        method == Method::GET && !is_preview(ua) && !crate::sample_site::forms_closed(&state).await;
    let out = state
        .commands
        .run(
            &visitor(&state),
            "crm.demo_link.open",
            json!({"tag": tag, "record": record}),
        )
        .await;
    let res = match out {
        Ok(v) => match v["demo_url"]
            .as_str()
            .and_then(|u| HeaderValue::from_str(u).ok())
        {
            Some(loc) => {
                let mut r = StatusCode::FOUND.into_response();
                r.headers_mut().insert(header::LOCATION, loc);
                r
            }
            None => server_error(&state, "demo link", &"no demo_url"),
        },
        Err(
            CommandError::EntityNotFound
            | CommandError::NotFound(_)
            | CommandError::Forbidden { .. }
            | CommandError::ModuleDisabled
            | CommandError::ModuleUnknown,
        ) => not_found(&state).await,
        Err(e) => server_error(&state, "demo link", &format!("{e:?}")),
    };
    with_headers(res).await
}
