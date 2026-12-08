//! Markdown for user-authored text: CommonMark plus tables. Raw HTML never
//! passes through (it is escaped as text) and unsafe link schemes are dropped.

use pulldown_cmark::{Event, Options, Parser, Tag, html};

pub(crate) fn safe_url(url: &str) -> bool {
    let u: String = url
        .chars()
        .filter(|c| !c.is_whitespace() && !c.is_control())
        .collect::<String>()
        .to_ascii_lowercase();
    !(u.starts_with("javascript:") || u.starts_with("data:") || u.starts_with("vbscript:"))
}

/// For hrefs built from props: allowlist of `#`, `/`, http(s), mailto, tel;
/// anything else (including `javascript:`) becomes an empty string.
pub(crate) fn safe_href(url: &str) -> String {
    let u = url.trim_start();
    let l = u.to_ascii_lowercase();
    let ok = ["#", "/", "http://", "https://", "mailto:", "tel:", "sms:"]
        .iter()
        .any(|p| l.starts_with(p));
    if ok && safe_url(u) {
        u.to_owned()
    } else {
        String::new()
    }
}

pub fn markdown_to_html(md: &str) -> String {
    let parser = Parser::new_ext(md, Options::ENABLE_TABLES).map(|ev| match ev {
        Event::Html(s) | Event::InlineHtml(s) => Event::Text(s),
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) if !safe_url(&dest_url) => Event::Start(Tag::Link {
            link_type,
            dest_url: "".into(),
            title,
            id,
        }),
        Event::Start(Tag::Image {
            link_type,
            dest_url,
            title,
            id,
        }) if !safe_url(&dest_url) => Event::Start(Tag::Image {
            link_type,
            dest_url: "".into(),
            title,
            id,
        }),
        other => other,
    });
    let mut out = String::new();
    html::push_html(&mut out, parser);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_html_is_escaped() {
        let h = markdown_to_html("<script>alert(1)</script>\n\nhi <b>x</b>");
        assert!(!h.contains("<script>") && !h.contains("<b>"));
        assert!(h.contains("&lt;script&gt;"));
    }

    #[test]
    fn js_links_are_neutralised_and_tables_work() {
        assert!(!markdown_to_html("[x](javascript:alert(1))").contains("javascript"));
        assert!(markdown_to_html("|a|b|\n|-|-|\n|1|2|").contains("<table>"));
    }

    #[test]
    fn safe_href_allowlists() {
        assert_eq!(safe_href("javascript:alert(1)"), "");
        assert_eq!(safe_href(" JaVaScript:x"), "");
        assert_eq!(safe_href("data:text/html,x"), "");
        assert_eq!(safe_href("/contact"), "/contact");
        assert_eq!(safe_href("https://a.ir/x"), "https://a.ir/x");
        assert_eq!(safe_href("tel:+98912"), "tel:+98912");
    }

    #[test]
    fn zwnj_survives() {
        assert!(markdown_to_html("می‌خواهم").contains("می‌خواهم"));
    }
}
