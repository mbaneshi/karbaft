//! Mounts the modules' addresses; names no module. Before a handler runs, in
//! this order: signed in (a person's address), module on, right.

use crate::api::auth::CurrentUser;
use crate::app::AppState;
use crate::app_mounts::none_match;
use crate::end_users::{MaybeSubject, Subject};
use crate::forms::too_many;
use crate::limiter::ClientKey;
use crate::module_pages::{on_this_site, see};
use crate::problem::Problem;
use crate::public::{base_ctx, counted, not_found, old_address_or, server_error};
use axum::{
    Json, Router,
    body::Body,
    extract::Query,
    extract::{FromRequestParts, RawPathParams, Request, State},
    http::{HeaderValue, Method, StatusCode, Uri, header, request::Parts},
    middleware::{from_fn, map_response},
    response::{Html, IntoResponse, Response},
    routing::{MethodFilter, on},
};
use karb_core::address::{
    Answer, Declared, KeyHolder, Refuse, Takes, Who, page_status, picture_type, text_type,
};
use karb_core::{
    auth::{self, Actor, ActorKind},
    command::{CommandError, FieldErrors},
    end_user,
    policy::Decision,
    storage::content,
};
use karb_visits::analytics::Visit;
use minijinja::{Value, context};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, RwLock};
use std::time::Duration;

/// Adds one route per declared address, whatever the module's state. One
/// that takes a route already there is refused.
pub fn mount(state: &AppState, mut app: Router<AppState>) -> anyhow::Result<Router<AppState>> {
    // A path is one module's: it alone may answer a second method on it.
    let mut owners = HashMap::new();
    rights_apart(&state.modules.addresses())?;
    let all = state.modules.addresses();
    for (module, address) in all.iter().copied() {
        // A customer's side of the files is no route: the host leads there.
        if address.path.starts_with(karb_files::OWN) {
            continue;
        }
        let own = customers_side(&all, address).map(|(m, a)| Arc::new((m.to_owned(), a.clone())));
        let (module, address) = (module.to_owned(), address.clone());
        let (route, private) = (address.path, address.private);
        if private {
            private_address(route);
        }
        let taken = format!("module {module}: the address {route} is taken by another route");
        let refused = |_| anyhow::anyhow!(taken.clone());
        said(&address).map_err(|why| anyhow::anyhow!("module {module}: {route} {why}"))?;
        match owners.insert(route, module.clone()) {
            Some(owner) if owner != module => anyhow::bail!(taken.clone()),
            Some(_) => {}
            None => free(&app, route).map_err(refused)?,
        }
        let member = matches!(address.who, Who::Member(_));
        let may_be = matches!(address.who, Who::MaybeMember(_));
        if let Some(page) = address.page {
            let routes = crate::module_pages::routes(&module, &address, page);
            let merged = catch_unwind(AssertUnwindSafe(move || app.merge(routes)));
            app = merged.map_err(refused)?;
            continue;
        }
        let reads = address.method == karb_core::address::Method::Get;
        let asked = match address.method {
            karb_core::address::Method::Get => MethodFilter::GET,
            karb_core::address::Method::Post => MethodFilter::POST,
            karb_core::address::Method::Put => MethodFilter::PUT,
            karb_core::address::Method::Delete => MethodFilter::DELETE,
        };
        let old = may_be_old(&address);
        let handler = move |State(state): State<AppState>, request: Request| {
            let (module, address, own) = (module.clone(), address.clone(), own.clone());
            let uri = request.uri().clone();
            async move {
                let res = match address.path.starts_with(STORAGE) {
                    true => led(state.clone(), (&module, &address), own.as_deref(), request).await,
                    false => serve(state.clone(), &module, &address, request).await,
                };
                match old {
                    true => old_address_or(&state, &uri, res).await,
                    false => res,
                }
            }
        };
        let mut served = on(asked, handler);
        // What is not a read is asked for the same origin, by the kernel.
        if !reads && !is_api(route) {
            served = served.route_layer(from_fn(crate::origin::same_origin));
        }
        let mut one = Router::new().route(route, served);
        if is_api(route) {
            one = one.layer(from_fn(crate::origin::same_origin));
        }
        // What a customer is told is theirs alone, declared or not.
        if private || member {
            one = one.layer(map_response(crate::module_pages::private));
        } else if may_be {
            // The answer hangs on who asked, refusals and faults too.
            one = one.layer(map_response(not_kept));
        }
        let merged = catch_unwind(AssertUnwindSafe(move || app.merge(one)));
        app = merged.map_err(refused)?;
    }
    Ok(app)
}

