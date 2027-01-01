//! Around a page: the `site` and `theme` contexts its templates see. It asks
//! nobody: what the host alone reads is handed in.

use crate::{
    Look, Phone,
    chrome::{Chrome, render_chrome},
    render::Renderer,
};
use karb_core::sdk::Lang;
use minijinja::{Value, context, value::Serde};

/// Everything around a page that the host alone reads, handed in.
pub struct Around<'a> {
    pub look: &'a Look,
    pub lang: Lang,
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
    pub phone: &'a Phone,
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
pub fn around(renderer: &Renderer, facts: Around<'_>) -> (Value, Value) {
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
    let bar = crate::phone_bar::bar(phone, book, renderer.host, lang);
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
    let css = karb_sheet::tokens::site_css(theme);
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
