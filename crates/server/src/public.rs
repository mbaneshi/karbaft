//! The public site: pages, blog, theme static files, form submissions.

use crate::header_ui::HeaderSettings;
use crate::phone_ui::PhoneSettings;
use crate::style::StyleUse;
use crate::{
    analytics::{self, Visit},
    app::AppState,
    booking::{self, BookingQuery},
    forms,
    language::{self, PageLang},
};
use axum::{
    Router,
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use karb_core::settings::site::SiteSettings;
use karb_core::site::source;
use karb_core::site::{
    Block, ChromeSettings, FooterSettings, Page, Post, Spacing, Surface, block_def, node::Node,
    props_valid, theme::ThemeSettings,
};
use karb_core::theme::scale::{Connector, Hold, Screen, Sequence, SpaceStep, WidthStep};
use minijinja::{Value, context, value::Serde};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

pub fn public_router() -> Router<AppState> {
    Router::new()
        .route("/", get(home))
        .route("/blog", get(blog))
        .route("/blog/{slug}", get(blog_post))
        .route("/{lang}/blog", get(lang_blog).fallback(fallback))
        .route("/static/{*path}", get(static_file))
        .route("/robots.txt", get(crate::seo::robots))
        .route("/sitemap.xml", get(crate::seo::sitemap))
        .route("/rss.xml", get(crate::seo::rss))
        .route("/whats-new", get(crate::whats_new::whats_new))
        .route(
            "/f/{slug}/{block_id}",
            post(forms::submit).layer(DefaultBodyLimit::max(forms::BODY_LIMIT)),
        )
        .merge(booking::routes())
        .merge(crate::demo_link::routes())
        .merge(crate::fleet::demo_routes())
        .route("/{slug}", get(page_by_slug))
        .route("/{lang}/{slug}", get(lang_page).fallback(fallback))
        .route(
            "/{lang}/blog/{slug}",
            get(lang_blog_post).fallback(fallback),
        )
}

/// Every request no route matched (#214). Without it such a request got the
/// framework's empty 404, so `/about/` or an old nested address showed a
/// blank page.
///
/// - The API, the dashboard and static files keep their bare 404: their
///   clients expect JSON or a file, never the site's HTML.
/// - A read whose address only differs by trailing slashes moves, for good,
///   to the address without them (sites moved from other stacks are linked
///   that way).
/// - Any other read gets the site's not-found page.
pub(crate) async fn fallback(State(state): State<AppState>, method: Method, uri: Uri) -> Response {
    let path = uri.path();
    let reserved = ["/v1", "/admin", "/static"].iter().any(|p| {
        path == *p
            || path
                .strip_prefix(p)
                .is_some_and(|rest| rest.starts_with('/'))
    });
    if reserved || !matches!(method, Method::GET | Method::HEAD) {
        return StatusCode::NOT_FOUND.into_response();
    }
    // An alias serves its content at the old address, before any redirect.
    if let Some(served) = alias_served(&state, &uri).await {
        return served;
    }
    // The owner's list of old addresses comes before the trailing-slash
    // rule: a rule for `/old/` is answered as written, in one hop.
    if let Some(verdict) = old_address(&state, &uri).await {
        return answered(not_found(&state).await, Some(verdict));
    }
    if let Some(to) = without_trailing_slash(&uri)
        && let Ok(location) = HeaderValue::try_from(to)
    {
        return (
            StatusCode::MOVED_PERMANENTLY,
            [(header::LOCATION, location)],
        )
            .into_response();
    }
    not_found(&state).await
}

/// What the owner's list of old addresses says about this request, if
/// anything (NC-14, #438). Reads only.
async fn old_address(state: &AppState, uri: &Uri) -> Option<karb_modules::OldAddress> {
    if !state.modules.is_enabled("redirects") {
        return None;
    }
    karb_modules::old_address(&state.read_pool, uri.path()).await
}

/// Turns a 404 `res` into the owner's answer: 301 to the new address, or 410
/// with the same not-found page.
fn answered(res: Response, verdict: Option<karb_modules::OldAddress>) -> Response {
    match verdict {
        Some(karb_modules::OldAddress::Moved(to)) => match HeaderValue::try_from(to) {
            Ok(location) => (
                StatusCode::MOVED_PERMANENTLY,
                [(header::LOCATION, location)],
            )
                .into_response(),
            Err(_) => res,
        },
        Some(karb_modules::OldAddress::Gone) => {
            let (mut parts, body) = res.into_parts();
            parts.status = StatusCode::GONE;
            parts.headers.insert(
                header::CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=3600"),
            );
            Response::from_parts(parts, body)
        }
        None => res,
    }
}

/// An old address: when a read ended in the site's 404, the redirect list may
/// know it. Runs only on a 404, so a live page, a post or a module page
/// always wins and a rule can never hide content.
pub(crate) async fn old_address_or(state: &AppState, uri: &Uri, res: Response) -> Response {
    if res.status() != StatusCode::NOT_FOUND {
        return res;
    }
    if let Some(served) = alias_served(state, uri).await {
        return served;
    }
    let verdict = old_address(state, uri).await;
    answered(res, verdict)
}

/// An alias (NC-19, #449): the old address answers 200 with the content of
/// the page or post it names, never a redirect. Runs only on a 404, so a
/// live address always wins; a missing or unpublished target stays a 404.
async fn alias_served(state: &AppState, uri: &Uri) -> Option<Response> {
    if !state.modules.is_enabled("aliases") {
        return None;
    }
    let res = match karb_modules::alias_target(&state.read_pool, uri.path()).await? {
        karb_modules::AliasTarget::Page(slug) => match load_page(state, &slug).await {
            Ok(Some(page)) => {
                let form = FormState::default();
                render_page(state, &page, &form, false, None).await
            }
            _ => return None,
        },
        karb_modules::AliasTarget::Post(slug) => blog_post_inner(state, slug).await,
    };
    (res.status() == StatusCode::OK).then_some(res)
}

/// The same address without its trailing slashes, or `None` when there is
/// nothing to trim or the result is not plainly an address on this site.
///
/// The result becomes a `Location` header, so it must never point elsewhere:
/// `//host` is a protocol-relative address and browsers read `\` as `/`.
/// Only unreserved characters, `/` and percent-escapes (Persian slugs) pass,
/// and an escaped slash or backslash is refused too.
fn without_trailing_slash(uri: &Uri) -> Option<String> {
    let path = uri.path();
    let trimmed = path.trim_end_matches('/');
    if trimmed.len() == path.len() || trimmed.is_empty() {
        return None;
    }
    let plain = trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'.' | b'_' | b'~' | b'%'));
    let lower = trimmed.to_ascii_lowercase();
    if !plain || trimmed.contains("//") || lower.contains("%2f") || lower.contains("%5c") {
        return None;
    }
    Some(match uri.query() {
        Some(q) => format!("{trimmed}?{q}"),
        None => trimmed.to_owned(),
    })
}

/// The key of an error that belongs to the whole form, not to one field: the
/// form block and the booking block print `errors.<this key>` above their
/// fields (`themes/default/blocks/form.html` and `booking.html` read the same
/// word). Written by the busy answer of a visitor's send.
pub const FORM_WIDE_ERROR: &str = "form";

/// What a form re-render needs (Task 6 passes the errors and values of the
/// submitted block; `sent` comes from `?sent=1` and applies to every form).
#[derive(Debug, Default, Clone)]
pub struct FormState {
    pub sent: bool,
    pub block_id: Option<String>,
    pub errors: BTreeMap<String, String>,
    pub values: BTreeMap<String, String>,
    /// The booking blocks' step choices (`?s=&p=&d=`).
    pub booking: BookingQuery,
}

#[derive(Deserialize)]
struct PageQuery {
    sent: Option<String>,
    s: Option<String>,
    p: Option<String>,
    d: Option<String>,
    w: Option<String>,
}

impl PageQuery {
    fn form_state(&self) -> FormState {
        FormState {
            sent: self.sent.as_deref() == Some("1"),
            booking: BookingQuery::new(self.s.as_deref(), self.p.as_deref(), self.d.as_deref())
                .with_page(self.w.as_deref()),
            ..Default::default()
        }
    }
}

fn ok_html(html: String) -> Response {
    Html(html).into_response()
}

pub(crate) fn server_error(state: &AppState, what: &str, e: &dyn std::fmt::Display) -> Response {
    tracing::error!(error = %e, "{what} failed");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Html(state.renderer.render_error_in(state.live.base().as_str())),
    )
        .into_response()
}

async fn theme(state: &AppState) -> ThemeSettings {
    state
        .settings
        .get_typed::<ThemeSettings>()
        .await
        .unwrap_or_else(|e| {
            tracing::warn!(error = %e, "theme settings unreadable; using defaults");
            ThemeSettings::default()
        })
}

/// The template context every page gets: the site, and the theme as its
/// derived CSS (`{{ theme.css }}`) plus the choices templates may branch on.
pub(crate) async fn base_ctx(state: &AppState) -> (Value, Value) {
    base_ctx_with(state, None).await
}

/// [`base_ctx`] with a draft theme in place of the live one (the changeset
/// preview), so the preview renders what publishing would.
pub(crate) async fn base_ctx_with(
    state: &AppState,
    draft: Option<&ThemeSettings>,
) -> (Value, Value) {
    base_ctx_drafts(state, draft, None).await
}