/// The files' addresses, which a person and a customer ask alike.
const STORAGE: &str = "/v1/storage/";

/// The same address as a customer has it, when they have one.
fn customers_side<'a>(
    all: &[(&'a str, &'a Declared)],
    at: &Declared,
) -> Option<(&'a str, &'a Declared)> {
    let rest = at.path.strip_prefix(STORAGE)?;
    let theirs = format!("{}/{rest}", karb_files::OWN);
    let same = |a: &Declared| a.path == theirs && a.method == at.method;
    all.iter().copied().find(|(_, a)| same(a))
}

/// A call to the files: a person's goes on, a customer's goes to their own
/// address, and what has none they may not do.
async fn led(
    state: AppState,
    (module, at): (&str, &Declared),
    own: Option<&(String, Declared)>,
    request: Request,
) -> Response {
    use crate::api::storage_small::{Asks, who_asks};
    let (mut parts, body) = request.into_parts();
    let asks = who_asks(&mut parts, &state).await;
    let request = Request::from_parts(parts, body);
    match (asks, own) {
        (Ok(Asks::Person(_)), _) => serve(state, module, at, request).await,
        (Ok(Asks::Customer(_)), Some((module, at))) => serve(state, module, at, request).await,
        (Ok(Asks::Customer(_)), None) => Problem::forbidden().into_response(),
        (Err(refused), _) => refused.into_response(),
    }
}

/// Whether a "not found" of this address asks the owner's list of old addresses
/// first, the module on or off: a deleted row and a module that is gone are the
/// same to a visitor. Only what anyone reads (a GET, a HEAD with it: a send
/// answered 301 would lose its body): never the API, nor an address
/// that is one visitor's own (a token, a cart, a step of something begun).
pub(crate) fn may_be_old(at: &Declared) -> bool {
    let own = at.private || at.begun || at.path.contains("{token}");
    let own = own || karb_visits::analytics::is_private(at.path);
    let reads = at.method == karb_core::address::Method::Get;
    reads && at.who == Who::Anyone && !is_api(at.path) && !own
}

/// A customer's right opens a door to customers alone: a command that accepts
/// a visitor is out of everyone else's reach by it.
fn rights_apart(all: &[(&str, &Declared)]) -> anyhow::Result<()> {
    for (_, member) in all {
        let (Who::Member(right) | Who::MaybeMember(right)) = member.who else {
            continue;
        };
        let path = member.path;
        anyhow::ensure!(
            !right.ends_with(":intake"),
            "the address {path} is for customers: its right {right} is an intake right"
        );
        anyhow::ensure!(
            right != crate::booking::VISIT,
            "the address {path} is for customers: its right {right} is a visitor's"
        );
        if let Some((_, open)) = all.iter().find(|(_, a)| a.who == Who::Visitor(right)) {
            let open = open.path;
            anyhow::bail!(
                "the addresses {path} and {open} share the right {right}: \
                 one is for customers, one for any visitor"
            );
        }
    }
    Ok(())
}

/// That no route stands at `path` yet, under any method: the router would let
/// a second method join one that does.
fn free(app: &Router<AppState>, path: &str) -> std::thread::Result<()> {
    let every = MethodFilter::GET
        .or(MethodFilter::POST)
        .or(MethodFilter::PUT)
        .or(MethodFilter::PATCH)
        .or(MethodFilter::DELETE);
    let probe = Router::new().route(path, on(every, || async {}));
    let app = app.clone();
    catch_unwind(AssertUnwindSafe(move || drop(app.merge(probe))))
}

