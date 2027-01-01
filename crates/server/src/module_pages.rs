//! Public pages from modules (ADR 0026). Generic: this file names no module.
//!
//! - `GET`: the module's loader runs on a read-only connection with the
//!   address parameters and the query string; its output is the template's
//!   `data`, rendered inside the site's chrome. Not-found, or a module that
//!   is switched off, shows the site's not-found page. A view writes nothing.
//!   `Answer::Go` (a path of this site) answers 303 to it, so a page can give
//!   its form an address of its own, which Back returns to.
//! - `POST` (only when the page names an intake entity): the same-origin
//!   check, then the one visitor path (`crate::action`) with every intake
//!   field of the entity: honeypot, limits (a buyer's own for the store's
//!   sends, those its module declares), `<entity>.intake` as an anonymous visitor; success answers 303 to the record's own address
//!   where it has one (`crate::action`), else to `<address>?sent=1`; field
//!   errors re-render the page. On a visitor's own page (cart, checkout,
//!   order) a refusal is a redirect too (`crate::flash`), so Back and reload
//!   never offer to send again.
//! - A page at an address that belongs to one visitor
//!   (`karb_visits::analytics::is_private`, or a path holding `{token}`) is never
//!   stored and never indexed, whatever it answers. An order, checkout or
//!   cart page sends its address to this site only; any other `{token}` page
//!   sends no referrer at all.