/// [`base_ctx_with`] with a draft `site` value too (the settings screens'
/// live preview).
pub(crate) async fn base_ctx_drafts(
    state: &AppState,
    draft: Option<&ThemeSettings>,
    site_draft: Option<&SiteSettings>,
) -> (Value, Value) {
    let pl = language::for_base(state, None).await;
    base_ctx_in(state, draft, site_draft, &pl).await
}

/// [`base_ctx_drafts`] for a page in a given language: the language's site
/// name and chrome, `site.lang`, `site.dir` and the switcher's links.
pub(crate) async fn base_ctx_in(
    state: &AppState,
    draft: Option<&ThemeSettings>,
    site_draft: Option<&SiteSettings>,
    pl: &PageLang,
) -> (Value, Value) {
    let published = published_pages(state).await;
    // The privacy notice is linked only once the owner has published it:
    // until then the address answers "not found".
    let privacy_page = published.iter().any(|(slug, _)| slug == "privacy");
    let nav_pages = menu_pages(published);
    // A second language lists only the pages it has, under its own address.
    let nav_pages: Vec<Value> = if pl.prefix.is_empty() {
        nav_pages
    } else {
        language::nav_pages(state, pl.lang, &nav_pages)
            .await
            .into_iter()
            .map(|(slug, title)| {
                context! { slug => format!("{}/{slug}", pl.prefix.trim_start_matches('/')), title => title }
            })
            .collect()
    };
    let has_posts = if pl.prefix.is_empty() {
        has_published_post(state).await
    } else {
        language::has_translated_post(state, pl.lang).await
    };
    let blog_href = format!("{}/blog", pl.prefix);
    let mut chrome = match &pl.chrome {
        Some(c) => c.clone(),
        None => chrome(state).await,
    };
    // No menu leads to a page that is not open yet.
    let closed = crate::readiness::closed_addresses(state).await;
    let leads = |href: &str| crate::readiness::leads_to(&closed, &pl.prefix, href);
    chrome.menu.retain(|m| !leads(&m.href));
    chrome.footer_links.retain(|m| !leads(&m.href));
    if chrome.header_cta_href.as_deref().is_some_and(leads) {
        chrome.header_cta_label = None;
        chrome.header_cta_href = None;
    }
    let nav_pages: Vec<Value> = nav_pages
        .into_iter()
        .filter(|p| {
            let slug = p.get_attr("slug").ok();
            !slug.is_some_and(|s| leads(&format!("/{s}")))
        })
        .collect();
    let site_info = match (site_draft, &pl.site) {
        (Some(s), _) | (None, Some(s)) => Value::from(Serde(s)),
        (None, None) => Value::from(Serde(&*state.live.site())),
    };
    let alternates: Vec<Value> = pl
        .alternates
        .iter()
        .map(|a| context! { lang => a.lang, label => a.label, href => &a.href })
        .collect();
    let hreflangs: Vec<Value> = pl
        .hreflangs
        .iter()
        .map(|(l, u)| context! { lang => *l, url => u })
        .collect();
    // What the chrome says of the store (`karb_modules::store_front`).
    let (on_sale, takes_orders) = if state.modules.is_enabled("shop") {
        karb_modules::store_front(&state.read_pool).await
    } else {
        (false, false)
    };
    // The site's currency, for prices on its pages (`|toman` reads it).
    let currency = match state.read_pool.acquire().await {
        Ok(mut conn) => karb_core::settings::currency_in(&mut conn)
            .await
            .unwrap_or(karb_core::money::Currency::IRR),
        Err(_) => karb_core::money::Currency::IRR,
    };
    let theme = match draft {
        Some(t) => t.clone(),
        None => theme(state).await,
    };
    // A pinned mode: the root carries it and no switch is drawn (`theme.mode`).
    let color_mode = theme.mode.pinned().map_or(Value::UNDEFINED, Value::from);
    let site_info = context! {
        currency => currency.code(),
        cart => takes_orders,
        // The site's own address, for one that is to be copied elsewhere.
        origin => state.config.base_url.as_str().trim_end_matches('/'),
        color_mode => color_mode,
        lang => pl.lang.as_str(), dir => pl.dir, alternates => alternates,
        home => if pl.prefix.is_empty() { "/" } else { pl.prefix.as_str() },
        privacy_page => privacy_page,
        hreflangs => hreflangs, canonical => &pl.canonical, x_default => &pl.x_default,
        // The footer links to the visitor's account only where sign-in is on
        // and a provider is set to carry the code. Read from configuration;
        // a set provider does not prove that it delivers.
        member_login => state.end_users.enabled() && state.end_users.sms_ready(),
        ..site_info
    };
    let phone = state
        .settings
        .get_typed::<PhoneSettings>()
        .await
        .unwrap_or_else(|e| {
            tracing::warn!(error = %e, "phone settings unreadable; the features stay off");
            PhoneSettings::default()
        });
    let stay = state
        .settings
        .get_typed::<HeaderSettings>()
        .await
        .unwrap_or_else(|e| {
            tracing::warn!(error = %e, "header settings unreadable; the header scrolls away");
            HeaderSettings::default()
        })
        .stay;
    let grouped = match &pl.footer {
        Some(f) => f.clone(),
        None => state
            .settings
            .get_typed::<FooterSettings>()
            .await
            .unwrap_or_else(|e| {
                tracing::warn!(error = %e, "footer settings unreadable; the footer stays ungrouped");
                FooterSettings::default()
            }),
    };
    let grouped = footer_groups(&grouped, pl.lang);
    let grouped_footer = !grouped.is_undefined();
    let (header, footer) = render_chrome(
        state,
        (phone.fold_menu, stay, grouped),
        &chrome,
        &site_info,
        &nav_pages,
        (has_posts, &blog_href),
        on_sale.then(|| format!("{}/products", pl.prefix)),
        pl.lang,
    );
    let bar = phone.bar(&pl.prefix, pl.lang);
    let site = context! {
        bar => bar,
        fold => phone.fold_menu,
        stay => stay,
        grouped_footer => grouped_footer,
        nav_pages => nav_pages,
        has_posts => has_posts,
        header => header,
        footer => footer,
        ..site_info
    };
    let css = crate::tokens::site_css(&theme);
    // Every scale value is a checked `Css` (no `;`, braces, quotes or `<`),
    // so it is safe inside a `<style>`.
    let scales = theme.scales();
    let safe = |c: &karb_core::theme::scale::Css| Value::from_safe_string(c.as_str().to_owned());
    let theme = Value::from(std::collections::BTreeMap::from([
        ("css", Value::from_safe_string(css.to_string())),
        ("preset", Value::from(theme.preset.id())),
        ("derivation_version", Value::from(theme.derivation_version)),
        ("type_pair", Value::from(Serde(&theme.type_pair))),
        ("roundness", Value::from(Serde(&theme.roundness))),
        ("density", Value::from(Serde(&theme.density))),
        ("motion", Value::from(Serde(&theme.motion))),
        // `classic` is how every site looked before looks existed: no attribute.
        (
            "look",
            match theme.look.as_str() {
                "classic" => Value::UNDEFINED,
                l => Value::from(l),
            },
        ),
        ("look_css", Value::from_safe_string(theme.look_css())),
        // A site's own first-level heading size wins over a look's motif.
        (
            "own_display",
            Value::from(theme.scales.get("type", "display").is_some()),
        ),
        ("fonts", Value::from(Serde(&theme.fonts()))),
        (
            "screen",
            context! { small => safe(&scales.screen.small), tablet => safe(&scales.screen.tablet), desktop => safe(&scales.screen.desktop) },
        ),
        (
            "width",
            context! { narrow => safe(&scales.width.narrow), page => safe(&scales.width.page) },
        ),
        // A list of pairs, not `context!`: `type` is a Rust keyword.
        (
            "type",
            context! { display => safe(&scales.type_.steps.display) },
        ),
    ]));
    (site, theme)
}

async fn chrome(state: &AppState) -> ChromeSettings {
    state
        .settings
        .get_typed::<ChromeSettings>()
        .await
        .unwrap_or_else(|e| {
            tracing::warn!(error = %e, "chrome settings unreadable; using defaults");
            ChromeSettings::default()
        })
}

/// The menu the header shows: the owner's items, or the automatic one
/// (published pages, then the store once a product is on sale and the blog
/// once it has a published post: a link to an empty list only makes a new
/// site look unfinished).
fn menu_items(
    chrome: &ChromeSettings,
    nav_pages: &[Value],
    blog: (bool, &str),
    store: Option<String>,
    lang: karb_core::text::Lang,
) -> Vec<Value> {
    let (has_posts, blog_href) = blog;
    if !chrome.menu.is_empty() {
        return chrome
            .menu
            .iter()
            .map(|m| context! { label => &m.label, href => &m.href })
            .collect();
    }
    nav_pages
        .iter()
        .map(|p| {
            let slug = p
                .get_attr("slug")
                .ok()
                .map(|s| s.to_string())
                .unwrap_or_default();
            context! { label => p.get_attr("title").ok(), href => format!("/{slug}") }
        })
        .chain(store.map(
            |href| context! { label => crate::wording::t(lang, "nav_products"), href => href },
        ))
        .chain(
            has_posts
                .then(|| context! { label => crate::wording::t(lang, "blog"), href => blog_href }),
        )
        .collect()
}