/// Whether what an address says of its method and body can be served.
fn said(at: &Declared) -> Result<(), &'static str> {
    use karb_core::address::Method;
    let (reads, bare) = (at.method == Method::Get, at.takes == Takes::Nothing);
    // A form of one page may lead to another, which draws what came of it.
    let sent = at.method == Method::Post
        && matches!((at.takes, at.who), (Takes::Form(_), Who::Visitor(_)));
    let bare_page = at.page.is_none_or(|p| p.intake.is_none()) && at.runs.is_none();
    if at.page.is_some() && !(reads && bare) && !(sent && bare_page) {
        return Err("is a page, which says neither method nor body");
    }
    if reads && !bare {
        return Err("is a GET, which takes no body");
    }
    if at.who == Who::Key && !is_api(at.path) {
        return Err("takes a key, and a key is used under /v1/ only");
    }
    if at.who == Who::Anyone && !(reads && bare) {
        return Err("is for anyone, who changes nothing but by a page's form");
    }
    let signed = !reads && matches!(at.takes, Takes::Bytes(_)) && is_api(at.path);
    if at.who == Who::Machine && !signed {
        return Err("is for a machine, which sends signed bytes by POST under /v1/");
    }
    let member = matches!(at.who, Who::Member(_) | Who::MaybeMember(_));
    // A customer writes by POST, never by opening a link.
    if member && !at.writes_on_get().is_empty() {
        return Err("is a customer's address, which writes nothing on a GET");
    }
    Ok(())
}

/// The body, read no further than the address takes.
async fn received(takes: Takes, parts: &Parts, body: Body) -> Result<Vec<u8>, Response> {
    let (limit, kind) = match takes {
        Takes::Nothing | Takes::Bytes(_) => return Ok(Vec::new()),
        Takes::Json(limit) => (limit, "application/json"),
        Takes::Form(limit) => (limit, "application/x-www-form-urlencoded"),
    };
    let said = parts.headers.get(header::CONTENT_TYPE);
    let said = said.and_then(|v| v.to_str().ok()).unwrap_or("");
    let said = said.split(';').next().unwrap_or("").trim();
    if !said.eq_ignore_ascii_case(kind) {
        let status = StatusCode::UNSUPPORTED_MEDIA_TYPE;
        let why = format!("this address takes {kind}");
        return Err(Problem::new(status, "request.media_type", why).into_response());
    }
    let read = axum::body::to_bytes(body, limit).await;
    read.map(|bytes| bytes.to_vec()).map_err(|_| {
        let status = StatusCode::PAYLOAD_TOO_LARGE;
        let why = "the body is too large or was cut off";
        Problem::new(status, "request.body", why).into_response()
    })
}

/// The dashboard's API: same origin asked, refusals as JSON.
fn is_api(path: &str) -> bool {
    path.starts_with("/v1/")
}

/// The "not found" of an address under `/v1/`.
fn nothing_here() -> Response {
    let none = "there is nothing here";
    Problem::new(StatusCode::NOT_FOUND, "not_found", none).into_response()
}

