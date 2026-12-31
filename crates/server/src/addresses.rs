//! Mounts the modules' addresses; names no module. Before a handler runs, in
//! this order: signed in (a person's address), module on, right.

use crate::api::auth::CurrentUser;
use crate::app::AppState;
use crate::forms::{ClientKey, too_many};
use crate::problem::Problem;
use crate::public::{base_ctx, not_found, server_error};
use axum::{
    Router,
    extract::{FromRequestParts, RawPathParams, State},
    http::{HeaderValue, Method, StatusCode, header, request::Parts},
    middleware::{from_fn, map_response},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use karb_core::address::{Answer, Declared, Refuse, Who};
use karb_core::{auth::Actor, command::CommandError, policy::Decision};
use minijinja::{Value, context};
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Adds one route per declared address, whatever the module's state. One
/// that takes a route already there is refused.
pub fn mount(state: &AppState, mut app: Router<AppState>) -> anyhow::Result<Router<AppState>> {
    for (module, address) in state.modules.addresses() {
        let (module, address) = (module.to_owned(), address.clone());
        let (route, private) = (address.path, address.private);
        let taken = format!("module {module}: the address {route} is taken by another route");
        let refused = |_| anyhow::anyhow!(taken.clone());
        if let Some(page) = address.page {
            let routes = crate::module_pages::routes(&module, &address, page);
            let merged = catch_unwind(AssertUnwindSafe(move || app.merge(routes)));
            app = merged.map_err(refused)?;
            continue;
        }
        let handler = move |State(state): State<AppState>, mut parts: Parts| {
            let (module, address) = (module.clone(), address.clone());
            async move { serve(state, &module, &address, &mut parts).await }
        };
        let mut one = Router::new().route(route, get(handler));
        if is_api(route) {
            one = one.layer(from_fn(crate::origin::same_origin));
        }
        if private {
            one = one.layer(map_response(crate::module_pages::private));
        }
        let merged = catch_unwind(AssertUnwindSafe(move || app.merge(one)));
        app = merged.map_err(refused)?;
    }
    Ok(app)
}

/// The dashboard's API: same origin asked, refusals as JSON.
fn is_api(path: &str) -> bool {
    path.starts_with("/v1/")
}

/// Who is calling, when the address lets them in.
async fn caller(
    state: &AppState,
    module: &str,
    who: Who,
    parts: &mut Parts,
) -> Result<(Actor, RawPathParams), Response> {
    let person = match who {
        Who::Person(_) => {
            let user = CurrentUser::from_request_parts(parts, state).await;
            Some(user.map_err(IntoResponse::into_response)?.0)
        }
        Who::Visitor(_) | Who::Anyone => None,
    };
    let params = RawPathParams::from_request_parts(parts, state).await;
    let params = params.map_err(IntoResponse::into_response)?;
    if !state.modules.is_enabled(module) {
        return Err(not_found(state).await);
    }
    match (who, person) {
        (Who::Person(rights), Some(user)) => {
            let mut denied = String::new();
            for right in rights {
                match state.policy.check(&user, right) {
                    Decision::Allow => return Ok((user, params)),
                    Decision::Deny { reason } => denied = reason,
                }
            }
            let denied = CommandError::Forbidden { reason: denied };
            Err(Problem::from(denied).into_response())
        }
        (Who::Visitor(right), _) => Ok((Actor::visitor(vec![right.to_owned()]), params)),
        // A page is mounted by `module_pages`; anyone runs no command here.
        (Who::Anyone, _) => Ok((Actor::visitor(Vec::new()), params)),
        (Who::Person(_), None) => Err(Problem::unauthorized().into_response()),
    }
}

async fn serve(state: AppState, module: &str, at: &Declared, parts: &mut Parts) -> Response {
    let (actor, params) = match caller(&state, module, at.who, parts).await {
        Ok(caller) => caller,
        Err(res) => return res,
    };
    let ctx = crate::module_pages::caller_ctx(&state, actor);
    let agent = parts.headers.get(header::USER_AGENT);
    let agent = agent.and_then(|v| v.to_str().ok()).unwrap_or("");
    let reads = state.read_pool.clone();
    let mut request = at.request(ctx, state.commands.clone(), reads, agent);
    let params = params.iter().map(|(k, v)| (k.to_owned(), v.to_owned()));
    request.params = params.collect();
    request.head = parts.method == Method::HEAD;
    // Asked only for an address that writes: it alone would note something.
    let writes = !at.writes_on_get().is_empty();
    request.forms_closed = writes && crate::sample_site::forms_closed(&state).await;
    let Ok(ClientKey(client)) = ClientKey::from_request_parts(parts, &state).await;
    request.called_from(&client);
    let what = at.path;
    match at.answer(request).await {
        Ok(Answer::Page {
            template,
            data,
            path,
        }) => {
            let data = Value::from(minijinja::value::Serde(&data));
            let (site, theme) = base_ctx(&state).await;
            let page = context! { path };
            let ctx = context! { site, theme, data, page, sent => false };
            match state.renderer.render(template, ctx) {
                Ok(html) => Html(html).into_response(),
                Err(e) => server_error(&state, template, &e),
            }
        }
        Ok(Answer::Published { .. }) => server_error(&state, what, &"is not a page"),
        Ok(Answer::Leave(url)) => match HeaderValue::from_str(&url) {
            Ok(url) if at.leaves_site => {
                (StatusCode::FOUND, [(header::LOCATION, url)]).into_response()
            }
            _ => server_error(&state, what, &"may not redirect there"),
        },
        Err(Refuse::NotFound) => not_found(&state).await,
        Err(Refuse::Command(e)) if is_api(what) => Problem::from(e).into_response(),
        Err(Refuse::Command(e)) => server_error(&state, what, &format!("{e:?}")),
        Err(Refuse::Failed(e)) => server_error(&state, what, &e),
        Err(Refuse::Full(wait)) => {
            let secs = wait.as_secs().max(1);
            if !is_api(what) {
                return too_many(&state, secs).await;
            }
            let after = [(header::RETRY_AFTER, HeaderValue::from(secs))];
            (after, Problem::rate_limited()).into_response()
        }
    }
}