/// Renders one chrome slot; `None` (the theme's built-in fallback) when the
/// block cannot render.
fn render_slot(state: &AppState, slot: &Node, extra: Value) -> Option<Value> {
    let def = block_def(&slot.type_)?;
    if props_valid(&slot.type_, &slot.props) != Some(true) {
        tracing::warn!(slot = slot.type_, "chrome props invalid; built-in fallback");
        return None;
    }
    let variant = def
        .variant(slot.variant.as_deref())
        .or_else(|| def.variant(None))?;
    let ctx = context! {
        block => context! { type => slot.type_.as_str(), variant => variant.id, props => Value::from(Serde(&slot.props)) },
        ..extra
    };
    match state.renderer.render(variant.template, ctx) {
        Ok(html) => Some(Value::from_safe_string(html)),
        Err(e) => {
            tracing::warn!(slot = slot.type_, error = %e, "chrome render failed; built-in fallback");
            None
        }
    }
}

/// What the grouped footer draws (`fg` in the footer template); undefined,
/// and so today's footer, unless it is switched on and has something in it.
fn footer_groups(f: &FooterSettings, lang: karb_core::text::Lang) -> Value {
    if !f.draws_groups() {
        return Value::UNDEFINED;
    }
    let groups: Vec<Value> = f
        .link_groups
        .iter()
        .filter(|g| !g.links.is_empty())
        .map(|g| {
            let links: Vec<Value> = g
                .links
                .iter()
                .map(|l| context! { label => &l.label, href => &l.href })
                .collect();
            context! { title => &g.title, links => links }
        })
        .collect();
    let hours: Vec<Value> = f
        .hours
        .iter()
        .map(|r| context! { days => &r.days, hours => &r.hours })
        .collect();
    let social: Vec<Value> = f
        .social
        .iter()
        .map(|s| {
            let key = format!("net_{}", format!("{:?}", s.network).to_lowercase());
            context! { name => crate::wording::t(lang, &key), href => &s.href }
        })
        .collect();
    context! {
        address => &f.address,
        phone => &f.phone,
        tel => f.phone.as_deref().map(|p| {
            format!("tel:{}", karb_core::jalali::latin_digits(p).replace([' ', '-'], ""))
        }),
        hours => hours,
        groups => groups,
        social => social,
    }
}

/// The header and footer slots as HTML (`site.header`, `site.footer`).
#[allow(clippy::too_many_arguments)]
fn render_chrome(
    state: &AppState,
    (fold, stay, grouped): (bool, bool, Value),
    chrome: &ChromeSettings,
    site: &Value,
    nav_pages: &[Value],
    blog: (bool, &str),
    store: Option<String>,
    lang: karb_core::text::Lang,
) -> (Option<Value>, Option<Value>) {
    let menu = menu_items(chrome, nav_pages, blog, store, lang);
    // The footer repeats the menu; the owner's footer links follow, minus
    // any the menu already has.
    let in_menu: Vec<String> = menu
        .iter()
        .filter_map(|m| m.get_attr("href").ok().map(|h| h.to_string()))
        .collect();
    let links: Vec<Value> = chrome
        .footer_links
        .iter()
        .filter(|m| !in_menu.contains(&m.href))
        .map(|m| context! { label => &m.label, href => &m.href })
        .collect();
    let header = render_slot(
        state,
        &chrome.header_block(),
        context! { site => site.clone(), menu => menu.clone(), fold => fold, stay => stay },
    );
    let footer = render_slot(
        state,
        &chrome.footer_block(),
        context! { site => site.clone(), menu => menu, links => links, fg => grouped },
    );
    // Done here, on the finished slot, so that no theme has to remember it:
    // a theme prints the owner's links and some of its own.
    let published = site.get_attr("privacy_page").is_ok_and(|p| p.is_true());
    let checked = |html: Value| match html.as_str() {
        Some(h) if !published => Value::from_safe_string(without_privacy_links(h)),
        _ => html,
    };
    (header.map(checked), footer.map(checked))
}

/// `html` without its links to the privacy notice of this site, in either
/// language (`/privacy`, `/en/privacy`).
fn without_privacy_links(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find("<a ") {
        let (before, from) = rest.split_at(at);
        out.push_str(before);
        let open = from.find('>').map_or(from.len(), |i| i + 1);
        let end = from.find("</a>").map_or(from.len(), |i| i + 4);
        if to_privacy(&from[..open]) {
            rest = &from[end..];
        } else {
            out.push_str(&from[..open]);
            rest = &from[open..];
        }
    }
    out.push_str(rest);
    out
}

/// Whether an `<a …>` tag's address is the privacy notice.
fn to_privacy(tag: &str) -> bool {
    let Some((_, value)) = tag.split_once(" href=") else {
        return false;
    };
    let Some(quote) = value.chars().next().filter(|c| matches!(c, '"' | '\'')) else {
        return false;
    };
    let href = value[1..].split(quote).next().unwrap_or_default();
    // A theme may print an address escaped.
    let href = href.replace("&#x2f;", "/");
    let path = href.split(['?', '#']).next().unwrap_or_default();
    let Some(path) = path.strip_prefix('/') else {
        return false;
    };
    let path = path.strip_suffix('/').unwrap_or(path);
    match path.split_once('/') {
        None => path == "privacy",
        Some((lang, page)) => lang.len() == 2 && page == "privacy",
    }
}

pub(crate) async fn not_found(state: &AppState) -> Response {
    not_found_in(state, &language::for_base(state, None).await).await
}

async fn not_found_in(state: &AppState, pl: &PageLang) -> Response {
    let (site, theme) = base_ctx_in(state, None, None, pl).await;
    match state
        .renderer
        .render("not_found.html", context! { site, theme })
    {
        Ok(html) => (StatusCode::NOT_FOUND, Html(html)).into_response(),
        Err(e) => server_error(state, "not_found.html", &e),
    }
}

/// Published pages for the site menu (`site.nav_pages`): every page but the
/// home page and the privacy notice (which the footer links), oldest first.
///
/// This runs for every public page, the 404 page included, so the database
/// picks the slug, title and published flag out of each row. Loading the
/// pages whole here made a site with long pages parse all of its content
/// (tens of megabytes) for every visitor. The rules are those of
/// `Page::lenient`: a slug that is text, a title that is text or else empty,
/// published only when it is `true`; a row that is not JSON is skipped.
pub(crate) async fn nav_pages(state: &AppState) -> Vec<Value> {
    menu_pages(published_pages(state).await)
}

fn menu_pages(published: Vec<(String, String)>) -> Vec<Value> {
    published
        .into_iter()
        .filter(|(slug, _)| slug != "home" && slug != "privacy")
        .map(|(slug, title)| context! { slug => slug, title => title })
        .collect()
}

/// Whether the privacy notice is published, so a link to it leads somewhere.
async fn privacy_published(state: &AppState) -> bool {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM site_page
         WHERE CASE WHEN json_valid(data)
                    THEN json_extract(data, '$.slug') = 'privacy'
                         AND json_type(data, '$.published') = 'true'
                    ELSE 0 END)",
    )
    .fetch_one(&state.pool)
    .await
    .unwrap_or(false)
}

/// The business's own way to be reached, from its published pages: the
/// first phone in a contact block, else the contact page.
pub(crate) async fn business_contact(state: &AppState) -> Option<String> {
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT data FROM site_page
         WHERE CASE WHEN json_valid(data) THEN json_type(data, '$.published') = 'true' ELSE 0 END
         ORDER BY created_at, id",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();
    let pages: Vec<Page> = rows
        .iter()
        .filter_map(|d| Page::lenient(&serde_json::from_str(d).ok()?))
        .collect();
    let phone = pages
        .iter()
        .flat_map(|p| p.doc.blocks().filter(|b| b.type_ == "contact"))
        .flat_map(|b| [&b.props["mobile"], &b.props["phone"]])
        .filter_map(|v| v.as_str())
        .map(|v| {
            v.chars()
                .filter_map(|c| match c {
                    '+' => Some(c),
                    '۰'..='۹' => char::from_digit(u32::from(c) - u32::from('۰'), 10),
                    '٠'..='٩' => char::from_digit(u32::from(c) - u32::from('٠'), 10),
                    c => c.is_ascii_digit().then_some(c),
                })
                .collect::<String>()
        })
        .find(|v| !v.is_empty());
    match phone {
        Some(p) => Some(format!("tel:{p}")),
        None => pages
            .iter()
            .any(|p| p.slug == "contact")
            .then(|| "/contact".to_owned()),
    }
}

/// Every published page, `(slug, title)`, oldest first.
async fn published_pages(state: &AppState) -> Vec<(String, String)> {
    let rows: Vec<(String, String)> = match sqlx::query_as(
        "SELECT json_extract(data, '$.slug'),
                CASE WHEN json_type(data, '$.title') = 'text'
                     THEN json_extract(data, '$.title') ELSE '' END
         FROM site_page
         WHERE CASE WHEN json_valid(data)
                    THEN json_type(data, '$.slug') = 'text'
                         AND json_type(data, '$.published') = 'true'
                    ELSE 0 END
         ORDER BY created_at, id",
    )
    .fetch_all(&state.pool)
    .await
    {
        Ok(rows) => rows,
        Err(e) => {
            tracing::warn!(error = %e, "menu pages failed to load");
            return Vec::new();
        }
    };
    rows
}

