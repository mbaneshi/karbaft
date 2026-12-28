//! The theme, the chrome (menu, header, footer) and the context every page template gets.

use super::*;

pub(super) async fn theme(state: &AppState) -> ThemeSettings {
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
    let stay = state
        .settings
        .get_typed::<HeaderSettings>()
        .await
        .unwrap_or_else(|e| {
            tracing::warn!(error = %e, "header settings unreadable; the header scrolls away");
            HeaderSettings::default()
        })
        .stay;
    let (header, footer) = render_chrome(
        state,
        (phone.fold_menu, stay),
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
        nav_pages => nav_pages,
        has_posts => has_posts,
        header => header,
        footer => footer,
        ..site_info
    };
    let theme = match draft {
        Some(t) => t.clone(),
        None => theme(state).await,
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

pub(super) async fn chrome(state: &AppState) -> ChromeSettings {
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
pub(super) fn menu_items(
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
pub(super) fn render_slot(state: &AppState, slot: &Node, extra: Value) -> Option<Value> {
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

/// The header and footer slots as HTML (`site.header`, `site.footer`).
#[allow(clippy::too_many_arguments)]
pub(super) fn render_chrome(
    state: &AppState,
    (fold, stay): (bool, bool),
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
pub(super) fn without_privacy_links(html: &str) -> String {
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
pub(super) fn to_privacy(tag: &str) -> bool {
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
