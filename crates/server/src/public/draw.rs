//! The whole of a page: what each block reads, and the page around the drawn
//! nodes (`karb_public::draw`).

use super::*;
use crate::{
    app::AppState,
    booking::{self},
    language::{self, PageLang},
};
use axum::{
    http::header,
    response::{Html, IntoResponse, Response},
};
use karb_core::settings::site::SiteSettings;
use karb_core::site::source;
use karb_core::site::{Page, theme::ThemeSettings};
pub use karb_public::draw::PREVIEW_BANNER;
use karb_public::draw::{Filled, RenderCx, Sections, draw_sections, page_css, with_banner};
use minijinja::{Value, context};
use std::collections::BTreeMap;

/// How long a source's read may take before its block is skipped.
pub(crate) const SOURCE_READ_LIMIT: std::time::Duration = std::time::Duration::from_secs(2);

/// What every block that reads shows, by block id, from one read-only
/// snapshot: each node of the page's tree at any depth, with its binding
/// (`source::binding_of`), read through the kernel (declared fields, the
/// limit), identical bindings once, each within [`SOURCE_READ_LIMIT`]. A
/// block whose module or whose source's module is off, whose binding is
/// invalid, or whose read fails or is late is left out (and so skipped). A
/// module block that reads nothing maps to null, as before.
async fn bound_data(
    state: &AppState,
    page: &Page,
    lang: Option<karb_core::text::Lang>,
) -> BTreeMap<String, serde_json::Value> {
    let mut out = BTreeMap::new();
    let mut done: Vec<(source::Bind, Option<serde_json::Value>)> = vec![];
    let mut read = None;
    let tree = page.doc.to_node();
    for (_, n) in tree.walk() {
        let module = karb_core::site::module_block(&n.type_).map(|m| m.1);
        if module.as_ref().is_some_and(|m| !state.modules.shows(m)) {
            continue;
        }
        let reads = karb_core::site::reads_of(&n.type_);
        // A repeat over a public source reads like a block that reads (stage 5c).
        let own = source::binding_of(&n.props, n.bind.as_ref(), reads.as_ref());
        let Some(bind) = own.or_else(|| source::repeat_source(&n.type_, n.bind.as_ref())) else {
            if module.is_some() && reads.is_none() {
                out.insert(n.id.clone(), serde_json::Value::Null);
            }
            continue;
        };
        let on = source::source(&bind.from).is_some_and(|(owner, _)| state.modules.shows(&owner));
        if !on {
            continue;
        }
        if let Some((_, got)) = done.iter().find(|(b, _)| *b == bind) {
            if let Some(v) = got {
                out.insert(n.id.clone(), v.clone());
            }
            continue;
        }
        if read.is_none() {
            read = karb_core::sdk::Read::begin(&state.read_pool).await.ok();
        }
        let Some(r) = read.as_mut() else { continue };
        let got = match tokio::time::timeout(SOURCE_READ_LIMIT, source::read(r, &bind, lang)).await
        {
            Ok(Ok(v)) => Some(v),
            Ok(Err(e)) => {
                tracing::warn!(page = %page.slug, block = %n.id, error = ?e, "bound data failed; skipped");
                None
            }
            Err(_) => {
                tracing::warn!(page = %page.slug, block = %n.id, "bound data timed out; skipped");
                None
            }
        };
        if let Some(v) = &got {
            out.insert(n.id.clone(), v.clone());
        }
        done.push((bind, got));
    }
    out
}

impl<'a> From<&'a FormState> for Filled<'a> {
    fn from(form: &'a FormState) -> Self {
        Filled {
            sent: form.sent,
            block_id: form.block_id.as_deref(),
            errors: &form.errors,
            values: &form.values,
        }
    }
}

/// Renders a whole page. `form` carries the sent/error state of form blocks
/// (`FormState::default()` for a plain view). `preview` marks a private,
/// unpublished render: a banner, `X-Robots-Tag: noindex` and
/// `Cache-Control: no-store`. `theme` is a draft theme for the preview
/// (`None` renders with the live one).
pub async fn render_page(
    state: &AppState,
    page: &Page,
    form: &FormState,
    preview: bool,
    theme: Option<&ThemeSettings>,
) -> Response {
    render_page_drafts(state, page, form, preview, theme, None, false).await
}

