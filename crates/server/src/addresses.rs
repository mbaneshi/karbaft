//! Mounts the modules' addresses; names no module. Before a handler runs, in
//! this order: signed in (a person's address), module on, right.

use crate::api::auth::CurrentUser;
use crate::app::AppState;
use crate::end_users::Subject;
use crate::problem::Problem;
use crate::public::{base_ctx, not_found, server_error};
use axum::{
    Json, Router,
    extract::{FromRequestParts, RawPathParams, State},
    http::{HeaderValue, Method, StatusCode, header, request::Parts},
    middleware::{from_fn, map_response},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use karb_core::address::{Answer, Declared, Refuse, Takes, Who};
use karb_core::{auth::Actor, command::CommandError, policy::Decision};
use minijinja::{Value, context};
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::RwLock;

/// Adds one route per declared address, whatever the module's state. One
/// that takes a route already there is refused.
pub fn mount(state: &AppState, mut app: Router<AppState>) -> anyhow::Result<Router<AppState>> {
    for (module, address) in state.modules.addresses() {
        let (module, address) = (module.to_owned(), address.clone());
        let (route, private) = (address.path, address.private);
        if private {
            private_address(route);
        }
        let taken = format!("module {module}: the address {route} is taken by another route");
        let refused = |_| anyhow::anyhow!(taken.clone());
        let plain =
            address.takes == Takes::Nothing && address.method == karb_core::address::Method::Get;
        anyhow::ensure!(
            plain,
            "module {module}: {route} takes data, which is not built yet"
        );
        let member = matches!(address.who, Who::Member(_));
        anyhow::ensure!(
            !(member && address.page.is_some()),
            "module {module}: {route}: a page for a signed-in customer is not built yet"
        );
        // A customer writes by POST, never by opening a link.
        anyhow::ensure!(
            !(member && !address.writes_on_get().is_empty()),
            "module {module}: {route}: a customer's address writes nothing on a GET"
        );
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
        // What a customer is told is theirs alone, declared or not.
        if private || member {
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
) -> Result<(Actor, Option<String>, RawPathParams), Response> {
    let mut member = None;
    let person = match who {
        Who::Person(_) => {
            let user = CurrentUser::from_request_parts(parts, state).await;
            Some(user.map_err(IntoResponse::into_response)?.0)
        }
        Who::Visitor(_) | Who::Anyone => None,
        // The customer's own session, read before anything else of the call.
        Who::Member(_) => {
            let subject = Subject::from_request_parts(parts, state).await;
            member = Some(subject.map_err(IntoResponse::into_response)?.0);
            None
        }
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
                    Decision::Allow => return Ok((user, None, params)),
                    Decision::Deny { reason } => denied = reason,
                }
            }
            let denied = CommandError::Forbidden { reason: denied };
            Err(Problem::from(denied).into_response())
        }
        (Who::Visitor(right) | Who::Member(right), _) => {
            Ok((Actor::visitor(vec![right.to_owned()]), member, params))
        }
        // A page is mounted by `module_pages`; anyone runs no command here.
        (Who::Anyone, _) => Ok((Actor::visitor(Vec::new()), None, params)),
        (Who::Person(_), None) => Err(Problem::unauthorized().into_response()),
    }
}