use crate::action::{self, Outcome};
use crate::app::AppState;
use crate::flash::Refusal;
use crate::forms;
use crate::language::{self, PageLang};
use crate::limiter::ClientKey;
use crate::public::{
    FormState, base_ctx, base_ctx_in, business_contact, counted, not_found, old_address_or,
    server_error,
};
use axum::{
    Form, Router,
    extract::{DefaultBodyLimit, Query, RawPathParams, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header},
    middleware,
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use karb_core::address::{Answer, Declared, Refuse, Takes, Who};
use karb_core::command::CommandError;
use karb_core::public_page::{PageError, PageInput, PublicPage};
use karb_core::text::Lang;
use karb_core::{auth::Actor, ctx::Ctx};
use minijinja::{Value, context};
use serde_json::json;
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

/// The pool page views read through: every connection is `query_only`, so a
/// loader cannot write even by mistake, and a view never takes the write lock.
pub async fn read_pool(data_dir: &Path) -> anyhow::Result<SqlitePool> {
    let options = SqliteConnectOptions::new()
        .filename(data_dir.join(karb_core::db::DB_FILE))
        .busy_timeout(Duration::from_secs(5))
        .pragma("temp_store", "MEMORY")
        .pragma("query_only", "ON");
    Ok(SqlitePoolOptions::new()
        .max_connections(4)
        .connect_with(options)
        .await?)
}

/// The routes of one page, whatever the module's state (checked per request,
/// so switching a module on needs no restart), and the same page again under
/// `/{lang}` for a second language (ADR 0028, slice 4).
pub fn routes(module: &str, at: &Declared, page: PublicPage) -> Router<AppState> {
    let prefixed: &'static str = Box::leak(format!("/{{lang}}{}", page.path).into_boxed_str());
    Router::new()
        .route(page.path, page_route(module, at, page, false))
        .route(prefixed, page_route(module, at, page, true))
}

/// What a request to a module page is in: the base language, or a second
/// language that is ready (its page language), or already answered.
enum Lane {
    Base,
    Lang(Lang, Box<PageLang>),
}

async fn lane(
    state: &AppState,
    with_lang: bool,
    params: &RawPathParams,
    uri: &Uri,
) -> Result<Lane, Response> {
    if !with_lang {
        return Ok(Lane::Base);
    }
    let code = params
        .iter()
        .find(|(k, _)| *k == "lang")
        .map(|(_, v)| v.to_owned())
        .unwrap_or_default();
    let Some(lang) = language::parse(&code) else {
        return Err(not_found(state).await);
    };
    match language::for_lang_of(state, lang, language::Subject::Page(None)).await {
        Some(pl) => Ok(Lane::Lang(lang, Box::new(pl))),
        None if language::retired(state, lang).await => {
            let to = uri
                .path()
                .strip_prefix(&format!("/{code}"))
                .unwrap_or("/")
                .to_owned();
            Err((StatusCode::MOVED_PERMANENTLY, [(header::LOCATION, to)]).into_response())
        }
        None => Err(not_found(state).await),
    }
}

fn page_route(
    module: &str,
    at: &Declared,
    page: PublicPage,
    with_lang: bool,
) -> axum::routing::MethodRouter<AppState> {
    if let Takes::Form(limit) = at.takes {
        return sent_to(module, at, with_lang, limit);
    }
    let (module, m) = (module.to_owned(), module.to_owned());
    let marked_private = at.private;
    let forms = page.intake.is_some() || matches!(at.who, Who::Visitor(_));
    let (at, a) = (at.clone(), at.clone());
    let mut route = get(
        move |State(state): State<AppState>,
              method: Method,
              uri: Uri,
              params: RawPathParams,
              headers: HeaderMap,
              Query(query): Query<BTreeMap<String, String>>,
              ClientKey(client): ClientKey,
              visit: karb_visits::analytics::Visit| async move {
            let lane = match lane(&state, with_lang, &params, &uri).await {
                Ok(l) => l,
                Err(res) if crate::addresses::may_be_old(&a) => {
                    let res = old_address_or(&state, &uri, res).await;
                    return counted(&state, &visit, res);
                }
                Err(res) => return counted(&state, &visit, res),
            };
            let refusal = query
                .get("again")
                .and_then(|id| state.flash.read(id, uri.path(), state.clock.now()));
            let sent = query.get("sent").is_some_and(|v| v == "1");
            if let Some(page) = a
                .page
                .filter(|_| a.runs.is_some() && state.modules.shows(&m))
                && let Some(id) = query.get("sent")
                && let Some(gave) = state.flash.done(id, uri.path(), state.clock.now())
            {
                let gave = Drawing {
                    status: StatusCode::OK,
                    template: page.template,
                    data: Value::from(minijinja::value::Serde(&gave)),
                    path: None,
                    wait: None,
                };
                let form = FormState {
                    sent: true,
                    ..Default::default()
                };
                return draw(&state, &uri, gave, form, &lane, false).await;
            }
            let mut input = page_input(&params, query, &headers, &method, &client);
            input.counted = refusal.is_some();
            let res = match refusal {
                Some(r) => refused(&state, &m, &a, &uri, input, r, &lane).await,
                None => {
                    let form = FormState {
                        sent,
                        ..Default::default()
                    };
                    view(&state, &m, &a, &uri, input, form, &lane).await
                }
            };
            let res = match crate::addresses::may_be_old(&a) {
                true => old_address_or(&state, &uri, res).await,
                false => res,
            };
            // A step of a visitor's own business is no visit to a page.
            match a.begun {
                true => res,
                false => counted(&state, &visit, res),
            }
        },
    );
    if page.intake.is_some() || at.runs.is_some() {
        route = route.post(
            move |State(state): State<AppState>,
                  uri: Uri,
                  params: RawPathParams,
                  headers: HeaderMap,
                  ClientKey(client): ClientKey,
                  Form(fields): Form<Vec<(String, String)>>| async move {
                let lane = match lane(&state, with_lang, &params, &uri).await {
                    Ok(l) => l,
                    Err(res) => return res,
                };
                let input = page_input(&params, BTreeMap::new(), &headers, &Method::POST, &client);
                match at.runs {
                    Some(command) => {
                        let asked = (command, input, fields);
                        send(&state, &module, &at, &uri, asked, &lane).await
                    }
                    None => submit(&state, &module, &at, &uri, input, &client, fields, &lane).await,
                }
            },
        );
    }
    let route = route
        .layer(DefaultBodyLimit::max(forms::BODY_LIMIT))
        .layer(middleware::from_fn(crate::origin::same_origin));
    // The shop's addresses are asked first: `/orders/{token}` holds a token
    // too. A private page with a form needs a referrer to this site, or a
    // browser that says no origin but that sends `null` and is refused.
    if karb_visits::analytics::is_private(page.path) || (marked_private && forms) {
        route.layer(middleware::map_response(private_to_site))
    } else if marked_private || page.path.contains("{token}") {
        route.layer(middleware::map_response(private))
    } else {
        route
    }
}

/// A page that a form of another page is sent to: it runs its command itself
/// and draws what came of it, or leads on.
fn sent_to(
    module: &str,
    at: &Declared,
    with_lang: bool,
    limit: usize,
) -> axum::routing::MethodRouter<AppState> {
    let (module, at) = (module.to_owned(), at.clone());
    let route = post(
        move |State(state): State<AppState>,
              uri: Uri,
              params: RawPathParams,
              headers: HeaderMap,
              ClientKey(client): ClientKey,
              Form(fields): Form<Vec<(String, String)>>| async move {
            let lane = match lane(&state, with_lang, &params, &uri).await {
                Ok(l) => l,
                Err(res) => return res,
            };
            let none = BTreeMap::new();
            let mut input = page_input(&params, none, &headers, &Method::POST, &client);
            input.fields = fields;
            let form = FormState::default();
            view(&state, &module, &at, &uri, input, form, &lane).await
        },
    );
    route
        .layer(DefaultBodyLimit::max(limit))
        .layer(middleware::from_fn(crate::origin::same_origin))
        .layer(middleware::map_response(private_to_site))
}

/// [`private`], for a page whose own forms post back to this site: the
/// referrer goes to this site and no other.
async fn private_to_site(res: Response) -> Response {
    let mut res = private(res).await;
    res.headers_mut().insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("same-origin"),
    );
    res
}

