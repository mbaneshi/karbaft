//! Public pages from modules (ADR 0026). Generic: this file names no module.
//!
//! - `GET`: the module's loader runs on a read-only connection with the
//!   address parameters and the query string; its output is the template's
//!   `data`, rendered inside the site's chrome. Not-found, or a module that
//!   is switched off, shows the site's not-found page. A view writes nothing.
//! - `POST` (only when the page names an intake entity): the same-origin
//!   check, then the one visitor path (`crate::action`) with every intake
//!   field of the entity: honeypot, per-IP limit, `<entity>.intake` as an
//!   anonymous visitor; success answers 303 to `<address>?sent=1`, field
//!   errors re-render the page.
//! - A page whose address holds a `{token}` is for the one who was given it:
//!   never stored, never indexed, and it sends no referrer on.

use crate::action::{self, Outcome};
use crate::app::AppState;
use crate::forms::{self, ClientKey};
use crate::language::{self, PageLang};
use crate::public::{FormState, base_ctx, base_ctx_in, counted, not_found, server_error};
use axum::{
    Form, Router,
    extract::{DefaultBodyLimit, Query, RawPathParams, State},
    http::{HeaderValue, StatusCode, Uri, header},
    middleware,
    response::{Html, IntoResponse, Response},
    routing::get,
};
use karb_core::module_db::Read;
use karb_core::public_page::{PageError, PageInput, PublicPage, SitemapEntry};
use karb_core::text::Lang;
use minijinja::{Value, context};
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

/// One route per declared page, whatever the module's state (checked per
/// request, so switching a module on needs no restart), and the same page
/// again under `/{lang}` for a second language (ADR 0028, slice 4).
pub fn routes(state: &AppState) -> Router<AppState> {
    let mut router = Router::new();
    for (module, page) in state.modules.public_pages() {
        router = router.route(page.path, page_route(module.clone(), page, false));
        let prefixed: &'static str = Box::leak(format!("/{{lang}}{}", page.path).into_boxed_str());
        router = router.route(prefixed, page_route(module, page, true));
    }
    router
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
    module: String,
    page: PublicPage,
    with_lang: bool,
) -> axum::routing::MethodRouter<AppState> {
    let m = module.clone();
    let mut route = get(
        move |State(state): State<AppState>,
              uri: Uri,
              params: RawPathParams,
              Query(query): Query<BTreeMap<String, String>>,
              visit: crate::analytics::Visit| async move {
            let lane = match lane(&state, with_lang, &params, &uri).await {
                Ok(l) => l,
                Err(res) => return counted(&state, &visit, res),
            };
            let form = FormState {
                sent: query.get("sent").is_some_and(|v| v == "1"),
                ..Default::default()
            };
            let input = page_input(&params, query);
            counted(
                &state,
                &visit,
                view(&state, &m, &page, &uri, input, form, &lane).await,
            )
        },
    );
    if page.intake.is_some() {
        route = route.post(
            move |State(state): State<AppState>,
                  uri: Uri,
                  params: RawPathParams,
                  ClientKey(client): ClientKey,
                  Form(fields): Form<Vec<(String, String)>>| async move {
                let lane = match lane(&state, with_lang, &params, &uri).await {
                    Ok(l) => l,
                    Err(res) => return res,
                };
                let input = page_input(&params, BTreeMap::new());
                submit(&state, &module, &page, &uri, input, &client, fields, &lane).await
            },
        );
    }
    if page.path.contains("{token}") {
        route = route.layer(middleware::map_response(private));
    }
    route
        .layer(DefaultBodyLimit::max(forms::BODY_LIMIT))
        .layer(middleware::from_fn(crate::origin::same_origin))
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

fn page_input(params: &RawPathParams, query: BTreeMap<String, String>) -> PageInput {
    let params = params
        .iter()
        .filter(|(k, _)| *k != "lang")
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect();
    PageInput { params, query }
}

async fn load(state: &AppState, page: &PublicPage, input: PageInput) -> Result<Value, PageError> {
    let mut read = Read::begin(&state.read_pool)
        .await
        .map_err(|e| PageError::Failed(e.into()))?;
    let data = (page.load)(&mut read, input).await?;
    Ok(Value::from(minijinja::value::Serde(&data)))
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
    page: &PublicPage,
    uri: &Uri,
    input: PageInput,
    form: FormState,
    lane: &Lane,
) -> Response {
    if !state.modules.shows(module) {
        return not_found(state).await;
    }
    if crate::readiness::waiting(state, module).await {
        let samples = crate::readiness::only_samples(state, module).await;
        return not_open(state, lane, samples).await;
    }
    let data = match load(state, page, input).await {
        Ok(data) => data,
        Err(PageError::NotFound) => return not_found(state).await,
        Err(PageError::Failed(e)) => return server_error(state, page.template, &e),
    };
    let (site, theme) = match lane {
        Lane::Base => base_ctx(state).await,
        Lane::Lang(_, pl) => base_ctx_in(state, None, None, pl).await,
    };
    let ctx = context! {
        site, theme, data,
        page => context! { path => uri.path() },
        sent => form.sent,
        errors => form.errors,
        values => form.values,
    };
    match state.renderer.render(page.template, ctx) {
        Ok(html) => Html(html).into_response(),
        Err(e) => server_error(state, page.template, &e),
    }
}

#[allow(clippy::too_many_arguments)]
async fn submit(
    state: &AppState,
    module: &str,
    page: &PublicPage,
    uri: &Uri,
    input: PageInput,
    client: &str,
    fields: Vec<(String, String)>,
    lane: &Lane,
) -> Response {
    let Some(target) = page.intake else {
        return forms::closed(state).await;
    };
    if !state.modules.shows(module) {
        return not_found(state).await;
    }
    let path = uri.path();
    let sent = || match HeaderValue::try_from(format!("{path}?sent=1")) {
        Ok(to) => (StatusCode::SEE_OTHER, [(header::LOCATION, to)]).into_response(),
        Err(e) => server_error(state, "form redirect", &e),
    };
    let Some(act) = action::of_module_page(target, path) else {
        return forms::closed(state).await;
    };
    let lang = match lane {
        Lane::Base => None,
        Lane::Lang(l, _) => Some(*l),
    };
    match action::run(state, &act, client, &fields, lang).await {
        Outcome::Pretend | Outcome::Created => sent(),
        Outcome::Fields { errors, values } => {
            let form = FormState {
                errors,
                values,
                ..Default::default()
            };
            view(state, module, page, uri, input, form, lane).await
        }
        Outcome::Answer(res) => res,
    }
}

/// The enabled modules' sitemap entries; a failing one is logged and left out.
pub(crate) async fn sitemap_entries(state: &AppState) -> Vec<SitemapEntry> {
    let mut out = Vec::new();
    for f in state.modules.sitemaps() {
        let entries = match Read::begin(&state.read_pool).await {
            Ok(mut read) => f(&mut read).await,
            Err(e) => Err(PageError::Failed(e.into())),
        };
        match entries {
            Ok(entries) => out.extend(entries),
            Err(e) => tracing::warn!(error = ?e, "a module's sitemap failed; left out"),
        }
    }
    out
}
