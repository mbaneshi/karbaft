//! The word a link carried (`?from=search`) rides the site's own links and
//! forms to the form that is sent, with no cookie and nothing stored: the
//! finished page is rewritten. Whoever leaves the page's links loses it, and
//! counts as unknown. What the word may be is the kernel's to judge
//! ([`karb_core::came_from`]); only a word it knows is ever put in a page.

use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::header;
use axum::middleware::Next;
use axum::response::Response;
use karb_core::came_from;

/// The field of a form, and the query key of a link.
pub const FIELD: &str = "from";

/// Addresses of the site that are not pages: a word on them says nothing.
const NOT_PAGES: [&str; 4] = ["/assets/", "/media/", "/admin", "/v1/"];

/// The largest page that is rewritten; a public page is far smaller.
const PAGE_MAX: usize = 4 * 1024 * 1024;

pub async fn keep(req: Request, next: Next) -> Response {
    let word = req
        .uri()
        .query()
        .and_then(|q| {
            q.split('&')
                .find_map(|pair| pair.strip_prefix(FIELD)?.strip_prefix('='))
        })
        .and_then(came_from::word)
        .map(str::to_owned);
    let res = next.run(req).await;
    let Some(word) = word else {
        return res;
    };
    let is_page = res
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("text/html"));
    if !is_page {
        return res;
    }
    let (mut parts, body) = res.into_parts();
    let Ok(bytes) = to_bytes(body, PAGE_MAX).await else {
        return Response::from_parts(parts, Body::empty());
    };
    let Ok(page) = std::str::from_utf8(&bytes) else {
        return Response::from_parts(parts, Body::from(bytes));
    };
    parts.headers.remove(header::CONTENT_LENGTH);
    Response::from_parts(parts, Body::from(carry(page, &word)))
}

/// `html` with `word` on every link and form address of the site, and as a
/// hidden field of every form.
fn carry(html: &str, word: &str) -> String {
    let mut out = String::with_capacity(html.len() + 512);
    let mut rest = html;
    while let Some(start) = rest.find('<') {
        let (before, tag) = rest.split_at(start);
        out += before;
        let Some(end) = tag.find('>') else {
            rest = tag;
            break;
        };
        let (tag, after) = tag.split_at(end + 1);
        if tag.starts_with("<a ") {
            out += &with_word(tag, " href=\"", word);
        } else if tag.starts_with("<form") {
            out += &with_word(tag, " action=\"", word);
            out += &format!("<input type=\"hidden\" name=\"{FIELD}\" value=\"{word}\">");
        } else {
            out += tag;
        }
        rest = after;
    }
    out += rest;
    out
}

/// `tag` with the word added to the address in `attr`, when that address is a
/// page of this site.
fn with_word(tag: &str, attr: &str, word: &str) -> String {
    let Some(at) = tag.find(attr).map(|i| i + attr.len()) else {
        return tag.to_owned();
    };
    let Some(len) = tag[at..].find('"') else {
        return tag.to_owned();
    };
    let address = &tag[at..at + len];
    let ours = address.starts_with('/')
        && !address.starts_with("//")
        && !NOT_PAGES.iter().any(|p| address.starts_with(p));
    let (path, fragment) = address.split_at(address.find('#').unwrap_or(address.len()));
    let has = path.contains(&format!("?{FIELD}=")) || path.contains(&format!(";{FIELD}="));
    if !ours || has {
        return tag.to_owned();
    }
    let joint = if path.contains('?') { "&amp;" } else { "?" };
    format!(
        "{}{path}{joint}{FIELD}={word}{fragment}{}",
        &tag[..at],
        &tag[at + len..]
    )
}

#[cfg(test)]
mod tests {
    use super::carry;

    #[test]
    fn the_word_rides_the_sites_own_links_and_forms_only() {
        let page = r##"<a href="/a?x=1#y">1</a><a href="//other.test/">2</a>
<a href="https://other.test/">3</a><a href="/media/p.png">4</a><a href="#top">5</a>
<form method="get" action="/b">"##;
        let out = carry(page, "search");
        assert!(out.contains(r#"href="/a?x=1&amp;from=search#y""#), "{out}");
        assert!(out.contains(r#"href="//other.test/""#), "{out}");
        assert!(out.contains(r#"href="https://other.test/""#), "{out}");
        assert!(out.contains(r#"href="/media/p.png""#), "{out}");
        assert!(out.contains(r##"href="#top""##), "{out}");
        assert!(
            out.contains(
                r#"action="/b?from=search"><input type="hidden" name="from" value="search">"#
            ),
            "{out}"
        );
        assert_eq!(carry(&out, "search").matches("?from=search").count(), 1);
    }
}