/// The headers of a page only its token opens.
pub(crate) async fn private(mut res: Response) -> Response {
    let h = res.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    h.insert("x-robots-tag", HeaderValue::from_static("noindex"));
    res
}

/// What a page is asked with: the loader's input, the caller's agent and
/// whether it is a HEAD, and the key it is counted by.
#[derive(Clone)]
struct Asked {
    input: PageInput,
    agent: String,
    head: bool,
    client: String,
    /// What a form of another page sent.
    fields: Vec<(String, String)>,
    /// It shows again what a send, counted already, was told.
    counted: bool,
}

fn page_input(
    params: &RawPathParams,
    query: BTreeMap<String, String>,
    headers: &HeaderMap,
    method: &Method,
    client: &str,
) -> Asked {
    let params = params
        .iter()
        .filter(|(k, _)| *k != "lang")
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect();
    let agent = headers.get(header::USER_AGENT);
    let agent = agent.and_then(|v| v.to_str().ok()).unwrap_or("").to_owned();
    let head = *method == Method::HEAD;
    Asked {
        input: PageInput { params, query },
        agent,
        head,
        client: client.to_owned(),
        fields: Vec::new(),
        counted: false,
    }
}

/// What a page answered with: something to draw, or another address.
enum Loaded {
    Draw(Drawing),
    /// Too many calls, in the site's own words.
    Full(Duration),
    SeeOther(String),
}

struct Drawing {
    status: StatusCode,
    template: &'static str,
    data: Value,
    /// Where the template is told it is, when not where it was asked.
    path: Option<&'static str>,
    /// Of a page that says too many calls: how long to wait.
    wait: Option<Duration>,
}

/// The context an address is asked in.
pub(crate) fn caller_ctx(state: &AppState, actor: Actor) -> Ctx {
    Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    }
}

/// A page's caller: anyone, or a visitor with the right the page names.
fn asker(state: &AppState, at: &Declared, lane: &Lane) -> Ctx {
    let right = match at.who {
        Who::Visitor(right) => vec![right.to_owned()],
        _ => Vec::new(),
    };
    let mut ctx = caller_ctx(state, Actor::visitor(right));
    if let Lane::Lang(lang, _) = lane {
        ctx.lang = Some(*lang);
    }
    ctx
}

/// The page's answer.
async fn load(
    state: &AppState,
    at: &Declared,
    input: Asked,
    lane: &Lane,
    off: bool,
) -> Result<Loaded, PageError> {
    let ctx = asker(state, at, lane);
    let reads = state.read_pool.clone();
    let Asked {
        input,
        agent,
        head,
        client,
        fields,
        counted,
    } = input;
    let mut request = at.request(ctx, state.commands.clone(), reads, &agent);
    (request.params, request.query) = (input.params, input.query);
    // `forms_closed` is not filled for a page: a view writes nothing, and a
    // send is closed on its own path (`submit`).
    request.head = head;
    request.called_from(&client);
    if let Lane::Lang(lang, _) = lane {
        request.asked_in(*lang);
    }
    if counted {
        request.counted_before();
    }
    if off {
        request.while_off();
    }
    if let Takes::Form(_) = at.takes {
        let mut sent = url::form_urlencoded::Serializer::new(String::new());
        request.receive(sent.extend_pairs(fields).finish().into_bytes());
    }
    let fault = |why: String| Err(PageError::Failed(anyhow::anyhow!(why)));
    let mut wait = None;
    let (status, template, data, path) = match at.answer(request).await {
        Ok(Answer::Published { template, data }) => (StatusCode::OK, template, data, None),
        Ok(Answer::Page {
            status,
            template,
            data,
            path,
        }) => match crate::addresses::drawn(status) {
            Some(status) => (status, template, data, Some(path)),
            None => return fault(format!("{status} is no page's status")),
        },
        Ok(Answer::Go(to)) if on_this_site(&to) => return Ok(Loaded::SeeOther(to)),
        Ok(Answer::Go(_)) => return fault("may lead on only within the site".to_owned()),
        Ok(_) => return fault("not a page's answer".to_owned()),
        Err(Refuse::NotFound) => return Err(PageError::NotFound),
        Err(Refuse::Command(e)) => return Err(e.into()),
        Err(Refuse::Failed(e)) => return fault(e),
        Err(Refuse::FullPage {
            wait: long,
            template,
            data,
        }) => {
            wait = Some(long);
            (StatusCode::TOO_MANY_REQUESTS, template, data, None)
        }
        Err(Refuse::Full(wait)) => return Ok(Loaded::Full(wait)),
        Err(Refuse::Said { code, .. }) => return fault(format!("a page said {code}")),
    };
    Ok(Loaded::Draw(Drawing {
        status,
        template,
        data: Value::from(minijinja::value::Serde(&data)),
        path,
        wait,
    }))
}

