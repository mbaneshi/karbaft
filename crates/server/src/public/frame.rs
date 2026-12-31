//! The frame of a page: the look, the header and footer, the menu, the not-found
//! page and the reads of a stored page.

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
    let lang = (!pl.prefix.is_empty()).then_some(pl.lang);
    let stored = stored(state, lang).await;
    let mut chrome = match &pl.chrome {
        Some(c) => c.clone(),
        None => stored
            .chrome
            .and_then(|v| serde_json::from_value::<ChromeSettings>(v).ok())
            .unwrap_or_default(),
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
    let site_info = match (site_draft, &pl.site) {
        (Some(s), _) | (None, Some(s)) => Value::from(Serde(s)),
        // A row that cannot be read leaves the last good one standing.
        (None, None) => match stored.site.and_then(|v| serde_json::from_value(v).ok()) {
            Some(s) => Value::from(Serde::<SiteSettings>(s)),
            None => Value::from(Serde(&*state.live.site())),
        },
    };
    // What the chrome says of the store (`karb_modules::store_front`).
    let (on_sale, takes_orders) = karb_modules::store_front(&state.modules, &state.read_pool).await;
    // The site's currency, for prices on its pages (`|toman` reads it).
    let currency = match state.read_pool.acquire().await {
        Ok(mut conn) => karb_core::settings::currency_in(&mut conn)
            .await
            .unwrap_or(karb_core::money::Currency::IRR),
        Err(_) => karb_core::money::Currency::IRR,
    };
    let pairs = |items: &[MenuItem]| -> Vec<(String, String)> {
        items
            .iter()
            .map(|m| (m.label.clone(), m.href.clone()))
            .collect()
    };
    let (header_block, footer_block) = (chrome.header_block(), chrome.footer_block());
    let (menu, footer_links) = (pairs(&chrome.menu), pairs(&chrome.footer_links));
    // A second language books under its own address.
    let book = stored.phone.bar_book_href.as_deref().map(|href| {
        if pl.prefix.is_empty() {
            href.to_owned()
        } else {
            language::localize(&pl.prefix, href)
        }
    });
    let alternates: Vec<(&str, &str, &str)> = pl
        .alternates
        .iter()
        .map(|a| (a.lang, a.label, a.href.as_str()))
        .collect();
    around(
        &state.renderer,
        Around {
            look: seen,
            lang: pl.lang,
            dir: pl.dir,
            prefix: &pl.prefix,
            alternates: &alternates,
            hreflangs: &pl.hreflangs,
            canonical: &pl.canonical,
            x_default: &pl.x_default,
            site_info,
            pages: stored.pages,
            privacy: stored.privacy,
            posts: stored.posts,
            phone: &stored.phone,
            book,
            chrome: Chrome {
                header: &header_block,
                footer: &footer_block,
                menu: &menu,
                footer_links: &footer_links,
            },
            closed: &leads,
            on_sale,
            takes_orders,
            currency: currency.code(),
            // The site's own address, for one that is to be copied elsewhere.
            origin: state.config.base_url.as_str().trim_end_matches('/'),
            // The footer links to the visitor's account only where sign-in is
            // on and a provider is set to carry the code. Read from
            // configuration; a set provider does not prove that it delivers.
            member_login: state.end_users.enabled() && state.end_users.sms_ready(),
        },
    )
}

/// Everything around a page that the host alone reads, handed in.
pub(super) struct Around<'a> {
    pub look: &'a karb_public::Look,
    pub lang: karb_core::sdk::Lang,
    pub dir: &'static str,
    /// `/en` for a second language, empty for the site's own.
    pub prefix: &'a str,
    /// The switcher's `(lang, label, href)`.
    pub alternates: &'a [(&'a str, &'a str, &'a str)],
    pub hreflangs: &'a [(&'static str, String)],
    pub canonical: &'a str,
    pub x_default: &'a str,
    /// The `site` settings as the templates see them.
    pub site_info: Value,
    /// The automatic menu's `(slug, title)`.
    pub pages: Vec<(String, String)>,
    /// The privacy notice is linked only once the owner has published it:
    /// until then the address answers "not found".
    pub privacy: bool,
    pub posts: bool,
    pub phone: &'a karb_public::Phone,
    /// The bar's booking address in the page's language.
    pub book: Option<String>,
    /// The header and footer, with nothing that leads to a closed page.
    pub chrome: Chrome<'a>,
    /// Whether an address leads to a page that is not open yet.
    pub closed: &'a dyn Fn(&str) -> bool,
    pub on_sale: bool,
    pub takes_orders: bool,
    pub currency: &'a str,
    pub origin: &'a str,
    pub member_login: bool,
}

