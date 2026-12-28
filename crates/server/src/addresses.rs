//! A module's other addresses ([`Address`]): a signed-in person's look and a
//! visitor's link. Generic: this file names no module. A visitor's **form**
//! never comes here; it takes `crate::action`'s one path.

use crate::api::auth::CurrentUser;
use crate::app::AppState;
use crate::module_pages::private;
use crate::problem::Problem;
use crate::public::{base_ctx, not_found, server_error};
use axum::{
    Router,
    extract::{RawPathParams, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header},
    middleware,
    response::{Html, IntoResponse, Response},
    routing::get,
};
use karb_core::public_page::Address;
use karb_core::{auth::Actor, command::CommandError, ctx::Ctx};
use minijinja::{Value, context};

/// The routes of the other [`Address`]es. A module hands over names; who is
/// asking, what a preview fetch is and how the answer is sent are decided here.
pub fn routes(state: &AppState) -> Router<AppState> {
    let mut router = Router::new();
    for (module, address) in state.modules.addresses() {
        let (path, route) = match address {
            Address::Page(_) => continue,
            Address::Person {
                path,
                command,
                template,
            } => (
                format!("/v1{path}"),
                get(
                    move |State(state): State<AppState>,
                          CurrentUser(user): CurrentUser,
                          uri: Uri,
                          params: RawPathParams| async move {
                        person(&state, &module, command, template, user, &uri, &params).await
                    },
                ),
            ),
            Address::Link { path, command, to } => (
                path.to_owned(),
                get(
                    move |State(state): State<AppState>,
                          method: Method,
                          headers: HeaderMap,
                          params: RawPathParams| async move {
                        let ua = headers
                            .get(header::USER_AGENT)
                            .and_then(|v| v.to_str().ok());
                        let record = method == Method::GET
                            && !is_preview(ua.unwrap_or(""))
                            && !crate::sample_site::forms_closed(&state).await;
                        link(&state, command, to, &params, record).await
                    },
                ),
            ),
        };
        router = router.route(&path, route.layer(middleware::map_response(private)));
    }
    router
}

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

pub(crate) fn is_preview(user_agent: &str) -> bool {
    let ua = user_agent.to_ascii_lowercase();
    PREVIEW_AGENTS.iter().any(|p| ua.contains(p))
}

/// The address parameters as the command's input: a number where its schema
/// asks for one. `None` when one does not parse.
fn command_input(
    state: &AppState,
    command: &str,
    params: &RawPathParams,
) -> Option<serde_json::Map<String, serde_json::Value>> {
    let schema = state.commands.input_schema(command)?;
    let mut input = serde_json::Map::new();
    for (name, v) in params {
        let value = match schema["properties"][name]["type"].as_str() {
            Some("integer") => v.parse::<i64>().ok()?.into(),
            _ => v.into(),
        };
        input.insert(name.to_owned(), value);
    }
    Some(input)
}

fn ctx_of(state: &AppState, actor: Actor) -> Ctx {
    Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    }
}

async fn person(
    state: &AppState,
    module: &str,
    command: &str,
    template: &str,
    user: Actor,
    uri: &Uri,
    params: &RawPathParams,
) -> Result<Response, Problem> {
    let input = command_input(state, command, params).filter(|_| state.modules.is_enabled(module));
    let Some(input) = input else {
        return Ok(not_found(state).await);
    };
    let data = state
        .commands
        .run(&ctx_of(state, user), command, input.into())
        .await?;
    let data = Value::from(minijinja::value::Serde(&data));
    let (site, theme) = base_ctx(state).await;
    let page = context! { path => uri.path() };
    let ctx = context! { site, theme, data, page, sent => false };
    Ok(match state.renderer.render(template, ctx) {
        Ok(html) => Html(html).into_response(),
        Err(e) => server_error(state, template, &e),
    })
}

async fn link(
    state: &AppState,
    command: &str,
    to: &str,
    params: &RawPathParams,
    record: bool,
) -> Response {
    let permission = state.commands.permission(command).map(str::to_owned);
    let (Some(permission), Some(mut input)) = (permission, command_input(state, command, params))
    else {
        return not_found(state).await;
    };
    input.insert("record".to_owned(), record.into());
    let ctx = ctx_of(state, Actor::visitor(vec![permission]));
    match state.commands.run(&ctx, command, input.into()).await {
        Ok(out) => match out[to].as_str().map(HeaderValue::from_str) {
            Some(Ok(to)) => (StatusCode::FOUND, [(header::LOCATION, to)]).into_response(),
            _ => server_error(state, command, &"no address to send to"),
        },
        Err(
            CommandError::EntityNotFound
            | CommandError::NotFound(_)
            | CommandError::Forbidden { .. }
            | CommandError::ModuleDisabled
            | CommandError::ModuleUnknown,
        ) => not_found(state).await,
        Err(e) => server_error(state, command, &format!("{e:?}")),
    }
}