/// A key that does not work: the answer never says why.
fn no_key() -> Response {
    let bearer = [(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"))];
    (bearer, Problem::unauthorized()).into_response()
}

/// The person's agent a key stands for, and what the module says of the key.
async fn keyed(
    state: &AppState,
    at: &Declared,
    parts: &Parts,
) -> Result<(Actor, KeyHolder), Response> {
    let said = parts.headers.get(header::AUTHORIZATION);
    let token = said
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .ok_or_else(no_key)?;
    let holder = match at.key(state.clock.now(), token).await {
        Ok(Some(holder)) => holder,
        Ok(None) => return Err(no_key()),
        Err(e) => {
            tracing::warn!(error = %e, "access key lookup failed");
            return Err(no_key());
        }
    };
    match auth::user_by_id(&state.pool, &holder.person).await {
        // A key acts for a person, with the permissions they hold now.
        Ok(Some(user)) if user.kind == ActorKind::Human => Ok((Actor::agent_for(&user), holder)),
        Ok(_) => Err(no_key()),
        Err(e) => {
            tracing::warn!(error = %e, "access key user lookup failed");
            Err(no_key())
        }
    }
}

/// Who is calling, when the address lets them in.
async fn caller(
    state: &AppState,
    module: &str,
    at: &Declared,
    parts: &mut Parts,
) -> Result<(Actor, RawPathParams), Response> {
    let who = at.who;
    let mut member = None;
    let person = match who {
        Who::Person(_) | Who::Staff => {
            let user = CurrentUser::from_request_parts(parts, state).await;
            Some(user.map_err(IntoResponse::into_response)?.0)
        }
        Who::Visitor(_) | Who::Anyone | Who::Key | Who::Machine => None,
        // The customer's own session, read before anything else of the call.
        Who::Member(_) => {
            let subject = Subject::from_request_parts(parts, state).await;
            member = Some(subject.map_err(IntoResponse::into_response)?.0);
            None
        }
        // The same session, when there is one.
        Who::MaybeMember(_) => {
            let subject = MaybeSubject::from_request_parts(parts, state).await;
            member = subject.map_err(IntoResponse::into_response)?.0;
            None
        }
    };
    let params = RawPathParams::from_request_parts(parts, state).await;
    let params = params.map_err(IntoResponse::into_response)?;
    // After a subscription ends staff still read, as they do the records.
    let staff_reads =
        only_reads(who, &parts.method, at.writes_on_get()) && state.modules.open_to_read(module);
    if !state.modules.is_enabled(module) && !staff_reads {
        // The demo door of a switched-off module still asks the owner's old
        // addresses, as the server's route did. Goes when every public 404
        // asks them.
        if parts.uri.path().starts_with("/demo/") {
            let (method, uri) = (parts.method.clone(), parts.uri.clone());
            return Err(crate::public::fallback(State(state.clone()), method, uri).await);
        }
        // By whom the address is for, not by who happens to be signed in: a
        // public address answers everyone alike.
        return Err(match who {
            // Nothing is checked while off, so nothing is told apart.
            Who::Machine => StatusCode::UNAUTHORIZED.into_response(),
            Who::Person(_) | Who::Staff | Who::Key => Problem::module_disabled().into_response(),
            Who::Visitor(_) | Who::Anyone | Who::Member(_) | Who::MaybeMember(_) => {
                match is_api(parts.uri.path()) {
                    true => nothing_here(),
                    false => not_found(state).await,
                }
            }
        });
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
        (Who::Visitor(right) | Who::Member(right), _) => {
            let right = vec![right.to_owned()];
            let actor = match member {
                Some(id) => end_user::actor(&id, right),
                None => Actor::visitor(right),
            };
            Ok((actor, params))
        }
        // Nobody signed in holds no right.
        (Who::MaybeMember(right), _) => {
            let actor = match member {
                Some(id) => end_user::actor(&id, vec![right.to_owned()]),
                None => Actor::visitor(Vec::new()),
            };
            Ok((actor, params))
        }
        // A page is mounted by `module_pages`; anyone runs no command here.
        // A machine is nobody here; the module checks its signature.
        (Who::Anyone | Who::Machine, _) => Ok((Actor::visitor(Vec::new()), params)),
        (Who::Staff, Some(user)) => Ok((user, params)),
        (Who::Person(_) | Who::Staff, None) => Err(Problem::unauthorized().into_response()),
        // Answered by `keyed`, never here.
        (Who::Key, _) => Err(no_key()),
    }
}

/// The query as a map. Under `/v1/` a key that comes twice is refused: taken
/// once, "only these" would be answered with other than was asked. At a page's
/// address the last one counts, as at the pages: a link with a tag twice still
/// opens. Reading texts does not fail today; if it ever does, that is refused
/// under `/v1/`, not taken as no query, and a page answers as with none.
fn one_of_each(uri: &Uri) -> Result<BTreeMap<String, String>, FieldErrors> {
    let why = "the query cannot be read";
    let pairs = match Query::<Vec<(String, String)>>::try_from_uri(uri) {
        Ok(Query(pairs)) => pairs,
        Err(_) if is_api(uri.path()) => {
            return Err(FieldErrors::root("invalid", why.to_owned()));
        }
        Err(_) => Vec::new(),
    };
    let mut query = BTreeMap::new();
    for (key, value) in pairs {
        if query.insert(key.clone(), value).is_some() && is_api(uri.path()) {
            let mut twice = FieldErrors::default();
            let why = format!("{why}: this key comes twice");
            twice.insert(format!("/{key}"), "invalid".to_owned(), why);
            return Err(twice);
        }
    }
    Ok(query)
}

/// Whether the call is a signed-in member of staff's. A new kind of caller does
/// not compile until it is said here.
fn staffs(who: Who) -> bool {
    match who {
        Who::Person(_) | Who::Staff => true,
        Who::Visitor(_)
        | Who::Anyone
        | Who::Member(_)
        | Who::MaybeMember(_)
        | Who::Key
        | Who::Machine => false,
    }
}

/// Whether such a call is staff only looking. A new kind of caller does not
/// compile until it is said here.
fn only_reads(who: Who, method: &Method, writes_on_get: &[&str]) -> bool {
    staffs(who) && matches!(*method, Method::GET | Method::HEAD) && writes_on_get.is_empty()
}

/// Whether an answer of such an address is one caller's own. A new kind of
/// caller does not compile until it is said here.
fn one_callers_own(who: Who) -> bool {
    match who {
        Who::Person(_)
        | Who::Staff
        | Who::Member(_)
        | Who::MaybeMember(_)
        | Who::Key
        | Who::Machine => true,
        Who::Visitor(_) | Who::Anyone => false,
    }
}

/// Never kept by anyone on the way.
async fn not_kept(mut res: Response) -> Response {
    let none = HeaderValue::from_static("no-store");
    res.headers_mut().insert(header::CACHE_CONTROL, none);
    res
}

fn not_stored(mut res: Response) -> Response {
    let none = HeaderValue::from_static("no-store");
    res.headers_mut().insert(header::CACHE_CONTROL, none);
    res
}

/// One caller's data is never kept by anyone on the way.
fn kept_by_nobody(at: &Declared, mut res: Response) -> Response {
    if one_callers_own(at.who) {
        let none = HeaderValue::from_static("no-store");
        res.headers_mut().insert(header::CACHE_CONTROL, none);
    }
    res
}

/// Bytes that cannot run as part of the site, whatever is in them.
fn inert(at: &Declared, content_type: &str, body: impl IntoResponse) -> Response {
    let headers = [
        (header::CONTENT_TYPE, content_type),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; sandbox",
        ),
    ];
    kept_by_nobody(at, (headers, body).into_response())
}

/// A text of the closed list, as `module`'s address sends it.
fn text(state: &AppState, module: &str, at: &Declared, kind: &str, body: String) -> Response {
    match text_type(kind) {
        // The host's own part, never a module: its texts to everyone go out as
        // they always did.
        Some(sent_as) if at.who == Who::Anyone && state.modules.is_built_in(module) => {
            ([(header::CONTENT_TYPE, sent_as)], body).into_response()
        }
        Some(sent_as) => inert(at, sent_as, body),
        None => server_error(state, at.path, &"is not a type of text the kernel sends"),
    }
}

/// A wait as `Retry-After` says it: never less than it is, never none.
pub(crate) fn whole_seconds(wait: Duration) -> u64 {
    (wait.as_secs() + u64::from(wait.subsec_nanos() > 0)).max(1)
}

/// `res`, a 429, with how long to wait. A page that could not be drawn is a
/// fault and says nothing of the kind.
pub(crate) fn wait_first(wait: Duration, mut res: Response) -> Response {
    if res.status() == StatusCode::TOO_MANY_REQUESTS {
        let secs = HeaderValue::from(whole_seconds(wait));
        res.headers_mut().insert(header::RETRY_AFTER, secs);
    }
    res
}

/// The status of a page, when it is one a page may have.
pub(crate) fn drawn(status: u16) -> Option<StatusCode> {
    page_status(status).then(|| StatusCode::from_u16(status).ok())?
}

/// The templates a site may already have its own copy of: their data stands at
/// the top too, under the names it had. The list does not grow (F).
const OWN_COPIES: [&str; 3] = ["plans.html", "receipt.html", "notice.html"];

/// A module's page in the site's frame: its template, its data, and where the
/// template is told it is.
async fn draw(
    state: &AppState,
    at: &Declared,
    parts: &mut Parts,
    status: StatusCode,
    (template, data, path): (&'static str, serde_json::Value, &str),
) -> Response {
    let own = OWN_COPIES.contains(&template);
    let taken = ["site", "theme", "data"];
    if own && let Some(name) = taken.iter().find(|n| data.get(n).is_some()) {
        let why = format!("{name} is a name of the frame");
        return server_error(state, template, &why);
    }
    let data = Value::from(minijinja::value::Serde(&data));
    let (site, theme) = base_ctx(state).await;
    let ctx = match own {
        // Their values by name, as a site's own copy has them.
        true => {
            let top = data.clone();
            context! { site, theme, data, ..top }
        }
        false => context! { site, theme, data, page => context! { path }, sent => false },
    };
    match state.renderer.render(template, ctx) {
        // A page anyone may open counts as one of the site's pages.
        Ok(html) if at.who == Who::Anyone => {
            let Ok(visit) = Visit::from_request_parts(parts, state).await;
            counted(state, &visit, (status, Html(html)).into_response())
        }
        Ok(html) => kept_by_nobody(at, (status, Html(html)).into_response()),
        Err(e) => server_error(state, template, &e),
    }
}

/// What a machine is told: its data, or a status and nothing else.
fn to_a_machine(what: &str, answered: Result<Answer, Refuse>) -> Response {
    match answered {
        Ok(Answer::Data { status: 200, body }) => not_stored(Json(body).into_response()),
        Ok(_) => {
            tracing::error!(path = what, "a machine is answered with data only");
            StatusCode::SERVICE_UNAVAILABLE.into_response()
        }
        Err(Refuse::Failed(why)) => {
            tracing::warn!(path = what, error = %why, "a machine's call failed");
            StatusCode::SERVICE_UNAVAILABLE.into_response()
        }
        Err(_) => StatusCode::UNAUTHORIZED.into_response(),
    }
}

async fn serve(state: AppState, module: &str, at: &Declared, request: Request) -> Response {
    let (mut parts, body) = request.into_parts();
    let (actor, params, holder) = if at.who == Who::Key {
        // An agent's address says the module is off, before any key.
        if !state.modules.is_enabled(module) {
            return Problem::module_disabled().into_response();
        }
        let (actor, holder) = match keyed(&state, at, &parts).await {
            Ok(found) => found,
            Err(res) => return res,
        };
        match RawPathParams::from_request_parts(&mut parts, &state).await {
            Ok(params) => (actor, params, Some(holder)),
            Err(e) => return e.into_response(),
        }
    } else {
        match caller(&state, module, at, &mut parts).await {
            Ok((actor, params)) => (actor, params, None),
            Err(res) => return res,
        }
    };
    let mut ctx = crate::module_pages::caller_ctx(&state, actor);
    if let Some(holder) = &holder {
        ctx.cause = Some(holder.cause.clone());
    }
    let agent = parts.headers.get(header::USER_AGENT);
    let agent = agent.and_then(|v| v.to_str().ok()).unwrap_or("");
    let reads = state.read_pool.clone();
    let mut request = at.request(ctx, state.commands.clone(), reads, agent);
    let params = params.iter().map(|(k, v)| (k.to_owned(), v.to_owned()));
    request.params = params.collect();
    let house = Arc::new(state.agent_house());
    request.served(env!("KARB_VERSION"), house, holder);
    request.head = parts.method == Method::HEAD;
    let query = match at.who {
        // A query is no part of what a machine signs, and is never read.
        Who::Machine => Ok(BTreeMap::new()),
        _ => one_of_each(&parts.uri),
    };
    request.query = match query {
        Ok(query) => query,
        Err(why) => return Problem::from(CommandError::Invalid(why)).into_response(),
    };
    if staffs(at.who) {
        request.holds_inbox(state.inbox.clone());
    }
    let headers = parts.headers.iter();
    // No module is told a session, and only an address for a key the key.
    let headers = headers.filter(|(k, _)| {
        let key = *k == header::AUTHORIZATION && at.who == Who::Key;
        key || ![header::COOKIE, header::AUTHORIZATION].contains(k)
    });
    // A value that is no readable text is there, and empty.
    let headers = headers.map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_owned()));
    request.with_headers(headers.collect());
    // Only now: who may not call has no body read.
    match at.takes {
        // Too large is the module's to answer, after its own checks.
        Takes::Bytes(limit) => match axum::body::to_bytes(body, limit).await {
            Ok(bytes) => request.receive(bytes.to_vec()),
            Err(_) => request.receive_none(),
        },
        takes => match received(takes, &parts, body).await {
            Ok(body) => request.receive(body),
            Err(res) => return res,
        },
    }
    // Asked only for an address that writes: it alone would note something.
    let writes = !at.writes_on_get().is_empty() || at.method != karb_core::address::Method::Get;
    request.forms_closed = writes && crate::sample_site::forms_closed(&state).await;
    let Ok(ClientKey(client)) = ClientKey::from_request_parts(&mut parts, &state).await;
    request.called_from(&client);
    let what = at.path;
    let answered = at.answer(request).await;
    if at.who == Who::Machine {
        return to_a_machine(what, answered);
    }
    match answered {
        Ok(Answer::Page {
            status,
            template,
            data,
            path,
        }) => {
            // 401 asks a browser for nothing without a challenge, and only
            // the page for a customer who may be signed in says it.
            let asks = matches!(at.who, Who::MaybeMember(_)) && status == 401;
            let asks = asks.then_some(StatusCode::UNAUTHORIZED);
            let Some(status) = asks.or_else(|| drawn(status)) else {
                return server_error(&state, what, &format!("{status} is no page's status"));
            };
            draw(&state, at, &mut parts, status, (template, data, path)).await
        }
        Ok(Answer::Published { .. }) => server_error(&state, what, &"is not a page"),
        Ok(Answer::Go(to)) if on_this_site(&to) => kept_by_nobody(at, see(&state, to)),
        Ok(Answer::Go(_)) => server_error(&state, what, &"may lead on only within the site"),
        Ok(Answer::Leave { to, keep }) => match HeaderValue::from_str(&to) {
            Ok(url) if at.leaves_site => {
                let to = [(header::LOCATION, url)];
                if at.method != karb_core::address::Method::Get {
                    // The other site is asked with a GET. It is told from
                    // where: a payment gateway may refuse one that isn't.
                    return (StatusCode::SEE_OTHER, to).into_response();
                }
                let kept = match keep {
                    Some(secs) if one_callers_own(at.who) => format!("private, max-age={secs}"),
                    Some(secs) => format!("public, max-age={secs}"),
                    None => "no-store".to_owned(),
                };
                let headers = [
                    (header::CACHE_CONTROL, kept),
                    (header::REFERRER_POLICY, "no-referrer".to_owned()),
                ];
                (StatusCode::FOUND, to, headers).into_response()
            }
            _ => server_error(&state, what, &"may not redirect there"),
        },
        Ok(Answer::Data { status, body }) => match StatusCode::from_u16(status) {
            Ok(code) if code.is_success() => {
                // 204 and 205 carry nothing, so no body and no type for one.
                let res = match code {
                    StatusCode::NO_CONTENT | StatusCode::RESET_CONTENT => code.into_response(),
                    StatusCode::ACCEPTED if body.is_null() => code.into_response(),
                    _ => (code, Json(body)).into_response(),
                };
                kept_by_nobody(at, res)
            }
            _ => {
                let why = anyhow::anyhow!("{what}: an error is a Refuse, not data");
                match is_api(what) {
                    true => Problem::internal(&why).into_response(),
                    false => server_error(&state, what, &why),
                }
            }
        },
        Ok(Answer::File {
            name,
            content_type,
            bytes,
        }) => {
            let sent_as = content::normalize_type(&content_type);
            // A table's export is read by its charset too.
            let served = match sent_as.as_str() {
                "text/csv" => "text/csv; charset=utf-8",
                other => content::served_type(other),
            };
            let mut res = inert(at, served, bytes);
            let keep = content::content_disposition(false, &name);
            match HeaderValue::from_str(&keep) {
                Ok(keep) => res.headers_mut().insert(header::CONTENT_DISPOSITION, keep),
                Err(e) => return server_error(&state, what, &e),
            };
            res
        }
        Ok(Answer::Text { keep: Some(_), .. }) if one_callers_own(at.who) => {
            server_error(&state, what, &"one caller's text is kept by nobody")
        }
        Ok(Answer::Text {
            content_type,
            body,
            keep: Some(seconds),
        }) if text_type(content_type).is_some() => {
            let tag = karb_public::static_etag(body.as_bytes());
            let held = parts.headers.get(header::IF_NONE_MATCH);
            let held = held.and_then(|v| v.to_str().ok());
            let mut res = match held.is_some_and(|v| none_match(v, &tag)) {
                true => StatusCode::NOT_MODIFIED.into_response(),
                false => text(&state, module, at, content_type, body),
            };
            let kept = [
                (header::CACHE_CONTROL, format!("public, max-age={seconds}")),
                (header::ETAG, tag),
            ];
            for (name, value) in kept {
                let value = HeaderValue::from_str(&value).expect("digits and hex");
                res.headers_mut().insert(name, value);
            }
            res
        }
        Ok(Answer::Text {
            content_type, body, ..
        }) => text(&state, module, at, content_type, body),
        Ok(Answer::Picture {
            content_type,
            bytes,
            tag,
        }) if picture_type(content_type) => {
            let kind = [(header::CONTENT_TYPE, content_type)];
            shown_again(&tag, (kind, bytes).into_response())
        }
        Ok(Answer::Picture { .. }) => {
            server_error(&state, what, &"is not a type of picture the kernel sends")
        }
        Ok(Answer::Held(tag)) => shown_again(&tag, StatusCode::NOT_MODIFIED.into_response()),
        Err(Refuse::Full(wait)) => {
            let secs = whole_seconds(wait);
            if !is_api(what) {
                return too_many(&state, secs).await;
            }
            let after = [(header::RETRY_AFTER, HeaderValue::from(secs))];
            (after, Problem::rate_limited()).into_response()
        }
        Err(Refuse::FullPage {
            wait,
            template,
            data,
        }) => {
            let asked = parts.uri.path().to_owned();
            let page = (template, data, asked.as_str());
            let full = StatusCode::TOO_MANY_REQUESTS;
            wait_first(wait, draw(&state, at, &mut parts, full, page).await)
        }
        Err(Refuse::Said { status, code, text }) => match StatusCode::from_u16(status) {
            Ok(status) if status.is_client_error() || status.is_server_error() => {
                said_problem(at.who, status, code, &text)
            }
            _ => Problem::internal(&anyhow::anyhow!("{what}: {code} is no error")).into_response(),
        },
        // A text that is not there is no page of the site either.
        Err(Refuse::NotFound) if what.ends_with(".xml") => StatusCode::NOT_FOUND.into_response(),
        Err(Refuse::NotFound) if is_api(what) => nothing_here(),
        Err(Refuse::NotFound) => not_found(&state).await,
        Err(Refuse::Command(e)) if is_api(what) || at.takes != Takes::Nothing => {
            Problem::from(e).into_response()
        }
        // What is not there, or not the caller's, is the same page.
        Err(Refuse::Command(CommandError::EntityNotFound)) => not_found(&state).await,
        Err(Refuse::Command(e)) => server_error(&state, what, &format!("{e:?}")),
        Err(Refuse::Failed(e)) if is_api(what) => {
            Problem::internal(&anyhow::anyhow!("{what}: {e}")).into_response()
        }
        Err(Refuse::Failed(e)) => server_error(&state, what, &e),
    }
}