pub(crate) async fn load_page(state: &AppState, slug: &str) -> anyhow::Result<Option<Page>> {
    let row: Option<(String,)> =
        sqlx::query_as("SELECT data FROM site_page WHERE json_extract(data, '$.slug') = ?")
            .bind(slug)
            .fetch_optional(&state.pool)
            .await?;
    let Some((data,)) = row else { return Ok(None) };
    let v: serde_json::Value = serde_json::from_str(&data)?;
    Ok(Page::lenient(&v).filter(|p| p.published))
}

/// A stored page by id, published or not (the changeset preview of a
/// theme-only draft).
pub(crate) async fn load_page_by_id(state: &AppState, id: &str) -> anyhow::Result<Option<Page>> {
    let row: Option<(String,)> = sqlx::query_as("SELECT data FROM site_page WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.pool)
        .await?;
    let Some((data,)) = row else { return Ok(None) };
    let v: serde_json::Value = serde_json::from_str(&data)?;
    Ok(Page::lenient(&v))
}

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

/// Per-block data, by block id, at any depth: form state, booking views,
/// bound data, and the site the block templates read.
struct RenderCx<'a> {
    form: &'a FormState,
    bookings: &'a BTreeMap<String, Value>,
    bound: &'a BTreeMap<String, serde_json::Value>,
    site: &'a Value,
    /// Whether the section being drawn is the page's first: a sequence there
    /// opens on the clock.
    first: std::cell::Cell<bool>,
}

/// One page block and what it holds (UI primitives stage 5b). A leaf is
/// [`render_block`] exactly as before; a container renders its children
/// first and, if any renders, its own template with `children` (safe
/// strings) and `block.attrs` (the data attributes of its layout keys).
/// Pushes the style a rendered node uses: a nested block's own keys
/// (`Nested`; a section's own blocks are pushed by the section loop), a
/// container's layout keys and the primitives' base rules. Stops at
/// `node::MAX_NODES` rendered blocks (logged; never a 500).
fn render_node<'a>(
    state: &AppState,
    page: &Page,
    b: &'a Block,
    cx: &RenderCx,
    uses: &mut Vec<StyleUse<'a>>,
    nested: bool,
    count: &mut usize,
) -> Option<String> {
    *count += 1;
    if *count > karb_core::site::node::MAX_NODES {
        if *count == karb_core::site::node::MAX_NODES + 1 {
            tracing::warn!(page = %page.slug, "too many blocks; the rest skipped");
        }
        return None;
    }
    let html = if karb_core::site::is_container(&b.type_) {
        render_container(state, page, b, cx, uses, count)?
    } else {
        let html = render_block(state, page, b, cx.form, cx.bookings, cx.bound, cx.site)?;
        match b.type_.as_str() {
            "divider" => uses.push(StyleUse::Primitive { type_: "divider" }),
            "paragraph" => uses.push(StyleUse::Primitive { type_: "paragraph" }),
            "icon" => uses.push(StyleUse::Primitive { type_: "icon" }),
            "facts" => {
                uses.push(StyleUse::Primitive { type_: "facts" });
                match b.variant.as_deref() {
                    Some("line") => uses.push(StyleUse::Primitive {
                        type_: "facts_line",
                    }),
                    Some("cells") => uses.push(StyleUse::Primitive {
                        type_: "facts_cells",
                    }),
                    _ => {}
                }
            }
            "button" if b.props["kind"] == "brand" => uses.push(StyleUse::Primitive {
                type_: "button_brand",
            }),
            "drawing" => uses.push(StyleUse::Primitive { type_: "drawing" }),
            "steps" => uses.push(StyleUse::Primitive { type_: "steps" }),
            "badge" => uses.push(StyleUse::Primitive { type_: "badge" }),
            "palettes" => uses.push(StyleUse::Primitive { type_: "palettes" }),
            _ => {}
        }
        html
    };
    // A block that writes nothing draws nothing: neither does a container
    // or a section holding only such blocks.
    if html.trim().is_empty() {
        return None;
    }
    if nested {
        if b.type_ == "form" && b.variant.as_deref() == Some("compact") {
            uses.push(StyleUse::CompactFormInColumn);
        }
        let st = b.style.unwrap_or_default();
        for (key, step) in crate::style::block_steps(&st) {
            uses.push(StyleUse::Nested {
                id: &b.id,
                key,
                step,
            });
        }
        uses.extend(crate::style::glow_on_shadow(&b.id, &st, true));
    }
    Some(html)
}

/// Which way a connector runs from each screen on where it changes: across
/// when the blocks are side by side (a row, two or more columns, or tracks,
/// which part them from the tablet screen up).
fn rails(steps: &[crate::style::LayoutStep]) -> Vec<(&'static str, bool)> {
    let mut out: Vec<(&'static str, bool)> = vec![];
    let tracks = steps.iter().any(|(k, _, _)| *k == "tracks");
    for screen in ["", "tablet", "desktop"] {
        let here = steps
            .iter()
            .filter(|(k, s, _)| *s == screen && (*k == "direction" || *k == "columns"))
            .map(|(_, _, v)| *v == "row" || !matches!(*v, "column" | "1"))
            .next()
            .or((tracks && screen == "tablet").then_some(true))
            .or(screen.is_empty().then_some(false));
        if let Some(across) = here
            && out.last().is_none_or(|(_, a)| *a != across)
        {
            out.push((screen, across));
        }
    }
    out
}

/// The data attributes of a block's layout keys: a container's own, and a
/// leaf's `surface`.
fn layout_attrs(b: &Block) -> (Vec<crate::style::LayoutStep>, Vec<[String; 2]>) {
    let steps = crate::style::layout_steps(&b.style.unwrap_or_default());
    let attrs = steps
        .iter()
        .map(|(key, screen, step)| [crate::style::layout_attr(key, screen), (*step).to_owned()])
        .collect();
    (steps, attrs)
}

/// A container whose children render: its template, and its style uses.
fn render_container<'a>(
    state: &AppState,
    page: &Page,
    b: &'a Block,
    cx: &RenderCx,
    uses: &mut Vec<StyleUse<'a>>,
    count: &mut usize,
) -> Option<String> {
    // A stage draws only frames, at most five; anything else is left out.
    let stage = b.type_ == "stage";
    let children: Vec<Value> = b
        .children
        .iter()
        .filter(|c| !stage || c.type_ == "frame")
        .take(if stage { 5 } else { usize::MAX })
        .filter_map(|c| render_node(state, page, c, cx, uses, true, count))
        .map(Value::from_safe_string)
        .collect();
    if children.is_empty() {
        return None;
    }
    let def = block_def(&b.type_)?;
    if props_valid(&b.type_, &b.props) != Some(true) {
        tracing::warn!(page = %page.slug, block = %b.id, "block props invalid; skipped");
        return None;
    }
    let variant = def.variant(b.variant.as_deref()).or(def.variant(None))?;
    let (steps, mut attrs) = layout_attrs(b);
    // What a stage's template needs from its frames: their chip, sentence and tone.
    let frames: Vec<Value> = if stage {
        b.children
            .iter()
            .filter(|c| c.type_ == "frame")
            .take(5)
            .map(|c| {
                let text = |k: &str| c.props.get(k).and_then(serde_json::Value::as_str);
                context! { label => text("label"), chip => text("chip"), note => text("note"), tone => text("tone") }
            })
            .collect()
    } else {
        vec![]
    };
    let connector = b.style.and_then(|s| s.connector).map(Connector::name);
    let rails = connector.map(|_| rails(&steps)).unwrap_or_default();
    if let Some(step) = connector {
        attrs.push(["data-connector".to_owned(), step.to_owned()]);
    }
    for &(screen, across) in &rails {
        let way = if across { "across" } else { "down" };
        attrs.push([crate::style::layout_attr("rail", screen), way.to_owned()]);
    }
    let sequence = b.style.and_then(|s| s.sequence).map(Sequence::name);
    let open = cx.first.get();
    if let Some(step) = sequence {
        let attr = crate::style::sequence_attr(open).to_owned();
        attrs.push([attr, step.to_owned()]);
    }
    let ctx = context! {
        block => context! { id => &b.id, type => &b.type_, variant => variant.id,
            props => Value::from(Serde(&b.props)), attrs => Value::from(Serde(&attrs)), frames => frames },
        children => children,
        site => cx.site.clone(),
    };
    let html = match state.renderer.render(variant.template, ctx) {
        Ok(html) => html,
        Err(e) => {
            tracing::warn!(page = %page.slug, block = %b.id, error = %e, "block render failed; skipped");
            return None;
        }
    };
    uses.push(StyleUse::Primitive { type_: def.type_ });
    uses.extend(sequence.map(|step| StyleUse::Sequence { step, open }));
    uses.extend(
        rails
            .iter()
            .map(|&(screen, across)| StyleUse::Rail { screen, across }),
    );
    if connector == Some("line") && sequence.is_some() {
        uses.push(StyleUse::DrawnRail { open });
    }
    if open && sequence.is_some() {
        uses.extend(b.children.iter().filter_map(|c| {
            let step = c.style.and_then(|s| s.enter)?.name();
            Some(StyleUse::Opening { id: &c.id, step })
        }));
    }
    // Where each child stands in this container (kind `place`).
    let me = b.style.unwrap_or_default();
    for c in &b.children {
        let cell = crate::style::placed(Some((def.type_, &me)), &c.style.unwrap_or_default());
        for (screen, decl) in crate::style::place_steps(&cell) {
            uses.push(StyleUse::Place {
                id: &c.id,
                screen,
                decl,
            });
        }
    }
    if def.type_ == "rail"
        && b.props.get("edge").and_then(serde_json::Value::as_str) == Some("bleed")
    {
        uses.push(StyleUse::Primitive {
            type_: "rail_bleed",
        });
    }
    if stage && b.props.get("ground").and_then(serde_json::Value::as_str) == Some("stripes") {
        uses.push(StyleUse::Primitive {
            type_: "stage_stripes",
        });
    }
    if stage && b.props.get("choose").and_then(serde_json::Value::as_bool) == Some(true) {
        uses.push(StyleUse::Primitive {
            type_: "stage_choose",
        });
    }
    if def.type_ == "rail" && variant.id == "slider" {
        uses.push(StyleUse::Primitive {
            type_: "rail_slider",
        });
    }
    if b.props
        .get("backdrop")
        .and_then(serde_json::Value::as_str)
        .is_some()
    {
        uses.push(StyleUse::Primitive { type_: "backdrop" });
    }
    for (key, screen, step) in steps {
        let type_ = def.type_;
        uses.push(StyleUse::Layout {
            type_,
            key,
            screen,
            step,
        });
    }
    Some(html)
}

