//! The word a link carried (`?from=search`) rides the site's own links and
//! forms to the form that is sent, with no cookie and nothing stored: the
//! finished page is rewritten. Whoever leaves the page's links loses it, and
//! counts as unknown. What the word may be is not judged
//! here ([`Knows`]); only a word it knows is ever put in a page.

use axum::body::{Body, HttpBody, to_bytes};
use axum::extract::{Request, State};
use axum::http::header;
use axum::middleware::Next;
use axum::response::Response;

/// The field of a form, and the query key of a link.
pub const FIELD: &str = "from";

/// Addresses of the site that are not pages: a word on them says nothing.
const NOT_PAGES: [&str; 4] = ["/assets/", "/media/", "/admin", "/v1/"];

/// The largest page that is rewritten; a public page is far smaller. A larger
/// one, or one of unknown size, is sent as it is, without the word.
const PAGE_MAX: usize = 4 * 1024 * 1024;

/// Judges what a link carried: the word, if it is one the site knows.
pub type Knows = fn(&str) -> Option<&str>;

pub async fn keep(State(knows): State<Knows>, req: Request, next: Next) -> Response {
    let word = req
        .uri()
        .query()
        .and_then(|q| {
            q.split('&')
                .find_map(|pair| pair.strip_prefix(FIELD)?.strip_prefix('='))
        })
        .and_then(knows)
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
    // Asked before the body is taken: once read in part it cannot be sent.
    let size = res.body().size_hint().upper();
    if !is_page || size.is_none_or(|n| n > PAGE_MAX as u64) {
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
    use super::{Knows, PAGE_MAX, carry, keep};
    use axum::body::{Body, to_bytes};
    use axum::extract::Request;
    use axum::response::{Html, IntoResponse};
    use axum::{Router, middleware, routing::get};
    use tower::ServiceExt;

    fn any(word: &str) -> Option<&str> {
        Some(word)
    }

    /// Larger than is rewritten, or of a size nobody can say: sent whole and
    /// as it is, never empty.
    #[tokio::test]
    async fn a_page_too_large_or_of_unknown_size_is_sent_as_it_is() {
        let large = || format!("<a href=\"/a\">{}</a>", "x".repeat(PAGE_MAX));
        let small = "<a href=\"/a\">b</a>";
        let app = Router::new()
            .route("/large", get(move || async move { Html(large()) }))
            .route(
                "/stream",
                get(move || async move {
                    let parts = [Ok::<_, std::io::Error>(small)];
                    let body = Body::from_stream(futures_util::stream::iter(parts));
                    ([("content-type", "text/html")], body).into_response()
                }),
            )
            .layer(middleware::from_fn_with_state(any as Knows, keep));
        for (at, page) in [("/large", large()), ("/stream", small.to_owned())] {
            let req = Request::get(format!("{at}?from=search"))
                .body(Body::empty())
                .unwrap();
            let res = app.clone().oneshot(req).await.unwrap();
            let sent = to_bytes(res.into_body(), usize::MAX).await.unwrap();
            assert_eq!(sent.len(), page.len(), "{at}");
            assert!(sent == page.as_bytes(), "{at}");
        }
    }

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
