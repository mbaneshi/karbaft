//! A module's other addresses ([`Address`]), and their only way in. Who is
//! asking, whether they may, what a preview fetch is and where an answer may
//! send are decided in this file, before and after the module's code, which
//! never sees the request. Generic: this file names no module.

use crate::api::auth::CurrentUser;
use crate::app::AppState;
use crate::forms;
use crate::module_pages::private;
use crate::problem::Problem;
use crate::public::{base_ctx, not_found, server_error};
use axum::{
    Form, Router,
    extract::{DefaultBodyLimit, Query, RawPathParams, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header},
    middleware,
    response::{Html, IntoResponse, Response},
    routing::get,
};
use karb_core::module_db::Read;
use karb_core::policy::Decision;
use karb_core::public_page::{Address, AddressRequest, Answer, Answering, AwayFrom, PageError};
use karb_core::{auth::Actor, auth::ActorKind, command::CommandError, ctx::Ctx};
use minijinja::{Value, context};
use std::collections::BTreeMap;

/// One address as the server holds it.
#[derive(Clone)]
struct Door {
    module: String,
    /// `None`: a visitor's address.
    permission: Option<&'static str>,
    form: bool,
    headers: &'static [&'static str],
    template: &'static str,
    away: Option<AwayFrom>,
    answer: Answering,
}

pub fn routes(state: &AppState) -> Router<AppState> {
    let mut router = Router::new();
    for (module, address) in state.modules.addresses() {
        let (path, permission, form, headers, template, away, answer) = match address {
            Address::Page(_) => continue,
            Address::Person {
                path,
                permission,
                form,
                headers,
                template,
                away,
                answer,
            } => {
                let path = format!("/v1{path}");
                (
                    path,
                    Some(permission),
                    form,
                    headers,
                    template,
                    away,
                    answer,
                )
            }
            Address::Visitor {
                path,
                headers,
                template,
                away,
                answer,
            } => (
                path.to_owned(),
                None,
                false,
                headers,
                template,
                away,
                answer,
            ),
        };
        let door = Door {
            module,
            permission,
            form,
            headers,
            template,
            away,
            answer,
        };
        let route = match permission {
            Some(_) => {
                let (read, send) = (door.clone(), door);
                let route = get(
                    move |State(state): State<AppState>,
                          CurrentUser(user): CurrentUser,
                          request: Parts| async move {
                        open(&state, &read, Some(user), request, None).await
                    },
                );
                if send.form {
                    route.post(
                        move |State(state): State<AppState>,
                              CurrentUser(user): CurrentUser,
                              request: Parts,
                              Form(form): Form<Vec<(String, String)>>| async move {
                            open(&state, &send, Some(user), request, Some(form)).await
                        },
                    )
                } else {
                    route
                }
            }
            None => get(
                move |State(state): State<AppState>, request: Parts| async move {
                    open(&state, &door, None, request, None).await
                },
            ),
        };
        // `route_layer`: a method the address does not take is refused as before.
        let route = route
            .route_layer(DefaultBodyLimit::max(forms::BODY_LIMIT))
            .route_layer(middleware::from_fn(crate::origin::same_origin))
            .route_layer(middleware::map_response(private));
        router = router.route(&path, route);
    }
    router
}

/// The parts of a request the checks read. It stays here.
type Parts = (
    Method,
    Uri,
    HeaderMap,
    RawPathParams,
    Query<BTreeMap<String, String>>,
);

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

fn header_of<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|v| v.to_str().ok())
}