async fn serve(state: AppState, module: &str, at: &Declared, parts: &mut Parts) -> Response {
    let (actor, member, params) = match caller(&state, module, at.who, parts).await {
        Ok(caller) => caller,
        Err(res) => return res,
    };
    let ctx = crate::module_pages::caller_ctx(&state, actor);
    let agent = parts.headers.get(header::USER_AGENT);
    let agent = agent.and_then(|v| v.to_str().ok()).unwrap_or("");
    let reads = state.read_pool.clone();
    let mut request = at.request(ctx, state.commands.clone(), reads, agent, member);
    let params = params.iter().map(|(k, v)| (k.to_owned(), v.to_owned()));
    request.params = params.collect();
    request.head = parts.method == Method::HEAD;
    // Asked only for an address that writes: it alone would note something.
    let writes = !at.writes_on_get().is_empty();
    request.forms_closed = writes && crate::sample_site::forms_closed(&state).await;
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
        // A person's data is never kept by anyone on the way.
        Ok(Answer::Data { status, body }) => match StatusCode::from_u16(status) {
            Ok(code) if code.is_success() => {
                // 204 and 205 carry nothing, so no body and no type for one.
                let mut res = match code {
                    StatusCode::NO_CONTENT | StatusCode::RESET_CONTENT => code.into_response(),
                    _ => (code, Json(body)).into_response(),
                };
                if matches!(at.who, Who::Person(_)) {
                    let none = HeaderValue::from_static("no-store");
                    res.headers_mut().insert(header::CACHE_CONTROL, none);
                }
                res
            }
            _ => server_error(&state, what, &"an error is a Refuse, not data"),
        },
        Err(Refuse::Full(wait)) => {
            let seconds = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
            let after = [(header::RETRY_AFTER, seconds.max(1).to_string())];
            (after, Problem::rate_limited()).into_response()
        }
        Err(Refuse::NotFound) if is_api(what) => {
            let none = "there is nothing here";
            Problem::new(StatusCode::NOT_FOUND, "not_found", none).into_response()
        }
        Err(Refuse::NotFound) => not_found(&state).await,
        Err(Refuse::Command(e)) if is_api(what) => Problem::from(e).into_response(),
        // What is not there, or not the caller's, is the same page.
        Err(Refuse::Command(CommandError::EntityNotFound)) => not_found(&state).await,
        Err(Refuse::Command(e)) => server_error(&state, what, &format!("{e:?}")),
        Err(Refuse::Failed(e)) if is_api(what) => {
            Problem::internal(&anyhow::anyhow!("{what}: {e}")).into_response()
        }
        Err(Refuse::Failed(e)) => server_error(&state, what, &e),
    }
}

/// The route patterns of the addresses that say `private()`. Such an address
/// is counted by its pattern, never by what was asked.
static PRIVATE: RwLock<BTreeSet<&'static str>> = RwLock::new(BTreeSet::new());

fn private_address(pattern: &'static str) {
    PRIVATE.write().expect("private lock").insert(pattern);
}

/// The private pattern `path` falls under, with its language prefix.
fn private_pattern(path: &str) -> Option<String> {
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    let fits = |pattern: &str, path: &[&str]| {
        let mut left = path.iter();
        for part in pattern.split('/').filter(|s| !s.is_empty()) {
            if part.starts_with("{*") {
                return left.next().is_some();
            }
            let held = left.next();
            if !held.is_some_and(|s| part.contains('{') || part == *s) {
                return false;
            }
        }
        left.next().is_none()
    };
    let patterns = PRIVATE.read().expect("private lock");
    patterns.iter().find_map(|pattern| {
        if fits(pattern, &segments) {
            return Some((*pattern).to_owned());
        }
        let (first, rest) = segments.split_first()?;
        let under = crate::analytics::is_language(first) && fits(pattern, rest);
        under.then(|| format!("/{first}{pattern}"))
    })
}

/// The address as the visit numbers may keep it: without query and fragment,
/// and a private one as its pattern.
pub(crate) fn counted_as(raw: &str) -> Cow<'_, str> {
    let p = raw.split(['?', '#']).next().unwrap_or("");
    private_pattern(p).map_or(Cow::Borrowed(p), Cow::Owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_private_address_is_counted_by_its_pattern() {
        private_address("/held/{key}/of/{n}");
        private_address("/kept/{*rest}");
        let held = "/held/{key}/of/{n}";
        assert_eq!(counted_as("/held/k3y/of/2/?sent=1"), held);
        assert_eq!(counted_as("/en/held/k3y/of/2"), format!("/en{held}"));
        assert_eq!(counted_as("/kept/a/b"), "/kept/{*rest}");
        assert_eq!(counted_as("/held/k3y"), "/held/k3y");
    }
}
