//! Public pages from modules (ADR 0026). Generic: this file names no module.
//!
//! - `GET`: the module's loader runs on a read-only connection with the
//!   address parameters and the query string; its output is the template's
//!   `data`, rendered inside the site's chrome. Not-found, or a module that
//!   is switched off, shows the site's not-found page. A view writes nothing.
//! - `POST` (only when the page names an intake entity): the page form's
//!   honeypot and per-IP limit plus the same-origin check; the entity's
//!   intake fields present in the form go to `<entity>.intake` as an
//!   anonymous visitor; success answers 303 to `<address>?sent=1`, field
//!   errors re-render the page.

use crate::app::AppState;
use crate::forms::{self, ClientKey, Intake};
use crate::public::{FormState, base_ctx, counted, not_found, server_error};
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

/// One route per declared page, whatever the module's state (checked per
/// request, so switching a module on needs no restart).
pub fn routes(state: &AppState) -> Router<AppState> {
    let mut router = Router::new();
    for (module, page) in state.modules.public_pages() {
        let (m, p) = (module.clone(), page);
        let mut route = get(
            move |State(state): State<AppState>,
                  uri: Uri,
                  params: RawPathParams,
                  Query(query): Query<BTreeMap<String, String>>,
                  visit: crate::analytics::Visit| async move {
                let form = FormState {
                    sent: query.get("sent").is_some_and(|v| v == "1"),
                    ..Default::default()
                };
                let input = page_input(&params, query);
                counted(
                    &state,
                    &visit,
                    view(&state, &m, &p, &uri, input, form).await,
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
                    let input = page_input(&params, BTreeMap::new());
                    submit(&state, &module, &page, &uri, input, &client, fields).await
                },
            );
        }
        let route = route
            .layer(DefaultBodyLimit::max(forms::BODY_LIMIT))
            .layer(middleware::from_fn(crate::origin::same_origin));
        router = router.route(page.path, route);
    }
    router
}

fn page_input(params: &RawPathParams, query: BTreeMap<String, String>) -> PageInput {
    let params = params
        .iter()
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

async fn view(
    state: &AppState,
    module: &str,
    page: &PublicPage,
    uri: &Uri,
    input: PageInput,
    form: FormState,
) -> Response {
    if !state.modules.is_enabled(module) {
        return not_found(state).await;
    }
    let data = match load(state, page, input).await {
        Ok(data) => data,
        Err(PageError::NotFound) => return not_found(state).await,
        Err(PageError::Failed(e)) => return server_error(state, page.template, &e),
    };
    let (site, theme) = base_ctx(state).await;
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

async fn submit(
    state: &AppState,
    module: &str,
    page: &PublicPage,
    uri: &Uri,
    input: PageInput,
    client: &str,
    fields: Vec<(String, String)>,
) -> Response {
    let Some(target) = page.intake else {
        return forms::closed(state).await;
    };
    if !state.modules.is_enabled(module) {
        return not_found(state).await;
    }
    let path = uri.path();
    let sent = || match HeaderValue::try_from(format!("{path}?sent=1")) {
        Ok(to) => (StatusCode::SEE_OTHER, [(header::LOCATION, to)]).into_response(),
        Err(e) => server_error(state, "form redirect", &e),
    };
    // Honeypot: pretend it worked.
    if fields
        .iter()
        .any(|(k, v)| k == "website" && !v.trim().is_empty())
    {
        return sent();
    }
    if let Some(res) = forms::rate_limited(state, client).await {
        return res;
    }
    let values = forms::intake_values(state, target, &fields);
    let mut data: serde_json::Map<String, serde_json::Value> =
        values.iter().map(|(k, v)| (k.clone(), json!(v))).collect();
    let def = state.modules.entity(target);
    if def.is_some_and(|d| d.intake_fields.iter().any(|f| f == "page")) {
        data.insert("page".to_owned(), json!(path.trim_start_matches('/')));
    }
    match forms::run_intake(state, target, data.into(), None).await {
        Intake::Created => sent(),
        Intake::Fields(errors) => {
            let form = FormState {
                errors,
                values,
                ..Default::default()
            };
            view(state, module, page, uri, input, form).await
        }
        Intake::Answer(res) => res,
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