/// A path on this site only: `//host` would leave it. A browser drops a tab
/// or a line break inside an address before it reads it, so none is let
/// through either.
pub(crate) fn on_this_site(to: &str) -> bool {
    let odd = to.contains(|c: char| c == '\\' || c.is_control());
    to.starts_with('/') && !to.starts_with("//") && !odd
}

/// 303 to `to`.
pub(crate) fn see(state: &AppState, to: String) -> Response {
    match HeaderValue::try_from(to) {
        Ok(to) => (StatusCode::SEE_OTHER, [(header::LOCATION, to)]).into_response(),
        Err(e) => server_error(state, "page redirect", &e),
    }
}

/// The one sentence a module's page shows while its owner has not filled it.
async fn not_open(state: &AppState, lane: &Lane, samples: bool) -> Response {
    let (site, theme) = match lane {
        Lane::Base => base_ctx(state).await,
        Lane::Lang(_, pl) => base_ctx_in(state, None, None, pl).await,
    };
    match state
        .renderer
        .render("not_open.html", context! { site, theme, samples })
    {
        Ok(html) => Html(html).into_response(),
        Err(e) => server_error(state, "not_open.html", &e),
    }
}

async fn view(
    state: &AppState,
    module: &str,
    at: &Declared,
    uri: &Uri,
    input: Asked,
    form: FormState,
    lane: &Lane,
) -> Response {
    match asked(state, module, at, input, lane).await {
        Ok((drawing, off)) => draw(state, uri, drawing, form, lane, off).await,
        Err(res) => res,
    }
}

/// What the page has to draw and whether its module is off, or the answer
/// where it draws nothing.
async fn asked(
    state: &AppState,
    module: &str,
    at: &Declared,
    input: Asked,
    lane: &Lane,
) -> Result<(Drawing, bool), Response> {
    // While a module is off, only a page a token opens may still be read, and
    // only when its loader says so (`readable_while_off`): a buyer's open
    // order. Its forms stay refused (`submit`), so the template hides them.
    let off = !state.modules.shows(module);
    if off && !at.path.contains("{token}") && !at.begun {
        return Err(not_found(state).await);
    }
    if !at.begun && crate::readiness::waiting(state, module).await {
        let samples = crate::readiness::only_samples(state, module).await;
        return Err(not_open(state, lane, samples).await);
    }
    match load(state, at, input, lane, off).await {
        Ok(Loaded::Draw(mut drawing)) => {
            // What its form does is closed: the page says so, and is not there.
            if off && at.runs.is_some() {
                drawing.status = StatusCode::NOT_FOUND;
            }
            let readable = drawing
                .data
                .get_attr("readable_while_off")
                .is_ok_and(|v| v.is_true());
            match off && !readable {
                true => Err(not_found(state).await),
                false => Ok((drawing, off)),
            }
        }
        Ok(Loaded::SeeOther(_) | Loaded::Full(_)) if off && !at.begun => {
            Err(not_found(state).await)
        }
        Ok(Loaded::Full(wait)) => {
            let secs = crate::addresses::whole_seconds(wait);
            Err(forms::too_many(state, secs).await)
        }
        Ok(Loaded::SeeOther(to)) => Err(see(state, in_lane(lane, &to))),
        Err(PageError::NotFound) => Err(not_found(state).await),
        Err(PageError::Failed(e)) => {
            let what = at.page.map_or(at.path, |p| p.template);
            Err(server_error(state, what, &e))
        }
    }
}

