//! The frame of a page: the look, the header and footer, the menu, the not-found
//! page and the reads of a stored page.

use super::*;
use crate::{
    app::AppState,
    booking::BookingQuery,
    language::{self, PageLang},
};
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use karb_core::site::{Page, theme::ThemeSettings};
use karb_pages::settings::{
    chrome::{ChromeSettings, MenuItem},
    phone::PhoneSettings,
    site::SiteSettings,
};
use karb_public::chrome::{Chrome, render_chrome};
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
    let bar = crate::phone_ui::bar(&phone, &pl.prefix, pl.lang);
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