/// Renders one block; any problem skips the block (never a 500).
fn render_block(
    state: &AppState,
    page: &Page,
    block: &Block,
    form: &FormState,
    bookings: &BTreeMap<String, Value>,
    bound: &BTreeMap<String, serde_json::Value>,
    site: &Value,
) -> Option<String> {
    let module = karb_core::site::module_block(&block.type_).map(|m| m.0);
    let def = karb_core::site::builtin_blocks()
        .into_iter()
        .find(|b| b.type_ == block.type_)
        .or(module);
    let Some(def) = def else {
        tracing::warn!(page = %page.slug, block = %block.id, type_ = %block.type_, "unknown block type; skipped");
        return None;
    };
    // A block that reads, and a module's block, render only with their data
    // (see `bound_data`).
    let reads = def.data.reads.is_some();
    let data = bound.get(&block.id);
    if (reads || module.is_some()) && data.is_none() {
        return None;
    }
    if props_valid(&block.type_, &block.props) != Some(true) {
        tracing::warn!(page = %page.slug, block = %block.id, "block props invalid; skipped");
        return None;
    }
    // A variant this build does not know (a page from a newer build) falls
    // back to the default layout rather than dropping the content.
    let variant = match def.variant(block.variant.as_deref()) {
        Some(v) => v,
        None => {
            tracing::warn!(page = %page.slug, block = %block.id, "unknown variant; default used");
            def.variant(None)?
        }
    };
    let mine = form.block_id.as_deref() == Some(block.id.as_str());
    let empty = BTreeMap::new();
    let data_value = data
        .map(|v| Value::from(Serde(v)))
        .unwrap_or(Value::UNDEFINED);
    let (_, attrs) = layout_attrs(block);
    let own = context! {
        block => context! { id => &block.id, type => &block.type_, variant => variant.id, props => Value::from(Serde(&block.props)), data => data_value, attrs => Value::from(Serde(&attrs)),
            fill => block.style.and_then(|st| st.text_fill).map_or(Value::UNDEFINED, |b| Value::from(b.name())) },
        page => context! { slug => &page.slug, title => &page.title },
        // The wording function `t()` reads the language from `site`.
        site => site.clone(),
        booking => bookings.get(&block.id).cloned().unwrap_or(Value::UNDEFINED),
        sent => form.sent,
        qv => crate::action::questions_mark(&block.props),
        errors => if mine { &form.errors } else { &empty },
        values => if mine { &form.values } else { &empty },
    };
    // A block that reads also gets its items under the source's key (`posts`
    // for `site.posts`), as its template and theme copies read them.
    let ctx = match data.and_then(serde_json::Value::as_object) {
        Some(named) if reads => {
            let mut all: BTreeMap<String, Value> = named
                .iter()
                .map(|(k, v)| (k.clone(), Value::from(Serde(v))))
                .collect();
            for key in own.try_iter().into_iter().flatten() {
                let v = own.get_item(&key).unwrap_or_default();
                all.insert(key.to_string(), v);
            }
            Value::from(all)
        }
        _ => own,
    };
    match state.renderer.render(variant.template, ctx) {
        // A template that writes nothing draws nothing.
        Ok(html) => Some(html).filter(|h| !h.trim().is_empty()),
        Err(e) => {
            tracing::warn!(page = %page.slug, block = %block.id, error = %e, "block render failed; skipped");
            None
        }
    }
}

/// The visible marker of a private preview.
pub const PREVIEW_BANNER: &str = "پیش‌نمایش — هنوز منتشر نشده";

/// `html` with its first lazy picture loaded at once, or `None` when it has
/// no lazy picture. Only `<img>`: a lazy frame stays lazy.
fn first_picture_eager(html: &str) -> Option<String> {
    const LAZY: &str = " loading=\"lazy\"";
    let at = html.match_indices("<img ").find_map(|(start, _)| {
        let tag = &html[start..start + html[start..].find('>')?];
        tag.find(LAZY).map(|i| start + i)
    })?;
    Some(format!("{}{}", &html[..at], &html[at + LAZY.len()..]))
}

/// Puts the preview banner right after `<body …>` (or first, if a theme has
/// no body tag), so no theme can render a preview that looks published.
fn with_banner(html: String) -> String {
    // Tokens with fallbacks: a theme override may not load the token CSS.
    let banner = format!(
        "<div class=\"preview-banner\" role=\"status\" style=\"position:sticky;top:0;z-index:1000;\
         padding:.6rem 1rem;background:var(--color-state-danger,#b3261e);\
         color:var(--color-text-on-state,#fff);text-align:center;font-weight:700\">\
         {PREVIEW_BANNER}</div>"
    );
    let at = html
        .find("<body")
        .and_then(|i| html[i..].find('>').map(|j| i + j + 1))
        .unwrap_or(0);
    let mut out = html;
    out.insert_str(at, &banner);
    out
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
    };
    let cx = RenderCx {
        form,
        bookings: &bookings,
        bound: &bound,
        site: &block_site,
        first: false.into(),
    };
    let mut count = 0;
    let mut uses = vec![];
    let mut surfaces: BTreeSet<Surface> = BTreeSet::new();
    // The first picture of the page's sections loads at once; the templates
    // mark every one lazy.
    let mut eager_done = false;
    // A section whose blocks all draw nothing is left out whole, its style
    // too. A preview (of a changeset, or of a draft) keeps it.
    let keep_empty = preview || theme.is_some();
    let mut drawn = vec![];
    let sections: Vec<Value> = page
        .doc
        .sections
        .iter()
        .filter_map(|s| {
            let mark = uses.len();
            // The first section that is drawn: an empty one before it is left out.
            cx.first.set(drawn.is_empty());
            let gap = s.gap.map(SpaceStep::name);
            let width = s.width.map(WidthStep::name);
            let (below, from) = (
                s.hide_below.map(Screen::name),
                s.hide_from.map(Screen::name),
            );
            for (key, step) in [
                ("gap", gap),
                ("width", width),
                ("hide_below", below),
                ("hide_from", from),
            ] {
                uses.extend(step.map(|step| StyleUse::Section { key, step }));
            }
            // A held scene: its rules, and each entering block inside takes its share of the stretch.
            if let Some(h) = s.hold {
                uses.push(StyleUse::Hold { step: h.name() });
                let mut entering: Vec<&str> = vec![];
                let mut stack: Vec<&Block> = s.blocks.iter().rev().collect();
                while let Some(b) = stack.pop() {
                    if b.style.and_then(|st| st.enter).is_some() {
                        entering.push(&b.id);
                    }
                    stack.extend(b.children.iter().rev());
                }
                let of = entering.len();
                uses.extend(
                    entering
                        .into_iter()
                        .enumerate()
                        .map(|(nth, id)| StyleUse::Held { id, nth, of }),
                );
            }
            for b in &s.blocks {
                let st = b.style.unwrap_or_default();
                for (key, step) in crate::style::block_steps(&st) {
                    uses.push(StyleUse::Block {
                        id: &b.id,
                        key,
                        step,
                    });
                }
                for (screen, decl) in crate::style::place_steps(&crate::style::placed(None, &st)) {
                    uses.push(StyleUse::Place {
                        id: &b.id,
                        screen,
                        decl,
                    });
                }
                uses.extend(crate::style::glow_on_shadow(&b.id, &st, false));
            }
            let blocks: Vec<Value> = s
                .blocks
                .iter()
                .filter_map(|b| render_node(state, page, b, &cx, &mut uses, false, &mut count))
                .map(|mut html| {
                    if !eager_done && let Some(eager) = first_picture_eager(&html) {
                        html = eager;
                        eager_done = true;
                    }
                    Value::from_safe_string(html)
                })
                .collect();
            if blocks.is_empty() && !keep_empty {
                uses.truncate(mark);
                return None;
            }
            surfaces.extend(s.band);
            drawn.push(s.clone());
            Some(context! {
                band => s.band.map(Surface::name),
                spacing => s.spacing.map(Spacing::name),
                anchor => &s.anchor,
                gap, width, hide_below => below, hide_from => from,
                hold => s.hold.map(Hold::name),
                blocks => blocks,
            })
        })
        .collect();
    let resolved = match theme {
        Some(t) => t.clone(),
        None => self::theme(state).await,
    };
    // Only the style this page uses, sized by the site's own scales; then
    // the scheme of each palette step the page names.
    surfaces.extend(page.doc.blocks().filter_map(|b| b.style?.surface));
    // A stage's stripes: each frame's tone, or the site's tones in order when it names none.
    for b in page.doc.blocks().filter(|b| {
        b.type_ == "stage" && b.props.get("ground").and_then(|g| g.as_str()) == Some("stripes")
    }) {
        for (i, f) in b
            .children
            .iter()
            .filter(|c| c.type_ == "frame")
            .take(5)
            .enumerate()
        {
            let named = f.props.get("tone").and_then(|t| t.as_str());
            let tone = named
                .and_then(|n| {
                    karb_core::theme::scale::Tone::ALL
                        .into_iter()
                        .find(|x| x.name() == n)
                })
                .or(karb_core::theme::scale::Tone::ALL.get(i).copied());
            surfaces.extend(tone.map(Surface::Tone));
        }
    }
    // The tones a stage's frames name for their chip, sentence and ground.
    surfaces.extend(
        page.doc
            .blocks()
            .filter(|b| b.type_ == "frame")
            .filter_map(|b| b.props.get("tone")?.as_str())
            .filter_map(|t| {
                karb_core::theme::scale::Tone::ALL
                    .into_iter()
                    .find(|x| x.name() == t)
            })
            .map(Surface::Tone),
    );
    let mut page_css = crate::style::node_css(&resolved.scales(), &uses);
    page_css += &crate::style::schemes_css(&resolved, &surfaces);
    page_css += &crate::style::joins_css(&resolved.scales(), &drawn);
    page_css += &crate::style::palettes_css(&resolved, page.doc.blocks());
    page_css += &crate::style::text_fill_css(&resolved, &page.doc);
    let (site, theme) = base_ctx_in(state, Some(&resolved), site_draft, pl).await;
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