/// A path of this site in the language it was asked for.
fn in_lane(lane: &Lane, path: &str) -> String {
    match lane {
        Lane::Base => path.to_owned(),
        Lane::Lang(l, _) => format!("/{}{path}", l.as_str()),
    }
}

async fn draw(
    state: &AppState,
    uri: &Uri,
    drawing: Drawing,
    form: FormState,
    lane: &Lane,
    off: bool,
) -> Response {
    let Drawing {
        status,
        template,
        data,
        path,
        wait,
    } = drawing;
    let (site, theme) = match lane {
        Lane::Base => base_ctx(state).await,
        Lane::Lang(_, pl) => base_ctx_in(state, None, None, pl).await,
    };
    let business = business_contact(state).await.map(|href| match lane {
        Lane::Lang(_, pl) if href.starts_with('/') => crate::language::localize(&pl.prefix, &href),
        _ => href,
    });
    let path = path.map_or_else(|| uri.path().to_owned(), |path| in_lane(lane, path));
    let ctx = context! {
        site, theme, data, business,
        module_off => off,
        page => context! { path },
        sent => form.sent,
        errors => form.errors,
        values => form.values,
    };
    match state.renderer.render(template, ctx) {
        Ok(html) => {
            let mut res = (status, Html(html)).into_response();
            if status == StatusCode::SERVICE_UNAVAILABLE {
                let soon = HeaderValue::from_static("5");
                res.headers_mut().insert(header::RETRY_AFTER, soon);
            }
            match wait {
                Some(wait) => crate::addresses::wait_first(wait, res),
                None => res,
            }
        }
        Err(e) => server_error(state, template, &e),
    }
}

/// A send to a page that runs a command ([`karb_core::sdk::Address::runs`]).
async fn send(
    state: &AppState,
    module: &str,
    at: &Declared,
    uri: &Uri,
    (command, input, fields): (&str, Asked, Vec<(String, String)>),
    lane: &Lane,
) -> Response {
    let params = input.input.params.clone();
    let mut again = input.clone();
    again.counted = true;
    let blank = FormState::default();
    // The page itself says whether there is something to send to, and takes
    // its limit once.
    match asked(state, module, at, input, lane).await {
        Ok((page, false)) if page.status == StatusCode::OK => {}
        Ok((page, off)) => return draw(state, uri, page, blank, lane, off).await,
        Err(res) => return res,
    }
    let mut typed = BTreeMap::new();
    for (name, value) in fields {
        if !params.contains_key(&name) {
            typed.entry(name).or_insert_with(|| value.trim().to_owned());
        }
    }
    let both = params.iter().chain(&typed);
    let mut sent: serde_json::Map<_, _> = both.map(|(k, v)| (k.clone(), json!(v))).collect();
    let base = match lane {
        Lane::Base => uri.path(),
        Lane::Lang(l, _) => {
            let rest = uri.path().strip_prefix(&format!("/{}", l.as_str()));
            rest.unwrap_or(uri.path())
        }
    };
    let key = action::address_key(&sent);
    at.fill(&mut sent, base, &key);
    let to = at.then(&sent, base);
    if !on_this_site(&to) {
        return server_error(state, at.path, &"the page's then leaves the site");
    }
    let ctx = asker(state, at, lane);
    let done = action::run_named(state, &ctx, command, sent).await;
    let refusal = |errors| Refusal {
        errors,
        values: typed,
        limited: false,
    };
    let refusal = match done {
        Ok(gave) if to == format!("{base}?sent=1") => {
            let id = state.flash.keep_done(uri.path(), gave, state.clock.now());
            return see(state, format!("{}?sent={id}", uri.path()));
        }
        Ok(_) => return see(state, in_lane(lane, &to)),
        Err(CommandError::Busy) => {
            refusal(BTreeMap::from([("busy".to_owned(), "busy".to_owned())]))
        }
        Err(CommandError::Invalid(e)) => {
            let lang = ctx.lang.unwrap_or_else(|| state.live.base());
            let field = |(at, code): (&String, &String)| {
                let name = at.strip_prefix('/')?.split('/').next()?;
                let said = action::field_message(lang, code).to_owned();
                Some((name.to_owned(), said))
            };
            let errors: BTreeMap<_, _> = e.codes.iter().filter_map(field).collect();
            if errors.is_empty() {
                // Codes only: messages may quote what the visitor typed.
                tracing::warn!(%command, codes = ?e.codes, "a page's command refused at the root");
                return server_error(state, at.path, &"invalid input");
            }
            refusal(errors)
        }
        // Gone or closed since the page was asked: it says so itself.
        Err(
            CommandError::Forbidden { .. }
            | CommandError::NotFound(_)
            | CommandError::EntityNotFound
            | CommandError::ModuleDisabled
            | CommandError::SubscriptionEnded
            | CommandError::ModuleUnknown,
        ) => return view(state, module, at, uri, again, blank, lane).await,
        Err(e) => return server_error(state, at.path, &e),
    };
    answer_refusal(state, module, at, uri, again, refusal, lane).await
}