/// A picture for whoever asked, and nobody on the way. `no-cache` makes the
/// browser ask again with the tag: the address stays when the picture changes.
fn shown_again(tag: &str, mut res: Response) -> Response {
    let headers = res.headers_mut();
    if let Ok(tag) = HeaderValue::from_str(&format!("\"{tag}\"")) {
        headers.insert(header::ETAG, tag);
    }
    let kept = HeaderValue::from_static("private, no-cache");
    headers.insert(header::CACHE_CONTROL, kept);
    let nosniff = HeaderValue::from_static("nosniff");
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, nosniff);
    res
}

/// A module's own refusal. Its type is `/errors/<code>`, as the contract says;
/// a key's doors keep `about:blank`, which outside programs already read.
fn said_problem(who: Who, status: StatusCode, code: &str, text: &str) -> Response {
    let kind = match who {
        Who::Key => "about:blank".to_owned(),
        _ => format!("/errors/{code}"),
    };
    let body = serde_json::json!({
        "type": kind,
        "title": status.canonical_reason().unwrap_or_default(),
        "status": status.as_u16(),
        "code": code,
        "detail": text,
    });
    let kind = [(header::CONTENT_TYPE, "application/problem+json")];
    (status, kind, body.to_string()).into_response()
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
        let under = karb_visits::analytics::is_language(first) && fits(pattern, rest);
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

    struct Theirs;

    #[async_trait::async_trait]
    impl karb_core::sdk::Address for Theirs {
        fn path(&self) -> &'static str {
            "/v1/theirs"
        }
        fn who(&self) -> Who {
            Who::Member("theirs:see")
        }
        async fn answer(&self, _: karb_core::sdk::Request) -> Result<Answer, Refuse> {
            Err(Refuse::NotFound)
        }
    }

    /// Asked of the answer itself: the layer over a customer's address would
    /// say it too.
    #[test]
    fn bytes_for_a_customer_are_kept_by_nobody() {
        let at = Declared::of(std::sync::Arc::new(Theirs));
        let res = inert(&at, "text/csv", Vec::new());
        assert_eq!(res.headers()[header::CACHE_CONTROL], "no-store");
    }

    #[test]
    fn staff_only_look_where_nothing_is_written() {
        let staff = Who::Person(&["x:read"]);
        assert!(only_reads(staff, &Method::GET, &[]));
        assert!(only_reads(staff, &Method::HEAD, &[]));
        assert!(only_reads(Who::Staff, &Method::GET, &[]));
        assert!(!only_reads(staff, &Method::POST, &[]));
        assert!(!only_reads(staff, &Method::GET, &["x.note"]));
        for who in [
            Who::Anyone,
            Who::Key,
            Who::Visitor("x:see"),
            Who::Member("x:own"),
        ] {
            assert!(!only_reads(who, &Method::GET, &[]));
        }
    }
}