async fn home(State(state): State<AppState>, Query(q): Query<PageQuery>, visit: Visit) -> Response {
    counted(&state, &visit, home_inner(&state, q).await)
}

/// Counts the view when the response is a 200, then returns it.
pub(crate) fn counted(state: &AppState, visit: &Visit, res: Response) -> Response {
    analytics::count(state, visit, res.status());
    res
}

async fn home_inner(state: &AppState, q: PageQuery) -> Response {
    let state = state.clone();
    match load_page(&state, "home").await {
        Ok(Some(page)) => {
            let form = q.form_state();
            return render_page(&state, &page, &form, false, None).await;
        }
        Ok(None) => {}
        Err(e) => return server_error(&state, "home page lookup", &e),
    }
    let (site, theme) = base_ctx(&state).await;
    match state.renderer.render("home.html", context! { site, theme }) {
        Ok(html) => ok_html(html),
        Err(e) => server_error(&state, "home.html", &e),
    }
}

async fn page_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(q): Query<PageQuery>,
    visit: Visit,
    uri: Uri,
) -> Response {
    if let Some(lang) = language::parse(&slug)
        && language::claims(&state, lang).await
    {
        let res = lang_inner(&state, lang, "home", q).await;
        return counted(&state, &visit, res);
    }
    let res = match load_page(&state, &slug).await {
        Ok(Some(page)) => {
            let form = q.form_state();
            render_page(&state, &page, &form, false, None).await
        }
        Ok(None) => not_found(&state).await,
        Err(e) => server_error(&state, "page lookup", &e),
    };
    let res = old_address_or(&state, &uri, res).await;
    counted(&state, &visit, res)
}

/// `/{lang}/{slug}`: a page in a second language. Any other two-segment
/// address is what the router's fallback has always made of it.
async fn lang_page(
    State(state): State<AppState>,
    Path((code, slug)): Path<(String, String)>,
    Query(q): Query<PageQuery>,
    visit: Visit,
    method: Method,
    uri: Uri,
) -> Response {
    let Some(lang) = language::parse(&code) else {
        return fallback(State(state), method, uri).await;
    };
    let res = lang_inner(&state, lang, &slug, q).await;
    let res = old_address_or(&state, &uri, res).await;
    counted(&state, &visit, res)
}

async fn lang_inner(
    state: &AppState,
    lang: karb_core::text::Lang,
    slug: &str,
    q: PageQuery,
) -> Response {
    let to_base = |code: StatusCode| {
        let to = if slug == "home" {
            "/".to_owned()
        } else {
            format!("/{slug}")
        };
        (code, [(header::LOCATION, to)]).into_response()
    };
    let Some(pl) = language::for_lang(state, lang, Some(slug)).await else {
        if language::plain_slug(slug) && language::retired(state, lang).await {
            return to_base(StatusCode::MOVED_PERMANENTLY);
        }
        return not_found(state).await;
    };
    if !language::plain_slug(slug) {
        return not_found_in(state, &pl.without_head()).await;
    }
    match language::translated_page(state, lang, slug).await {
        Some(page) => {
            render_page_in(state, &page, &q.form_state(), false, None, None, false, &pl).await
        }
        // A page with no translation yet: the base page, not a dead link.
        None if matches!(load_page(state, slug).await, Ok(Some(_))) => to_base(StatusCode::FOUND),
        None => not_found_in(state, &pl.without_head()).await,
    }
}

/// Valid when it starts `YYYY-MM-DD`; ISO-8601 strings then sort chronologically.
fn date_key(post: &Post) -> Option<&str> {
    let s = post.published_at.as_deref()?;
    let b = s.as_bytes();
    let ok = b.len() >= 10
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[7] == b'-'
        && b[8..10].iter().all(u8::is_ascii_digit);
    ok.then_some(s)
}

/// Whether the blog has anything to show (the automatic menu links to it
/// only then). If the lookup fails the link stays, as it always was.
async fn has_published_post(state: &AppState) -> bool {
    let found: Result<bool, sqlx::Error> = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM site_post p WHERE json_extract(p.data, '$.published') = 1
            AND NOT EXISTS (SELECT 1 FROM record_language r WHERE r.target_id = p.id))",
    )
    .fetch_one(&state.pool)
    .await;
    found.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "published-post lookup failed");
        true
    })
}

/// The order of `/blog` in SQL, over a row that has `at` (the publish time)
/// and `slug`: valid ISO dates newest first, then slug; posts without one
/// last, by slug. The same order as [`sort_newest`]; the feed and the posts
/// block take it from here.
macro_rules! newest_first {
    () => {
        "CASE WHEN at GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]*' \
              THEN at END DESC NULLS LAST, slug"
    };
}
pub(crate) use newest_first;

/// Rows one query of [`newest_published_on`] reads.
const NEWEST_PAGE: i64 = 64;

/// At most `limit` published posts of the base language, newest first: the
/// first `limit` of [`published_posts_on`], read without the rest (the
/// posts block shows at most 12). A stored row that does not read as a post
/// is skipped, as there, and the next one takes its place.
pub(crate) async fn newest_published_on(
    conn: &mut sqlx::SqliteConnection,
    limit: usize,
) -> anyhow::Result<Vec<Post>> {
    let mut out = Vec::with_capacity(limit.min(16));
    let mut offset: i64 = 0;
    while out.len() < limit {
        let rows: Vec<(String,)> = sqlx::query_as(concat!(
            "SELECT data FROM (
                 SELECT p.rowid AS n, p.data,
                        json_extract(p.data, '$.published_at') AS at,
                        json_extract(p.data, '$.slug') AS slug
                 FROM site_post p
                 WHERE json_extract(p.data, '$.published') = 1
                   AND NOT EXISTS (SELECT 1 FROM record_language r WHERE r.target_id = p.id)
             )
             ORDER BY ",
            newest_first!(),
            ", n LIMIT ? OFFSET ?"
        ))
        .bind(NEWEST_PAGE)
        .bind(offset)
        .fetch_all(&mut *conn)
        .await?;
        let read = rows.len() as i64;
        offset += read;
        for (d,) in rows {
            match serde_json::from_str::<Post>(&d) {
                Ok(p) if p.published && out.len() < limit => out.push(p),
                Ok(_) => {}
                Err(e) => tracing::warn!(error = %e, "stored post unreadable; skipped"),
            }
        }
        if read < NEWEST_PAGE {
            break;
        }
    }
    Ok(out)
}

/// The published base-language post with this slug, as `/blog` lists it:
/// the first of [`published_posts_on`] whose slug is exactly `slug`, read
/// without the others.
pub(crate) async fn published_post_on(
    conn: &mut sqlx::SqliteConnection,
    slug: &str,
) -> anyhow::Result<Option<Post>> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT p.data FROM site_post p
         WHERE json_extract(p.data, '$.slug') = ?
           AND NOT EXISTS (SELECT 1 FROM record_language r WHERE r.target_id = p.id)",
    )
    .bind(slug)
    .fetch_all(&mut *conn)
    .await?;
    let mut posts = parse_published(rows);
    posts.retain(|p| p.slug == slug);
    sort_newest(&mut posts);
    Ok(posts.into_iter().next())
}