/// The template contexts `site` and `theme` of a page.
pub(super) fn around(
    renderer: &karb_public::render::Renderer,
    facts: Around<'_>,
) -> (Value, Value) {
    let Around {
        look: seen,
        lang,
        dir,
        prefix,
        alternates,
        hreflangs,
        canonical,
        x_default,
        site_info,
        pages,
        privacy: privacy_page,
        posts: has_posts,
        phone,
        book,
        chrome,
        closed,
        on_sale,
        takes_orders,
        currency,
        origin,
        member_login,
    } = facts;
    // A second language lists only the pages it has, under its own address.
    let nav_pages: Vec<Value> = pages
        .into_iter()
        .map(|(slug, title)| {
            if prefix.is_empty() {
                (slug, title)
            } else {
                (format!("{}/{slug}", prefix.trim_start_matches('/')), title)
            }
        })
        .filter(|(slug, _)| !closed(&format!("/{slug}")))
        .map(|(slug, title)| context! { slug => slug, title => title })
        .collect();
    let blog_href = format!("{prefix}/blog");
    let alternates: Vec<Value> = alternates
        .iter()
        .map(|&(lang, label, href)| context! { lang => lang, label => label, href => href })
        .collect();
    let hreflangs: Vec<Value> = hreflangs
        .iter()
        .map(|(l, u)| context! { lang => *l, url => u })
        .collect();
    let site_info = context! {
        currency => currency,
        cart => takes_orders,
        origin => origin,
        lang => lang.as_str(), dir => dir, alternates => alternates,
        home => if prefix.is_empty() { "/" } else { prefix },
        privacy_page => privacy_page,
        hreflangs => hreflangs, canonical => canonical, x_default => x_default,
        member_login => member_login,
        ..site_info
    };
    let stay = seen.stay;
    let (header, footer) = render_chrome(
        renderer,
        (phone.fold_menu, stay),
        chrome,
        &site_info,
        &nav_pages,
        (has_posts, &blog_href),
        on_sale.then(|| format!("{prefix}/products")),
        lang,
    );
    let bar = karb_public::phone_bar::bar(phone, book, renderer.host, lang);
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

/// What `pages.frame` says, in one snapshot.
pub(crate) async fn stored(
    state: &AppState,
    lang: Option<karb_core::text::Lang>,
) -> karb_public::Frame {
    match state.modules.read("public", &state.read_pool).await {
        Ok(mut read) => karb_public::frame(&mut read, lang).await,
        Err(e) => {
            tracing::warn!(error = ?e, "the frame of the page could not be read");
            karb_public::Frame::default()
        }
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
pub(crate) async fn nav_pages(state: &AppState) -> Vec<Value> {
    menu_pages(stored(state, None).await.pages)
}

fn menu_pages(pages: Vec<(String, String)>) -> Vec<Value> {
    pages
        .into_iter()
        .map(|(slug, title)| context! { slug => slug, title => title })
        .collect()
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
mod tests {
    use karb_core::sdk::Lang;
    use karb_public::{Phone, phone_bar::bar};

    #[test]
    fn a_second_language_gets_its_own_booking_address_and_words() {
        let phone = Phone {
            action_bar: true,
            bar_book_href: Some("/nobat".into()),
            ..Default::default()
        };
        let book = crate::language::localize("/en", "/nobat");
        let bar = bar(&phone, Some(book), crate::render::HOST, Lang::En);
        assert_eq!(bar.get_attr("book").unwrap().as_str(), Some("/en/nobat"));
        assert_eq!(bar.get_attr("book_label").unwrap().as_str(), Some("Book"));
    }
}