async fn open(
    state: &AppState,
    door: &Door,
    user: Option<Actor>,
    request: Parts,
    form: Option<Vec<(String, String)>>,
) -> Result<Response, Problem> {
    let (method, uri, headers, params, query) = request;
    if let (Some(user), Some(permission)) = (&user, door.permission) {
        let person = user.kind == ActorKind::Human;
        if !person || !matches!(state.policy.check(user, permission), Decision::Allow) {
            return Err(CommandError::Forbidden {
                reason: format!("this needs {permission}"),
            }
            .into());
        }
    }
    if !state.modules.is_enabled(&door.module) {
        return Ok(not_found(state).await);
    }
    let ua = header_of(&headers, header::USER_AGENT.as_str()).unwrap_or("");
    let note_visit =
        method != Method::HEAD && !is_preview(ua) && !crate::sample_site::forms_closed(state).await;
    let ctx = Ctx {
        lang: None,
        actor: user.unwrap_or_else(|| Actor::visitor(Vec::new())),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let pairs = |p: (&str, &str)| (p.0.to_owned(), p.1.to_owned());
    let declared = door
        .headers
        .iter()
        .filter_map(|name| header_of(&headers, name).map(|v| (*name, v.to_owned())));
    let asked = AddressRequest {
        ctx: ctx.clone(),
        params: params.iter().map(pairs).collect(),
        query: query.0,
        form: form.unwrap_or_default(),
        headers: declared.collect(),
        note_visit,
    };
    let sent = method == Method::POST;
    let answered = match Read::begin(&state.read_pool).await {
        Ok(mut read) => (door.answer)(&mut read, asked).await,
        Err(e) => Err(PageError::Failed(e.into())),
    };
    Ok(match answered {
        Ok(a) => send(state, door, ctx, &uri, sent, a).await?,
        Err(PageError::NotFound) => not_found(state).await,
        Err(PageError::Failed(e)) => server_error(state, &door.module, &e),
    })
}

fn to(state: &AppState, status: StatusCode, to: &str) -> Response {
    match HeaderValue::from_str(to) {
        Ok(to) => (status, [(header::LOCATION, to)]).into_response(),
        Err(e) => server_error(state, "redirect", &e),
    }
}

async fn page(
    state: &AppState,
    door: &Door,
    uri: &Uri,
    data: serde_json::Value,
    errors: BTreeMap<String, String>,
) -> Response {
    let data = Value::from(minijinja::value::Serde(&data));
    let (site, theme) = base_ctx(state).await;
    let at = context! { path => uri.path() };
    let ctx = context! { site, theme, data, errors, page => at, sent => false };
    match state.renderer.render(door.template, ctx) {
        Ok(html) => Html(html).into_response(),
        Err(e) => server_error(state, door.template, &e),
    }
}

/// The address [`Answer::Away`] leads to: the declared field of the record
/// `key` finds, read here. Nothing the request or the module's code holds can
/// be it.
async fn kept_address(state: &AppState, door: &Door, key: &str) -> Response {
    let Some((record, by, field)) = door.away else {
        return server_error(state, &door.module, &"the address declares no away");
    };
    let Some(def) = state.modules.entity(record) else {
        return server_error(state, &door.module, &"no such record type");
    };
    // The names were checked at boot; written out so an index on `by` is used.
    let found: Result<Option<Option<String>>, _> =
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT json_extract(data, '$.{field}') FROM {} \
             WHERE json_extract(data, '$.{by}') = ?1 AND json_extract(data, '$.{by}') != ''",
            def.table
        )))
        .bind(key)
        .fetch_optional(&state.read_pool)
        .await;
    match found {
        Ok(Some(Some(at))) if at.starts_with("https://") => to(state, StatusCode::FOUND, &at),
        Ok(None) => not_found(state).await,
        Ok(Some(_)) => server_error(state, &door.module, &"the record holds no https address"),
        Err(e) => server_error(state, &door.module, &e),
    }
}

/// Runs the command an [`Answer::Run`] names, as whoever asked. `Some` is the
/// response when it may not or did not run.
async fn run(
    state: &AppState,
    door: &Door,
    mut ctx: Ctx,
    sent: bool,
    command: &str,
    input: serde_json::Value,
) -> Option<Response> {
    let mine = command.starts_with(&format!("{}.", door.module));
    if door.permission.is_none() {
        let permission = state.commands.visitor_permission(command);
        let Some(permission) = permission.filter(|_| mine) else {
            let why = "not the module's visitor command";
            return Some(server_error(state, command, &why));
        };
        ctx.actor = Actor::visitor(vec![permission.to_owned()]);
    } else if !mine || !sent {
        let why = "not the module's command, or not a sent form";
        return Some(server_error(state, command, &why));
    }
    match state.commands.run(&ctx, command, input).await {
        Ok(_) => None,
        Err(
            CommandError::EntityNotFound
            | CommandError::NotFound(_)
            | CommandError::Forbidden { .. }
            | CommandError::ModuleDisabled
            | CommandError::ModuleUnknown,
        ) => Some(not_found(state).await),
        Err(e) => Some(server_error(state, command, &format!("{e:?}"))),
    }
}

fn on_this_site(at: &str) -> bool {
    at.starts_with('/')
        && !at.starts_with("//")
        && !at.contains(|c: char| c == '\\' || c.is_control())
}

async fn send(
    state: &AppState,
    door: &Door,
    ctx: Ctx,
    uri: &Uri,
    sent: bool,
    answer: Answer,
) -> Result<Response, Problem> {
    let answer = match answer {
        Answer::Run {
            command,
            input,
            then,
        } => {
            if let Some(refused) = run(state, door, ctx, sent, command, input).await {
                return Ok(refused);
            }
            *then
        }
        other => other,
    };
    Ok(match answer {
        Answer::Page(data) => page(state, door, uri, data, BTreeMap::new()).await,
        Answer::Refused { data, errors } => {
            let mut res = page(state, door, uri, data, errors).await;
            if res.status() == StatusCode::OK {
                *res.status_mut() = StatusCode::UNPROCESSABLE_ENTITY;
            }
            res
        }
        // A path on this site only: `//host` would leave it.
        Answer::See(at) if on_this_site(&at) => to(state, StatusCode::SEE_OTHER, &at),
        Answer::See(_) => server_error(state, &door.module, &"the address is not on this site"),
        Answer::Away(key) => kept_address(state, door, &key).await,
        Answer::Run { .. } => server_error(state, &door.module, &"one command an answer"),
        Answer::Json(v) => axum::Json(v).into_response(),
        Answer::File {
            content_type,
            bytes,
        } => (
            [
                (header::CONTENT_TYPE, content_type),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            ],
            bytes,
        )
            .into_response(),
    })
}