/// [`render_page`] with a draft `site` value too. `draft` marks the page
/// editor's render of an unsaved page: blocks see it as `site.draft`.
pub(crate) async fn render_page_drafts(
    state: &AppState,
    page: &Page,
    form: &FormState,
    preview: bool,
    theme: Option<&ThemeSettings>,
    site_draft: Option<&SiteSettings>,
    draft: bool,
) -> Response {
    let pl = language::for_base(state, Some(&page.slug)).await;
    render_page_in(state, page, form, preview, theme, site_draft, draft, &pl).await
}

/// [`render_page_drafts`] in a given language.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn render_page_in(
    state: &AppState,
    page: &Page,
    form: &FormState,
    preview: bool,
    theme: Option<&ThemeSettings>,
    site_draft: Option<&SiteSettings>,
    draft: bool,
    pl: &PageLang,
) -> Response {
    // Pieces become the nodes of their bodies (UI primitives stage 5c).
    let mut expanded = karb_core::site::expand::expanded(page);
    let page = &expanded;
    // Each booking block reads the free times for the visitor's choices.
    let mut bookings = BTreeMap::new();
    for b in page.doc.blocks() {
        if b.type_ == "booking" {
            let view = booking::with_lang(
                pl.lang,
                !pl.prefix.is_empty(),
                booking::block_view(state, page, b, &form.booking),
            )
            .await;
            bookings.insert(b.id.clone(), view);
        }
    }
    let lang = (!pl.prefix.is_empty()).then_some(pl.lang);
    let bound = bound_data(state, page, lang).await;
    // Each repeat over a source gets one child per item it read.
    karb_core::site::expand::unroll(&mut expanded, &|id, bind| {
        let key = source::source(&bind.from).map(|(_, d)| d.key)?;
        bound.get(id)?[key].as_array().cloned()
    });
    let page = &expanded;
    // A form's consent line links the privacy notice only once it is published.
    let privacy_page = privacy_published(state).await;
    let block_site = context! {
        lang => pl.lang.as_str(),
        privacy_page => privacy_page,
        home => if pl.prefix.is_empty() { "/" } else { pl.prefix.as_str() },
        // The page is in a second language of the site (it has a prefix).
        second => !pl.prefix.is_empty(),
        // The editor's private preview: a block may say why it is empty.
        preview => preview,
        // The page editor's render of an unsaved page: the same, and nothing else.
        draft => draft,
        // Someone signed in is drawing the page, never a visitor.
        signed_in => preview || draft || theme.is_some(),
    };
    let cx = RenderCx {
        renderer: &state.renderer,
        mark: karb_core::site::questions::questions_mark,
        form: form.into(),
        bookings: &bookings,
        bound: &bound,
        site: &block_site,
    };
    // A section whose blocks all draw nothing is left out whole, its style
    // too. A preview (of a changeset, or of a draft) keeps it.
    let keep_empty = preview || theme.is_some();
    let Sections {
        sections,
        uses,
        surfaces,
        drawn,
    } = draw_sections(page, &cx, keep_empty);
    let mut seen = look(state).await;
    if let Some(t) = theme {
        seen.theme = t.clone();
    }
    let resolved = &seen.theme;
    let page_css = page_css(page, resolved, &uses, surfaces, &drawn);
    let (site, theme) = base_ctx_of(state, &seen, site_draft, pl).await;
    let page_css = Value::from_safe_string(page_css);
    match state.renderer.render(
        "page.html",
        context! { site, theme, page => context! { slug => &page.slug, title => &page.title }, sections, page_css },
    ) {
        Ok(html) if preview => (
            [
                (header::HeaderName::from_static("x-robots-tag"), "noindex"),
                (header::CACHE_CONTROL, "no-store"),
            ],
            Html(with_banner(html)),
        )
            .into_response(),
        Ok(html) => ok_html(html),
        Err(e) => server_error(state, "page.html", &e),
    }
}