#[allow(clippy::too_many_arguments)]
async fn submit(
    state: &AppState,
    module: &str,
    at: &Declared,
    uri: &Uri,
    input: Asked,
    client: &str,
    fields: Vec<(String, String)>,
    lane: &Lane,
) -> Response {
    let Some(target) = at.page.and_then(|p| p.intake) else {
        return forms::closed(state).await;
    };
    if !state.modules.shows(module) {
        return not_found(state).await;
    }
    let path = uri.path();
    let sent = || see(state, format!("{path}?sent=1"));
    let Some(mut act) = action::of_module_page(target, path) else {
        return forms::closed(state).await;
    };
    act.own = Some((at.clone(), path.to_owned()));
    let lang = match lane {
        Lane::Base => None,
        Lane::Lang(l, _) => Some(*l),
    };
    match action::run(state, &act, client, &fields, lang, "").await {
        Outcome::Created { next: Some(next) } => see(
            state,
            match lang {
                Some(l) => format!("/{}{next}", l.as_str()),
                None => next,
            },
        ),
        Outcome::Pretend | Outcome::Created { next: None } => sent(),
        Outcome::Fields { errors, values } => {
            let refusal = Refusal {
                errors,
                values,
                limited: false,
            };
            answer_refusal(state, module, at, uri, input, refusal, lane).await
        }
        Outcome::Limited { values } => {
            let refusal = Refusal {
                errors: BTreeMap::from([("limit".to_owned(), "limit".to_owned())]),
                values,
                limited: true,
            };
            answer_refusal(state, module, at, uri, input, refusal, lane).await
        }
        Outcome::Busy { values } => {
            // The key `busy` is read by `refused` (a 503) and by the module's
            // templates (the sentence).
            let refusal = Refusal {
                errors: BTreeMap::from([("busy".to_owned(), "busy".to_owned())]),
                values,
                limited: false,
            };
            answer_refusal(state, module, at, uri, input, refusal, lane).await
        }
        Outcome::Answer(res) => res,
    }
}

/// A refused send: on a visitor's own page, a redirect to read it at
/// (`?again=`); on any other page, the page itself.
async fn answer_refusal(
    state: &AppState,
    module: &str,
    at: &Declared,
    uri: &Uri,
    input: Asked,
    refusal: Refusal,
    lane: &Lane,
) -> Response {
    if at.private || karb_visits::analytics::is_private(at.path) {
        let path = uri.path();
        let id = state.flash.keep(path, refusal, state.clock.now());
        return see(state, format!("{path}?again={id}"));
    }
    refused(state, module, at, uri, input, refusal, lane).await
}

/// The page with a refused send's errors and what was typed.
async fn refused(
    state: &AppState,
    module: &str,
    at: &Declared,
    uri: &Uri,
    input: Asked,
    refusal: Refusal,
    lane: &Lane,
) -> Response {
    let busy = refusal.errors.contains_key("busy");
    let form = FormState {
        errors: refusal.errors,
        values: refusal.values,
        ..Default::default()
    };
    let mut res = view(state, module, at, uri, input, form, lane).await;
    if busy && res.status() == StatusCode::OK {
        *res.status_mut() = StatusCode::SERVICE_UNAVAILABLE;
        res.headers_mut()
            .insert(header::RETRY_AFTER, HeaderValue::from_static("5"));
    }
    if refusal.limited && res.status() == StatusCode::OK {
        *res.status_mut() = StatusCode::TOO_MANY_REQUESTS;
        res.headers_mut()
            .insert(header::RETRY_AFTER, HeaderValue::from_static("600"));
    }
    res
}