fn parse_published(rows: Vec<(String,)>) -> Vec<Post> {
    rows.into_iter()
        .filter_map(|(d,)| match serde_json::from_str::<Post>(&d) {
            Ok(p) => Some(p),
            Err(e) => {
                tracing::warn!(error = %e, "stored post unreadable; skipped");
                None
            }
        })
        .filter(|p| p.published)
        .collect()
}

async fn published_posts(state: &AppState) -> anyhow::Result<Vec<Post>> {
    let mut conn = state.pool.acquire().await?;
    published_posts_on(&mut conn).await
}

/// The published posts of the base language, newest first, on a given
/// connection (the public source `site.posts` reads them on the read-only
/// snapshot). A post written in a second language is not among them: it is
/// listed under its own language (`language::translated_posts_of`).
pub(crate) async fn published_posts_on(
    conn: &mut sqlx::SqliteConnection,
) -> anyhow::Result<Vec<Post>> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT p.data FROM site_post p
         WHERE NOT EXISTS (SELECT 1 FROM record_language r WHERE r.target_id = p.id)",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut posts = parse_published(rows);
    sort_newest(&mut posts);
    Ok(posts)
}

/// Newest first; missing or malformed dates last, then by slug.
pub(crate) fn sort_newest(posts: &mut [Post]) {
    posts.sort_by(|a, b| match (date_key(a), date_key(b)) {
        (Some(x), Some(y)) => y.cmp(x).then_with(|| a.slug.cmp(&b.slug)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.slug.cmp(&b.slug),
    });
}

async fn blog(State(state): State<AppState>, visit: Visit) -> Response {
    counted(&state, &visit, blog_inner(&state).await)
}

async fn blog_inner(state: &AppState) -> Response {
    let state = state.clone();
    let posts = match published_posts(&state).await {
        Ok(p) => p,
        Err(e) => return server_error(&state, "blog lookup", &e),
    };
    let pl = language::for_base_of(&state, language::Subject::Blog).await;
    let (site, theme) = base_ctx_in(&state, None, None, &pl).await;
    match state.renderer.render(
        "blog.html",
        context! { site, theme, posts => Value::from(Serde(&posts)) },
    ) {
        Ok(html) => ok_html(html),
        Err(e) => server_error(&state, "blog.html", &e),
    }
}

async fn blog_post(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    visit: Visit,
    uri: Uri,
) -> Response {
    let res = blog_post_inner(&state, slug).await;
    let res = old_address_or(&state, &uri, res).await;
    counted(&state, &visit, res)
}

async fn blog_post_inner(state: &AppState, slug: String) -> Response {
    let state = state.clone();
    let found = match state.pool.acquire().await {
        Ok(mut conn) => published_post_on(&mut conn, &slug).await,
        Err(e) => Err(e.into()),
    };
    let post = match found {
        Ok(Some(p)) => p,
        Ok(None) => return not_found(&state).await,
        Err(e) => return server_error(&state, "post lookup", &e),
    };
    let pl = language::for_base_of(&state, language::Subject::Post(&slug)).await;
    let (site, theme) = base_ctx_in(&state, None, None, &pl).await;
    match state.renderer.render(
        "post.html",
        context! { site, theme, post => Value::from(Serde(&post)) },
    ) {
        Ok(html) => ok_html(html),
        Err(e) => server_error(&state, "post.html", &e),
    }
}

/// `/{lang}/blog`: the translated posts of a second language.
async fn lang_blog(
    State(state): State<AppState>,
    Path(code): Path<String>,
    visit: Visit,
    method: Method,
    uri: Uri,
) -> Response {
    let Some(lang) = language::parse(&code) else {
        return fallback(State(state), method, uri).await;
    };
    let res = lang_blog_inner(&state, lang, None).await;
    counted(&state, &visit, res)
}

/// `/{lang}/blog/{slug}`: one translated post.
async fn lang_blog_post(
    State(state): State<AppState>,
    Path((code, slug)): Path<(String, String)>,
    visit: Visit,
    method: Method,
    uri: Uri,
) -> Response {
    let Some(lang) = language::parse(&code) else {
        return fallback(State(state), method, uri).await;
    };
    let res = lang_blog_inner(&state, lang, Some(&slug)).await;
    let res = old_address_or(&state, &uri, res).await;
    counted(&state, &visit, res)
}

async fn lang_blog_inner(
    state: &AppState,
    lang: karb_core::text::Lang,
    slug: Option<&str>,
) -> Response {
    let subject = match slug {
        Some(s) => language::Subject::Post(s),
        None => language::Subject::Blog,
    };
    let Some(pl) = language::for_lang_of(state, lang, subject).await else {
        if language::retired(state, lang).await {
            let to = slug.map_or("/blog".to_owned(), |s| format!("/blog/{s}"));
            return (StatusCode::MOVED_PERMANENTLY, [(header::LOCATION, to)]).into_response();
        }
        return not_found(state).await;
    };
    // One post: only that slug is read and translated.
    let posts = language::translated_posts_of(state, lang, slug).await;
    let (site, theme) = base_ctx_in(state, None, None, &pl).await;
    let (template, ctx) = match slug {
        None => (
            "blog.html",
            context! { site, theme, posts => Value::from(Serde(&posts)) },
        ),
        Some(s) => match posts.into_iter().find(|p| p.slug == s) {
            Some(post) => (
                "post.html",
                context! { site, theme, post => Value::from(Serde(&post)) },
            ),
            None => return not_found_in(state, &pl.without_head()).await,
        },
    };
    match state.renderer.render(template, ctx) {
        Ok(html) => ok_html(html),
        Err(e) => server_error(state, template, &e),
    }
}

/// Theme files are cached by browsers for a day and revalidated by content
/// hash after that, so moving between pages never re-downloads the font
/// (which made the text jump from the fallback font on every click).
async fn static_file(
    State(state): State<AppState>,
    Path(path): Path<String>,
    headers: HeaderMap,
) -> Response {
    let Some((bytes, mime)) = state.renderer.static_file(&path) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let etag = static_etag(&bytes);
    let fresh = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.split(',').any(|t| t.trim() == etag));
    let common = [
        (header::CACHE_CONTROL, STATIC_CACHE.to_owned()),
        (header::ETAG, etag),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
    ];
    if fresh {
        return (StatusCode::NOT_MODIFIED, common).into_response();
    }
    (common, [(header::CONTENT_TYPE, mime)], bytes).into_response()
}

const STATIC_CACHE: &str = "public, max-age=86400";

pub(crate) fn static_etag(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let d = Sha256::digest(bytes);
    let hex: String = d[..12].iter().map(|b| format!("{b:02x}")).collect();
    format!("\"{hex}\"")
}

#[cfg(test)]
mod privacy_link_tests {
    use super::without_privacy_links;

    #[test]
    fn only_links_to_this_sites_notice_are_taken_out() {
        let kept = r##"<a href="/privacy-policy">a</a><a href="/blog/privacy">b</a><a href="https://example.com/privacy">c</a><a href="#">d</a><a>e</a>"##;
        assert_eq!(without_privacy_links(kept), kept);
        let gone = r#"<a href="/privacy">a</a><a class="x" href="/en/privacy/">b</a><a href='/privacy?x#y' rel="noopener"><bdi>c</bdi></a><a href="&#x2f;privacy">d</a>"#;
        assert_eq!(without_privacy_links(&format!("<p>{gone}</p>")), "<p></p>");
    }
}

#[cfg(test)]
mod first_picture_tests {
    use super::first_picture_eager;

