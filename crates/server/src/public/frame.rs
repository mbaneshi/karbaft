//! The frame of a page: the look, the header and footer, the menu, the not-found
//! page and the reads of a stored page.

use super::*;
use crate::phone_ui::PhoneSettings;
use crate::render::{Host, Renderer};
use crate::{
    app::AppState,
    booking::BookingQuery,
    language::{self, PageLang},
};
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use karb_core::settings::site::SiteSettings;
use karb_core::site::{
    ChromeSettings, Page, block_def, chrome::MenuItem, node::Node, props_valid,
    theme::ThemeSettings,
};
use minijinja::{Value, context, value::Serde};
use serde::Deserialize;
use std::collections::BTreeMap;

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
pub(super) struct PageQuery {
    sent: Option<String>,
    s: Option<String>,
    p: Option<String>,
    d: Option<String>,
    w: Option<String>,
}

impl PageQuery {
    pub(super) fn form_state(&self) -> FormState {
        FormState {
            sent: self.sent.as_deref() == Some("1"),
            booking: BookingQuery::new(self.s.as_deref(), self.p.as_deref(), self.d.as_deref())
                .with_page(self.w.as_deref()),
            ..Default::default()
        }
    }
}

pub(super) fn ok_html(html: String) -> Response {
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

/// The stored theme and whether the header stays, asked once a page in one snapshot.
pub(super) async fn look(state: &AppState) -> karb_public::Look {
    match state.modules.read("public", &state.read_pool).await {
        Ok(mut read) => karb_public::look(&mut read).await,
        Err(e) => {
            tracing::warn!(error = ?e, "the look could not be read; using defaults");
            karb_public::Look::default()
        }
    }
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
    let mut seen = look(state).await;
    if let Some(t) = draft {
        seen.theme = t.clone();
    }
    base_ctx_of(state, &seen, site_draft, pl).await
}

/// [`base_ctx_in`] with the look already in hand.
pub(super) async fn base_ctx_of(
    state: &AppState,
    seen: &karb_public::Look,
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
    let (on_sale, takes_orders) = karb_modules::store_front(&state.modules, &state.read_pool).await;
    // The site's currency, for prices on its pages (`|toman` reads it).
    let currency = match state.read_pool.acquire().await {
        Ok(mut conn) => karb_core::settings::currency_in(&mut conn)
            .await
            .unwrap_or(karb_core::money::Currency::IRR),
        Err(_) => karb_core::money::Currency::IRR,
    };
    let site_info = context! {
        currency => currency.code(),
        cart => takes_orders,
        // The site's own address, for one that is to be copied elsewhere.
        origin => state.config.base_url.as_str().trim_end_matches('/'),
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
    let stay = seen.stay;
    let pairs = |items: &[MenuItem]| -> Vec<(String, String)> {
        items
            .iter()
            .map(|m| (m.label.clone(), m.href.clone()))
            .collect()
    };
    let (header_block, footer_block) = (chrome.header_block(), chrome.footer_block());
    let (menu, footer_links) = (pairs(&chrome.menu), pairs(&chrome.footer_links));
    let (header, footer) = render_chrome(
        &state.renderer,
        (phone.fold_menu, stay),
        Chrome {
            header: &header_block,
            footer: &footer_block,
            menu: &menu,
            footer_links: &footer_links,
        },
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
        nav_pages => nav_pages,
        has_posts => has_posts,
        header => header,
        footer => footer,
        ..site_info
    };
    let theme = &seen.theme;
    let css = crate::tokens::site_css(theme);
    // Every scale value is a checked `Css` (no `;`, braces, quotes or `<`),
    // so it is safe inside a `<style>`.
    let scales = theme.scales();
    let safe = |c: &karb_theme::scale::Css| Value::from_safe_string(c.as_str().to_owned());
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

/// What the header and footer are drawn from: the two slots' blocks and the
/// owner's own items, label and address.
struct Chrome<'a> {
    header: &'a Node,
    footer: &'a Node,
    menu: &'a [(String, String)],
    footer_links: &'a [(String, String)],
}

/// The menu the header shows: the owner's items, or the automatic one
/// (published pages, then the store once a product is on sale and the blog
/// once it has a published post: a link to an empty list only makes a new
/// site look unfinished).
fn menu_items(
    words: Host,
    own: &[(String, String)],
    nav_pages: &[Value],
    blog: (bool, &str),
    store: Option<String>,
    lang: karb_core::text::Lang,
) -> Vec<Value> {
    let (has_posts, blog_href) = blog;
    if !own.is_empty() {
        return own
            .iter()
            .map(|(label, href)| context! { label => label, href => href })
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
        .chain(
            store.map(
                |href| context! { label => (words.words)(lang, "nav_products"), href => href },
            ),
        )
        .chain(
            has_posts.then(|| context! { label => (words.words)(lang, "blog"), href => blog_href }),
        )
        .collect()
}

/// Renders one chrome slot; `None` (the theme's built-in fallback) when the
/// block cannot render.
fn render_slot(renderer: &Renderer, slot: &Node, extra: Value) -> Option<Value> {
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
    match renderer.render(variant.template, ctx) {
        Ok(html) => Some(Value::from_safe_string(html)),
        Err(e) => {
            tracing::warn!(slot = slot.type_, error = %e, "chrome render failed; built-in fallback");
            None
        }
    }
}

/// The header and footer slots as HTML (`site.header`, `site.footer`).
#[allow(clippy::too_many_arguments)]
fn render_chrome(
    renderer: &Renderer,
    (fold, stay): (bool, bool),
    chrome: Chrome,
    site: &Value,
    nav_pages: &[Value],
    blog: (bool, &str),
    store: Option<String>,
    lang: karb_core::text::Lang,
) -> (Option<Value>, Option<Value>) {
    let menu = menu_items(renderer.host, chrome.menu, nav_pages, blog, store, lang);
    // The footer repeats the menu; the owner's footer links follow, minus
    // any the menu already has.
    let in_menu: Vec<String> = menu
        .iter()
        .filter_map(|m| m.get_attr("href").ok().map(|h| h.to_string()))
        .collect();
    let links: Vec<Value> = chrome
        .footer_links
        .iter()
        .filter(|(_, href)| !in_menu.contains(href))
        .map(|(label, href)| context! { label => label, href => href })
        .collect();
    let header = render_slot(
        renderer,
        chrome.header,
        context! { site => site.clone(), menu => menu.clone(), fold => fold, stay => stay },
    );
    let footer = render_slot(
        renderer,
        chrome.footer,
        context! { site => site.clone(), menu => menu, links => links },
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

pub(super) async fn not_found_in(state: &AppState, pl: &PageLang) -> Response {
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
pub(super) async fn privacy_published(state: &AppState) -> bool {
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
