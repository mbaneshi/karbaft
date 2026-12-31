//! The header and footer of a page, and the menu in them. It asks nobody: the
//! blocks, the menu and the site are handed in.

use crate::render::{Host, Renderer};
use karb_core::sdk::Lang;
use karb_tree::blocks::{block_def, props_valid};
use karb_tree::node::Node;
use minijinja::{Value, context, value::Serde};

/// What the header and footer are drawn from: the two slots' blocks and the
/// owner's own items, label and address.
pub struct Chrome<'a> {
    pub header: &'a Node,
    pub footer: &'a Node,
    pub menu: &'a [(String, String)],
    pub footer_links: &'a [(String, String)],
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
    lang: Lang,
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
pub fn render_chrome(
    renderer: &Renderer,
    (fold, stay): (bool, bool),
    chrome: Chrome,
    site: &Value,
    nav_pages: &[Value],
    blog: (bool, &str),
    store: Option<String>,
    lang: Lang,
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