    #[test]
    fn only_the_first_picture_loads_at_once() {
        let html = r#"<iframe loading="lazy"></iframe><img src="a" alt="" loading="lazy"><img src="b" loading="lazy">"#;
        let want =
            r#"<iframe loading="lazy"></iframe><img src="a" alt=""><img src="b" loading="lazy">"#;
        assert_eq!(first_picture_eager(html).as_deref(), Some(want));
        assert_eq!(first_picture_eager("<p>no picture</p>"), None);
        assert_eq!(first_picture_eager(r#"<img src="a">"#), None);
    }
}

#[cfg(test)]
mod posts_bounded_tests {
    //! The bounded post reads give exactly what the whole-list reads gave, on
    //! the same data: one post by slug (base language and a second language),
    //! and the newest N for the posts block.

    use crate::language::{translated_newest_on, translated_posts_on, translated_posts_where};
    use crate::public::{newest_published_on, published_post_on, published_posts_on};
    use karb_core::config::Config;
    use karb_core::module::{Capabilities, Module};
    use karb_core::site::{Post, SiteModule};
    use karb_core::text::Lang;
    use serde_json::{Value, json};
    use sqlx::SqlitePool;

    async fn pool() -> (tempfile::TempDir, SqlitePool) {
        let dir = tempfile::tempdir().unwrap();
        let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
        let state = crate::app::build_state(
            Config::minimal(dir.path()),
            modules,
            Capabilities::default(),
        )
        .await
        .unwrap();
        (dir, state.pool.clone())
    }

    async fn put(pool: &SqlitePool, id: &str, data: Value) {
        sqlx::query(
            "INSERT INTO site_post (id, data, version, search_key, created_at, updated_at)
             VALUES (?, ?, 1, '', '2026-12-01T00:00:00.000Z', '2026-12-01T00:00:00.000Z')",
        )
        .bind(id)
        .bind(data.to_string())
        .execute(pool)
        .await
        .unwrap();
    }

    fn post(slug: &str, at: Value, published: bool) -> Value {
        json!({"slug": slug, "title": format!("عنوان {slug}"), "body": format!("متن {slug}"),
               "published": published, "published_at": at})
    }

    /// Posts that test the order and the lookups: equal dates, a bare day, an
    /// invalid, empty and missing date, a future date, a draft, slugs that
    /// differ in case and in Arabic and Persian letters, and a row that does
    /// not read as a post. (Two posts cannot share a slug: the table's unique
    /// index refuses it.)
    async fn mixed(pool: &SqlitePool) -> Vec<String> {
        let rows = [
            ("p01", post("a", json!("2026-12-10T08:00:00.000Z"), true)),
            ("p02", post("b", json!("2026-12-10T08:00:00.000Z"), true)),
            ("p03", post("c", json!("2026-12-09"), true)),
            ("p04", post("d", json!("soon"), true)),
            ("p05", post("e", json!(""), true)),
            ("p06", post("f", Value::Null, true)),
            (
                "p07",
                post("future", json!("2099-01-01T00:00:00.000Z"), true),
            ),
            (
                "p08",
                post("draft", json!("2026-12-11T00:00:00.000Z"), false),
            ),
            (
                "p09",
                post("Hello", json!("2026-12-08T00:00:00.000Z"), true),
            ),
            (
                "p10",
                post("hello", json!("2026-12-07T00:00:00.000Z"), true),
            ),
            ("p11", post("كتاب", json!("2026-12-06T00:00:00.000Z"), true)),
            ("p12", post("کتاب", json!("2026-12-05T00:00:00.000Z"), true)),
            ("p15", json!({"slug": "broken", "published": true})),
        ];
        for (id, data) in rows {
            put(pool, id, data).await;
        }
        [
            "a", "b", "c", "d", "e", "f", "future", "draft", "Hello", "hello", "HELLO", "كتاب",
            "کتاب", "broken", "missing", "",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    fn as_json(p: &Option<Post>) -> Value {
        serde_json::to_value(p).unwrap()
    }

    #[tokio::test]
    async fn one_post_by_slug_is_the_one_the_whole_list_gave() {
        let (_d, pool) = pool().await;
        let slugs = mixed(&pool).await;
        let mut conn = pool.acquire().await.unwrap();
        let all = published_posts_on(&mut conn).await.unwrap();
        for slug in &slugs {
            let old = all.iter().find(|p| &p.slug == slug).cloned();
            let new = published_post_on(&mut conn, slug).await.unwrap();
            assert_eq!(as_json(&new), as_json(&old), "slug {slug:?}");
        }
    }

    #[tokio::test]
    async fn the_newest_n_are_the_first_n_of_the_whole_list() {
        let (_d, pool) = pool().await;
        mixed(&pool).await;
        // More than one page of rows, with drafts and unreadable rows between.
        for n in 0..150 {
            let id = format!("q{n:03}");
            let data = match n % 10 {
                3 => post(
                    &format!("draft{n}"),
                    json!("2026-11-01T00:00:00.000Z"),
                    false,
                ),
                7 => json!({"slug": format!("bad{n}"), "published": true}),
                _ => post(
                    &format!("s{n:03}"),
                    json!(format!("2026-11-{:02}", 1 + n % 28)),
                    true,
                ),
            };
            put(&pool, &id, data).await;
        }
        let mut conn = pool.acquire().await.unwrap();
        let all = published_posts_on(&mut conn).await.unwrap();
        for limit in [0, 1, 2, 3, 5, 12, 63, 64, 65, 130, 500] {
            let old: Vec<Post> = all.iter().take(limit).cloned().collect();
            let new = newest_published_on(&mut conn, limit).await.unwrap();
            assert_eq!(
                serde_json::to_value(&new).unwrap(),
                serde_json::to_value(&old).unwrap(),
                "limit {limit}"
            );
        }
    }

    #[tokio::test]
    async fn one_post_in_a_second_language_is_the_one_the_whole_list_gave() {
        let (_d, pool) = pool().await;
        let mut slugs = mixed(&pool).await;
        // Written in English; a base post translated (published); one with a
        // translation not yet published; one with none.
        put(
            &pool,
            "e01",
            post("own-en", json!("2026-12-03T00:00:00.000Z"), true),
        )
        .await;
        sqlx::query("INSERT INTO record_language (target_id, lang) VALUES ('e01', 'en')")
            .execute(&pool)
            .await
            .unwrap();
        for (target, published) in [("p01", 1), ("p02", 0)] {
            let fields = json!({"title": {"text": "Title", "source_hash": "x"},
                                "body": {"text": "Body", "source_hash": "y"}});
            sqlx::query(
                "INSERT INTO translation (target_type, target_id, lang, data, published, updated_at, updated_by)
                 VALUES ('post', ?, 'en', ?, ?, '2026-12-01T00:00:00.000Z', 'k')",
            )
            .bind(target)
            .bind(fields.to_string())
            .bind(published)
            .execute(&pool)
            .await
            .unwrap();
        }
        slugs.push("own-en".to_owned());
        let mut conn = pool.acquire().await.unwrap();
        let all = translated_posts_on(&mut conn, Lang::En).await;
        assert!(
            all.iter().any(|p| p.slug == "a" && p.title == "Title"),
            "the fixture translates"
        );
        for slug in &slugs {
            let old = all.iter().find(|p| &p.slug == slug).cloned();
            let new = translated_posts_where(&mut conn, Lang::En, Some(slug))
                .await
                .into_iter()
                .find(|p| &p.slug == slug);
            assert_eq!(as_json(&new), as_json(&old), "slug {slug:?}");
        }
    }

    #[tokio::test]
    async fn the_newest_n_in_a_second_language_are_the_first_n_of_its_list() {
        let (_d, pool) = pool().await;
        mixed(&pool).await;
        for n in 0..150 {
            let id = format!("q{n:03}");
            put(
                &pool,
                &id,
                post(
                    &format!("s{n:03}"),
                    json!(format!("2026-11-{:02}", 1 + n % 28)),
                    n % 10 != 3,
                ),
            )
            .await;
            // Every third written in English, every fifth translated, the rest
            // only in the base language (not shown in English).
            if n % 3 == 0 {
                sqlx::query("INSERT INTO record_language (target_id, lang) VALUES (?, 'en')")
                    .bind(&id)
                    .execute(&pool)
                    .await
                    .unwrap();
            } else if n % 5 == 0 {
                let fields = json!({"title": {"text": format!("T{n}"), "source_hash": "x"}});
                sqlx::query(
                    "INSERT INTO translation (target_type, target_id, lang, data, published, updated_at, updated_by)
                     VALUES ('post', ?, 'en', ?, 1, '2026-12-01T00:00:00.000Z', 'k')",
                )
                .bind(&id)
                .bind(fields.to_string())
                .execute(&pool)
                .await
                .unwrap();
            }
        }
        let mut conn = pool.acquire().await.unwrap();
        let all = translated_posts_on(&mut conn, Lang::En).await;
        assert!(all.len() > 64, "more than one page: {}", all.len());
        for limit in [0, 1, 3, 12, 64, 65, 500] {
            let old: Vec<Post> = all.iter().take(limit).cloned().collect();
            let new = translated_newest_on(&mut conn, Lang::En, limit).await;
            assert_eq!(
                serde_json::to_value(&new).unwrap(),
                serde_json::to_value(&old).unwrap(),
                "limit {limit}"
            );
        }
    }

    /// Few posts in the second language among many: the block still finds
    /// them, and only them, without reading the others.
    #[tokio::test]
    async fn a_few_translated_among_many_are_found() {
        let (_d, pool) = pool().await;
        for n in 0..150 {
            put(
                &pool,
                &format!("m{n:03}"),
                post(
                    &format!("m{n:03}"),
                    json!(format!("2026-10-{:02}", 1 + n % 28)),
                    true,
                ),
            )
            .await;
        }
        for target in ["m010", "m140"] {
            let fields = json!({"title": {"text": "T", "source_hash": "x"}});
            sqlx::query(
                "INSERT INTO translation (target_type, target_id, lang, data, published, updated_at, updated_by)
                 VALUES ('post', ?, 'en', ?, 1, '2026-12-01T00:00:00.000Z', 'k')",
            )
            .bind(target)
            .bind(fields.to_string())
            .execute(&pool)
            .await
            .unwrap();
        }
        let mut conn = pool.acquire().await.unwrap();
        let all = translated_posts_on(&mut conn, Lang::En).await;
        assert_eq!(all.len(), 2);
        let new = translated_newest_on(&mut conn, Lang::En, 3).await;
        assert_eq!(
            serde_json::to_value(&new).unwrap(),
            serde_json::to_value(&all).unwrap()
        );
    }
}
